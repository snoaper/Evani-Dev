"""Batch 6: toys and playgrounds."""
from batch_06_parts import *  # noqa: F401,F403
import forge

TY = 'physics-sandbox party-minigames escape-room-and-hidden-object'
GR = 'gloss'


def flat_(o, z):
    """A plan outline at height z."""
    return np.c_[o, np.full(len(o), z)]


def cap(at_, r, n, m='gloss#f0c030'):
    """Domed plastic bolt cover."""
    stamp(lambda: lathe([(1.25, -.1), (1.25, .18), (1, .3), (.85, .75), (0, .95)], m=m, seg=14), [(p, n, r) for p in at_])


def link_chain(a, b, L, r, m='steel'):
    """Welded oval links from a to b, alternately turned."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b-a
    n = int(np.linalg.norm(d)/(L*.72))
    t = np.arange(8)*TAU/8
    o = np.c_[.27*L*np.cos(t), 0*t, .5*L*np.sin(t)]
    for k in (0, 1):
        stamp(lambda: tube(o if k else o[:, [1, 0, 2]], r, m, 5, 0, True), [(a+d*(i+.5)/n, (0, 0, 1)) for i in range(k, n, 2)])


@asset('play', 'toy-robot-tin', TY, 'tin toy retro')
def _():
    b, r, y, c = 'gloss#6aa0b4', 'gloss#d8402a', 'gloss#f0c030', 'chrome'
    # pressed-tin body: two shells with a rolled seam and tabs, litho panel in relief
    rbox(.092, .062, .1, .009, (0, 0, .07), b, k=4)
    for z in (.0705, .1655):
        tube(flat_(rrect(.0915, .0615, .0095, 5), z), .0014, c, 6, 0, True)
    for s in sides():
        for z in (.09, .12, .15):
            box(.0012, .006, .004, (s*.0463, 0, z), c, b=.0004)
        rivets([(s*.04, y_*.0312, z) for y_ in sides() for z in (.078, .162)], .0022, lambda p: (0, p[1], 0), c, 8)
    with at(0, -.0315, .118):
        extr(rrect(.07, .076, .006, 4), .002, m='white', b=.0005)
        extr(rrect(.066, .072, .005, 4), .0026, m='gloss#2f3b46', b=.0004)
        for i, q in enumerate(('#e84a3a', '#f0c83a', '#4ab05a')):
            with at((i-1)*.019, -.0012, .024):
                torus(.0068, .0012, (0, -.0006, 0), c, axis='y', seg=26, seg2=6)
                lathe([(.0062, 0), (.005, .003), (0, .0042)], m='gem'+q, seg=22, rot=(90, 0, 0))
        # dial with ticks and needle
        with at(-.014, -.0014, -.006):
            lathe([(0, .0008), (.0155, .0008), (.016, .002), (.0175, .002), (.018, 0)][::-1], m=c, seg=34, rot=(90, 0, 0))
            extr(circ(.0154, 34), .0018, m='white', b=0)
            for i in range(9):
                with at(rot=(0, -80+i*20, 0)):
                    box(.0009, .0006, .0032, (0, -.0011, .0105), 'black' if i < 6 else r, b=0)
            with at(rot=(0, 34, 0)):
                extr([(-.0011, -.003), (.0011, -.003), (.0002, .0125), (-.0002, .0125)], .0007, (0, -.0017, 0), r, b=0)
            ball(.0018, (0, -.002, 0), c, seg=12, rows=7)
        louvres(.022, .024, 5, (.019, -.0012, -.018), m=c, depth=.004)
        text('X-7', .0085, (.0, -.0014, -.0325), y, t=.0012)
    # neck, head with visor eyes, grille mouth, ears and aerial
    for i in range(3):
        lathe([(.0145, 0), (.017, .002), (.0145, .004)], (0, 0, .1695+.004*i), c, 26)
    rbox(.072, .057, .054, .009, (0, 0, .182), b, k=4)
    tube(flat_(rrect(.0715, .0565, .0095, 5), .1835), .0012, c, 6, 0, True)
    for s in sides():
        with at(s*.0175, -.0285, .2145):
            lathe([(.0125, 0), (.0145, .0015), (.0145, .004), (.012, .006), (.0112, .003)], m=c, seg=30, rot=(90, 0, 0))
            lathe([(.0114, .001), (.0102, .004), (.006, .0062), (0, .007)], m='glow#ffd84a*1.1', seg=26, rot=(90, 0, 0))
            ball(.0032, (0, -.0062, 0), 'black', s=(1, .5, 1), seg=14, rows=8)
        with at(s*.036, 0, .211, (0, s*90, 0)):
            lathe([(.0125, 0), (.0125, .003), (.009, .0045), (.0075, .009), (.0085, .0105), (.0085, .0125), (0, .0145)], m=r, seg=26)
            coil(.0062, .0008, .0145, .024, 3.5, c, 5, 12, R2=.002)
    with at(0, -.0288, .1935):
        extr(rrect(.036, .011, .004, 4), .002, m=c, b=.0005)
        for i in range(8):
            box(.0022, .002, .0075, ((i-3.5)*.0041, -.0006, -.00375), 'black', b=0)
    lathe([(.012, 0), (.01, .004), (.004, .006), (.0028, .009), (.0022, .026), (0, .026)], (0, 0, .2355), c, 22)
    coil(.0042, .0007, .2415, .2545, 4, y, 5, 12)
    ball(.0068, (0, 0, .2655), r, seg=22, rows=14)
    lathe([(.004, 0), (.0045, .001), (.004, .002)], (0, 0, .2585), c, 14)
    # legs with knee rings, wheeled boots
    for s in sides():
        with at(s*.0235, 0, 0):
            rbox(.031, .042, .05, .005, (0, 0, .021), c, k=3)
            for z in (.032, .045, .058):
                tube(flat_(rrect(.0312, .0422, .006, 4), z), .0013, c, 6, 0, True)
            hull([(x*.0185, y_, z) for x in sides() for y_, z in ((-.043, .003), (-.0445, .008), (-.038, .0145), (-.012, .0225), (.026, .0225), (.0275, .003))], r, .003)
            for q in (-.03, .016):
                for k in sides():
                    cyl(.0055, .003, (k*.0188, q, .0055), 'rubber', axis='x', seg=20)
                    cyl(.0025, .0036, (k*.0188, q, .0055), c, axis='x', seg=12)
            rivets([(k*.0186, .0, .015) for k in sides()], .002, lambda p: (p[0]-s*0, 0, 0), y, 8)
        with node('arm_l' if s > 0 else 'arm_r', s*.054, 0, .15):
            lathe([(.013, -.0085), (.016, -.007), (.016, .004), (.012, .0095), (0, .011)], m=r, seg=28, rot=(0, s*90, 0))
            hose([(s*.004, 0, -.002), (s*.016, -.008, -.014), (s*.02, -.026, -.032), (s*.02, -.043, -.044)], .0088, c, pitch=.62, seg=14, sm=8)
            with at(s*.02, -.0455, -.0455, (0, 0, 0)):
                ball(.0115, m=r, seg=22, rows=14)
                for k in sides():
                    with at(rot=(38, 0, 0)):
                        o = np.vstack([arc(.0145, 95, 268, 16), arc(.0095, 262, 95, 14)])*[1, 1]
                        with at(0, -.013, 0, (0, 0, 0)):
                            extr(o*[k, 1] if k > 0 else (o*[-1, 1])[::-1], .009, (0, 0, 0), c, 'xy', b=.0012)
    with node('key', 0, .032, .12):
        lathe([(.0085, 0), (.0085, .002), (.0045, .004), (.0045, .02), (0, .021)], m='brass', seg=20, rot=(-90, 0, 0))
        for s in sides():
            torus(.0108, .0032, (0, .029, s*.0118), 'brass', axis='x', seg=28, seg2=8)
        box(.0045, .01, .007, (0, .024, -.0035), 'brass', b=.0015)


@asset('play', 'building-blocks-alphabet', TY, 'wooden toy cubes nursery')
def _():
    C = ('#d8402a', '#3f7fc0', '#e8b030', '#4a9a4a')
    for i, (x, y, z, a, t) in enumerate(((-.062, 0, 0, 8, 'A'), (.0, .01, 0, -5, 'B'), (.063, -.005, 0, 12, 'C'), (-.03, .005, .0552, -8, 'D'), (.034, 0, .0552, 14, 'E'), (.004, 0, .1104, 4, 'F'))):
        with at(x, y, z, (0, 0, a)):
            rbox(.055, .055, .055, .0048, m='wood~.28#c79a63', k=3)
            for k in range(6):
                col = 'paint'+C[(i+k) % 4]
                with at(0, 0, .0275, (0, 0, k*90) if k < 4 else (0, 0, 0)):
                    with at(rot=(0, 0, 0) if k < 4 else ((-90 if k == 4 else 90), 0, 0)):
                        # routed frame with corner diamonds, raised character
                        extr(rrect(.0455, .0455, .005, 4), .0022, (0, -.0272, 0), col, b=.0005, holes=[rrect(.0395, .0395, .0035, 4)])
                        for p in sides():
                            for q in sides():
                                extr(circ(.0024, 4), .002, (p*.0158, -.0271, q*.0158), 'paint'+C[(i+k+2) % 4], b=.0004)
                        if k in (0, 2, 4):
                            text(t, .0245, (0, -.0286, -.01225), col, t=.0022)
                        elif k == 1:
                            text('123457'[i], .0245, (0, -.0286, -.01225), col, t=.0022)
                        elif i % 3 == 0:
                            extr(star(5, .013, .0058), .0022, (0, -.0275, 0), col, b=.0007)
                        elif i % 3 == 1:
                            q = np.linspace(0, TAU, 28, endpoint=False)
                            extr((np.c_[16*np.sin(q)**3, 13*np.cos(q)-5*np.cos(2*q)-2*np.cos(3*q)-np.cos(4*q)]*.00072)[::-1], .0022, (0, -.0275, 0), col, b=.0007)
                        else:
                            extr(spline([(-.0125, 0), (-.004, .0065), (.0045, .0045), (.0075, .0005), (.0135, .006), (.0135, -.006), (.0075, -.0005), (.0045, -.0045), (-.004, -.0065)], 3, True), .0022, (0, -.0275, 0), col, b=.0007)
                            ball(.0011, (-.007, -.0288, .0016), 'black', seg=8, rows=5)
    # an arch, a cylinder and a roof block beside them
    with at(.045, -.075, 0, (0, 0, -24)):
        o = np.vstack([[(-.04, 0), (-.02, 0)], arc(.02, 180, 0, 16), [(.04, 0), (.04, .038), (-.04, .038)]])
        extr(o, .028, m='paint#d8402a', b=.002)
    with at(-.05, -.07, 0, (0, 0, 20)):
        lathe([(0, 0), (.0145, 0), (.016, .0015), (.016, .043), (.0145, .0445), (0, .0445)], m='paint#3f7fc0', seg=36)
        extr([(-.022, 0), (.022, 0), (0, .022)], .03, (0, 0, .0446), 'paint#e8b030', b=.0018)


@asset('play', 'rocking-horse-wooden', TY+' survival-horror', 'nursery toy antique')
def _():
    m, c, g = 'wood~.3#c89a62', 'gloss#c8402a', 'gold'
    Z = lambda y: 1.06-math.sqrt(1.0-y*y)
    for s in sides():
        ys = np.linspace(-.6, .6, 34)
        o = np.vstack([[(y, Z(y)-.06) for y in ys], [(y, Z(y)-.006+.012*abs(y/.6)) for y in ys[::-1]]])
        extr(o, .036, (s*.165, 0, 0), c, 'yz', b=.007)
        for off in (.012, -.012):
            tube([(s*.165+off, y, Z(y)-.004+.012*abs(y/.6)) for y in ys[2:-2]], .0022, g, 5, 0)
        for e in sides():
            with at(s*.165, e*.605, Z(.6)-.024):
                t = np.linspace(0, 1.6*TAU, 26)
                k = .034*(1-t/13)
                tube(np.c_[0*t, e*k*np.sin(t), k*np.cos(t)], .0085, c, 8, 0)
    for y in (-.42, 0, .42):
        lathe([(0, -.2), (.012, -.198), (.017, -.185), (.012, -.17), (.015, -.12), (.02, 0), (.015, .12), (.012, .17), (.017, .185), (.012, .198), (0, .2)], (0, y, Z(y)-.026), m, 18, (0, 90, 0))
    # carved body: chest, barrel, quarters, neck, jaw, ears; dapple paint and carved muscle lines
    pr = [((0, -.2, .475), (0, .23, .485), .125, .128), ((0, -.23, .5), None, (.115, .1, .125), 0), ((0, .24, .5), None, (.125, .115, .13), 0),
          ((0, -.24, .55), (0, -.345, .76), .078, .047), ((0, -.355, .79), (0, -.505, .69), .05, .03), ((0, -.515, .68), None, (.031, .03, .032), 0), ((0, -.385, .745), None, (.036, .045, .045), 0)]
    for s in sides():
        pr += [((s*.03, -.335, .835), (s*.038, -.325, .9), .015, .004), ((s*.018, -.525, .695), None, (.014, .012, .012), 0),
               ((s*.078, -.2, .43), (s*.125, -.315, .3), .056, .032), ((s*.125, -.315, .3), (s*.16, -.36, .125), .031, .022),
               ((s*.082, .23, .44), (s*.13, .245, .31), .068, .036), ((s*.13, .245, .31), (s*.16, .37, .14), .034, .022)]
    sculpt([(a, b_, r1, r2, '#ffffff') for a, b_, r1, r2 in pr], .022, 96, 'wood~.3#ffffff', None,
           lambda V, N, C: mix(mix('#e8dcc4', '#8f8a88', np.clip(1.7*waves(V, 17, 4)*np.clip((V[:, 2]-.38)*6, 0, 1)-.1, 0, .75)), '#4a3a30', np.clip((.17-V[:, 2])*25, 0, 1)+np.clip((-.51-V[:, 1])*40, 0, .8)))
    for s in sides():
        lathe([(.03, 0), (.036, .006), (.034, .05), (.024, .062)], (s*.163, -.365, .075), 'black', 16)
        lathe([(.03, 0), (.036, .006), (.034, .05), (.024, .062)], (s*.163, .38, .083), 'black', 16)
        ball(.0125, (s*.0405, -.405, .782), 'gloss#1a1210', seg=18, rows=12)
        tube([(s*.044, -.42, .789), (s*.0485, -.405, .797), (s*.044, -.388, .794)], .003, 'black', 6)
    # hair locks for mane, forelock and tail
    hair = 'rope#f0e0b8'
    for i in range(17):
        t = i/16
        p = np.array([0, -.155-.165*t+.012*math.sin(t*3), .625+.215*t])
        w = 1.18-.4*t
        for s in ((1, -1)[i % 2],):
            tube([p, p+[s*.05*w, .008, -.006], p+[s*.084*w, .0, -.055], p+[s*.092*w, .012, -.125-.02*math.sin(i*2.)]], [.015, .018, .013, .002], hair, 7, 4, flat=.6)
    for i in range(5):
        tube([(0, -.335, .84), ((i-2)*.009, -.39, .85), ((i-2)*.014, -.44, .795)], [.009, .008, .001], hair, 7, 4)
    for i in range(11):
        a = i*2.4
        x, y = .017*math.cos(a), .017*math.sin(a)
        tube([(x*.4, .335, .535), (x, .4+y*.6, .55), (x*2, .455+y, .47), (x*2.6, .455+y*1.6, .36), (x*1.7, .425+y*2.2, .25+.02*(i % 3))], [.012, .017, .017, .013, .002], hair, 7, 5)
    # saddle with cloth, girth, stirrups, bridle and reins
    def cloth(u, v):
        a = (u-.5)*2.5
        return .139*math.sin(a), -.1+.27*v, .485+.139*math.cos(a)-.006*(1-abs(2*v-1))
    sheet(cloth, 26, 8, 'cloth#2f4f8a', .008)
    for v in (0, 1):
        tube([tuple(np.array(cloth(u, v))*[1.02, 1, 1]) for u in np.linspace(0, 1, 26)], .005, g, 6, 0)
    def sad(u, v):
        a = (u-.5)*1.9
        r = .149+.005*math.cos(a)
        rise = .055*max(0, 1-v*4.5)**1.5+.062*max(0, (v-.72)/.28)**1.5
        return (r+rise*.4*math.cos(a))*math.sin(a), -.07+.2*v, .485+(r+rise)*math.cos(a)
    sheet(sad, 24, 18, 'leather#7a3a20', .014, soft=70)
    for s in sides():
        tube([(s*.142, .02, .5), (s*.146, .02, .43), (s*.15, .02, .37)], .006, 'leather#5a2a18', 6, flat=1.6)
        tube([(s*.15, .02, .365), (s*.151, -.012, .335), (s*.151, -.018, .315), (s*.151, .058, .315), (s*.151, .052, .335), (s*.15, .02, .365)], .0045, g, 7, 2)
        rivets([(s*.134, -.045+.1*q, .5+.045) for q in (0, 1)], .008, (s, 0, .5), g, 10)
    t = np.linspace(0, TAU, 30, endpoint=False)
    tube(np.c_[.134*np.cos(t), 0*t+.02, .478+.134*np.sin(t)], .006, 'leather#5a2a18', 6, 0, True, flat=1.8)
    for (y, z, a, rx, rz) in ((-.478, .708, 35, .038, .04), (-.372, .785, 60, .0505, .066)):
        with at(0, y, z, (a-90, 0, 0)):
            tube(np.c_[rx*np.cos(t), 0*t, rz*np.sin(t)] if 0 else np.c_[rx*np.cos(t), rz*np.sin(t), 0*t], .0045, c, 6, 0, True, flat=1.6)
    for s in sides():
        tube([(s*.039, -.476, .71), (s*.049, -.42, .752), (s*.051, -.368, .785)], .0045, c, 6, flat=1.4)
        torus(.013, .003, (s*.041, -.48, .70), g, axis='x', seg=20, seg2=6)
        tube([(s*.042, -.476, .69), (s*.098, -.36, .64), (s*.115, -.2, .645), (s*.03, -.09, .675)], .0045, c, 7, 5)
    lathe([(0, -.17), (.013, -.168), (.017, -.155), (.012, -.13), (.014, 0), (.012, .13), (.017, .155), (.013, .168), (0, .17)], (0, -.275, .69), m, 18, (0, 90, 0))


@asset('play', 'dolls-house-pink', TY, 'toy miniature home')
def _():
    w, p, d = 'white', 'paint#f0a8bc', 'paint#c85a7a'
    box(.86, .48, .03, m='wood~.28#c79a63', b=.006)
    box(.84, .46, .006, (0, 0, .03), 'leaf#7fb04a', b=.002)
    box(.77, .39, .02, (0, .0, .0345), w, b=.003)
    # shell: walls with clapboards outside and papered rooms inside
    box(.758, .016, .6, (0, .177, .05), p, b=0)
    for s in sides():
        box(.016, .352, .6, (s*.371, -.0, .05), p, b=0)
        for i in range(15):
            box(.005, .356, .036, (s*.3805, 0, .052+i*.04), p, (0, s*3, 0), b=.0015)
        for q in (-.17, .168):
            box(.022, .022, .6, (s*.377, q, .05), w, b=.003)
        for z in (.13, .43):
            with at(s*.383, 0, z, (0, 0, 90*s)):
                window(.11, .14, (0, 0, 0), frame=w, t=.012)
                for q in sides():
                    louvres(.034, .13, 7, (q*.082, .002, .005), m=d, back=d, depth=.007)
                box(.13, .026, .022, (0, -.018, -.03), w, b=.003)
                for i in range(7):
                    blob(.0115, (-.05+i*.0167, -.02, -.004), 'leaf#4f9a3f', n=.12, sub=1)
                    ball(.0068, (-.05+i*.0167+.004, -.026, .003), 'gloss'+('#f04a7a', '#f8d84a', '#ffffff')[i % 3], seg=8, rows=5)
    box(.012, .335, .59, (.02, 0, .052), w, b=.001)
    box(.728, .345, .018, (0, 0, .335), 'wood~.28#c79a63', b=.001)
    box(.79, .4, .02, (0, 0, .645), w, b=.004)
    rooms = {(-1, 0): '#bfe0e8', (1, 0): '#f8e8b8', (-1, 1): '#e4d0f0', (1, 1): '#c8ecd0'}
    for (sx, f), col in rooms.items():
        x0, x1 = (-.362, .013) if sx < 0 else (.027, .362)
        cx, z0, h = (x0+x1)/2, .055 if f == 0 else .3535, .28 if f == 0 else .2905
        box(x1-x0, .003, h, (cx, .1665, z0), 'paper'+col, b=0)
        box(.003, .33, h, (x0+.0015 if sx < 0 else x1-.0015, 0, z0), 'paper'+col, b=0)
        box(x1-x0, .008, .016, (cx, .162, z0), w, b=.001)
        box(x1-x0-.004, .326, .003, (cx, 0, z0-.0005), 'wood~.28#c79a63' if f == 0 else 'cloth'+('#d8c0e8' if sx < 0 else '#f0f0f0'), b=0)
        for i in range(6):
            for j in range(3):
                extr(star(4, .0075, .003) if f else circ(.005, 6), .0008, (x0+(i+.5)*(x1-x0)/6, .1645, z0+.05+j*.08), 'white' if (i+j) % 2 else 'gold', b=0)
        window(.085, .1, (cx+(.09 if f else -.1)*sx, .163, z0+.12), frame=w, t=.008, lit='glow#cfe8ff*.5')
    # front pillars, arch trims, balcony rail
    for x in (-.371, .02, .371):
        lathe([(.012, 0), (.014, .006), (.009, .014), (.0085, .26), (.012, .27), (.013, .28)], (x, -.183, .052), w, 16)
        lathe([(.012, 0), (.014, .006), (.009, .014), (.0085, .265), (.012, .275), (.013, .29)], (x, -.183, .353), w, 16)
    for z in (.335, .645):
        o = np.vstack([[(-.38, 0), (.38, 0)], [(x, -.014-.011*abs(math.sin((x+.38)/.76*math.pi*19))) for x in np.linspace(.38, -.38, 77)]])
        extr(o, .008, (0, -.186 if z < .5 else -.204, z), w, b=0)
    # roof: scalloped tiles laid in courses, bargeboards, dormer, chimney
    W, D, H = .86, .235, .27
    sl = math.degrees(math.atan2(H, D))
    L = math.hypot(H, D)
    for s in sides():
        with at(0, s*D, .665, (0, 0, 0 if s < 0 else 180)):
            with at(rot=(sl, 0, 0)):
                box(W, L, .012, (0, L/2, -.004), 'wood~.28#c79a63', b=.001)
                n = 9
                for j in range(n):
                    e = [(-W/2, L/n*1.25), (-W/2, .006)]
                    k = 22
                    for i in range(k):
                        x0 = -W/2+i*W/k
                        e += [(x0+W/k*(.5-.5*math.cos(a)), .006-.0095*math.sin(a)) for a in (.4, 1.1, 1.57, 2.04, 2.74, math.pi)]
                    e = np.array(e+[(W/2, L/n*1.25)])*[1-.004*(j % 2), 1]
                    with at(0, j*L/n, .0135, (-5, 0, 0)):
                        extr(e, .005, (0, 0, 0), 'paint#c85a7a' if j % 2 else 'paint#d86a88', 'xy', b=0)
    cyl(.011, W+.012, (0, 0, .665+H+.008), w, axis='x', seg=16)
    for x in sides():
        extr([(-D+.03, 0), (D-.03, 0), (0, H-.036)], .014, (x*.372, 0, .665), p, 'yz', b=0)
        with at(x*.3815, 0, .665+H*.4, (0, 0, 90*x)):
            extr(circ(.045, 26), .008, m=w, b=.002)
            extr(circ(.036, 26), .011, m='glow#ffe0a0*.6', b=0)
            box(.074, .014, .006, (0, 0, -.003), w, b=0)
            box(.006, .0145, .074, (0, 0, -.037), w, b=0)
        for s in sides():
            beam((x*.432, s*(D+.012), .652), (x*.432, 0, .665+H+.006), .008, .03, w, (1, 0, 0))
        lathe([(.007, 0), (.01, .01), (.005, .02), (.012, .035), (0, .055)], (x*.43, 0, .665+H+.015), 'gold', 14)
    with at(0, -.2, .7):
        box(.16, .16, .12, (0, .08, 0), p, b=0)
        gable(.2, .19, .085, (0, .075, .12), d, None, .012, .012, (0, 0, 90))
        extr([(-.08, 0), (.08, 0), (0, .075)], .01, (0, .004, .12), p, b=0)
        window(.1, .1, (0, 0, .012), frame=w, t=.014, lit='glow#ffe0a0*.6')
        extr(star(5, .016, .007), .006, (0, -.003, .147), 'gold', b=.002)
    box(.065, .055, .2, (.28, .08, .8), 'brick', b=0)
    box(.078, .068, .015, (.28, .08, 1.0), w, b=.003)
    for q in sides():
        lathe([(.013, 0), (.011, .025), (.013, .028), (.009, .028), (.008, .01)], (.28+q*.016, .08, 1.014), 'terracotta', 14)
    # bedroom
    with at(-.215, .05, .3535):
        box(.13, .21, .025, (0, 0, .02), w, b=.004)
        for x in sides():
            for y in sides():
                lathe([(.006, 0), (.004, .01), (.008, .025), (.005, .08 if y > 0 else .055), (.009, .088 if y > 0 else .063), (0, .1 if y > 0 else .075)], (x*.062, y*.1, 0), w, 12)
        rbox(.118, .195, .028, .009, (0, 0, .042), 'cloth#ffffff')
        rbox(.128, .14, .02, .009, (0, -.03, .058), 'cloth#a8c8e8')
        rbox(.066, .034, .02, .009, (0, .072, .066), 'cloth#f8d0dc')
        extr(np.vstack([[(-.06, 0), (.06, 0)], arc(.06, 0, 180, 14, 0, .055)*[1, .7]+[0, .0165]]), .008, (0, .103, .04), w, b=.002)
    with at(-.09, .1, .3535):
        box(.05, .05, .07, m=w, b=.003)
        ball(.004, (0, -.027, .045), 'gold', seg=8, rows=6)
        lathe([(.012, 0), (.004, .005), (.004, .03)], (0, 0, .07), 'gold', 12)
        lathe([(.02, .025), (.012, .05), (.011, .05), (.019, .025)], (0, 0, .07), 'glow#ffe8b8*.9', 16)
    lathe([(0, 0), (.055, 0), (.055, .003), (0, .003)], (-.13, -.09, .354), 'cloth#f0a8bc', 26, flute=(12, .06))
    # bathroom
    with at(.22, .1, .3535):
        lathe([(0, .012), (.03, .012), (.05, .025), (.056, .05), (.06, .053), (.057, .056), (.05, .05), (.044, .028), (0, .022)], m='gloss#fbfbf8', seg=28)
        cyl(.05, .003, (0, 0, .043), 'liquid#9fd8e8', seg=24)
        for i in range(9):
            ball(rand(.005, .011), (.03*math.cos(i*2.4), .03*math.sin(i*2.4), .049), 'snow', seg=8, rows=5)
        for x in sides():
            for y in sides():
                ball(.0075, (x*.03, y*.03, .0075), 'gold', seg=10, rows=7)
        tube([(0, .062, 0), (0, .062, .08), (0, .05, .09), (0, .036, .08)], .003, 'gold', 8, 4)
    with at(.31, .1, .3535):
        lathe([(.013, 0), (.007, .008), (.007, .045), (.022, .06), (.024, .068), (.02, .066), (0, .058)], m='gloss#fbfbf8', seg=20)
        extr(circ(.022, 22), .004, (0, .0605, .13), 'gold', b=.001)
        extr(circ(.019, 22), .006, (0, .0605, .13), 'chrome', b=0)
    # dining room and lounge
    with at(-.19, .02, .055):
        lathe([(.03, 0), (.028, .006), (.008, .014), (.008, .07), (.03, .078), (.072, .079), (.074, .083), (.072, .087), (0, .087)], m='wood~.3#9c6d3e', seg=30)
        for a in (0, 90, 180, 270):
            with at(rot=(0, 0, a+20)):
                with at(0, -.095, 0):
                    box(.04, .036, .006, (0, 0, .042), 'paint#e86a8a', b=.002)
                    for x in sides():
                        for y in sides():
                            rod((x*.016, y*.014, 0), (x*.016, y*.014, .043), .0028, w, seg=7)
                    box(.04, .005, .045, (0, -.017, .052), 'paint#e86a8a', b=.002)
                lathe([(0, 0), (.009, 0), (.0135, .0025), (0, .0015)], (0, -.045, .087), 'ceramic#ffffff', 16)
        lathe([(.008, 0), (.011, .008), (.006, .016), (.009, .02)], (0, 0, .087), 'ceramic#4a8ac0', 14)
        for i in ring(6, .006):
            ball(.0055, (0, 0, .112+.003), 'gloss#f0c83a', seg=8, rows=6)
    with at(.215, .1, .055):
        for x in sides():
            rbox(.026, .075, .055, .01, (x*.086, 0, .006), 'cloth#7ac0b8')
            rbox(.07, .06, .022, .008, (x*.036, -.004, .028), 'cloth#8ad0c8')
        rbox(.18, .07, .03, .008, (0, 0, .006), 'cloth#7ac0b8')
        rbox(.18, .03, .085, .012, (0, .028, .01), 'cloth#7ac0b8')
        for x in sides():
            rbox(.035, .012, .035, .005, (x*.055, .002, .049), 'cloth#f0c84a', (-18, 0, x*15))
    box(.12, .08, .003, (.215, -.03, .055), 'cloth#d8688a', b=.001)
    with at(.215, -.03, .058):
        box(.07, .04, .006, (0, 0, .024), 'wood~.3#9c6d3e', b=.002)
        for x in sides():
            for y in sides():
                rod((x*.03, y*.015, 0), (x*.03, y*.015, .025), .003, 'wood~.3#9c6d3e', seg=7)
        box(.02, .014, .004, (.01, 0, .03), 'paint#3f7fc0', (0, 0, 20), b=.001)
    # front path and picket fence
    box(.12, .05, .004, (.02, -.215, .035), 'stone', b=.001)
    for s in sides():
        for i in range(8):
            extr([(-.009, 0), (.009, 0), (.009, .055), (0, .067), (-.009, .055)], .005, (s*(.115+i*.041), -.225, .035), w, b=.001)
        for z in (.05, .075):
            box(.31, .004, .008, (s*.258, -.221, z), w, b=.001)


@asset('play', 'spinning-top-striped', TY+' one-tap-casual', 'tin toy')
def _():
    with node('top', 0, 0, .005, (12, 0, 0)):
        lathe([(0, 0), (.004, .003), (.0065, .012), (.0085, .022), (.012, .026), (.02, .0285), (.03, .036)], m='chrome', seg=36, sm=2, soft=70)
        # litho-printed shell: bands, triangles and stars laid out by angle and height
        prof = spline([(.0295, .0355), (.052, .052), (.079, .073), (.0915, .0885), (.0935, .0975), (.0885, .108), (.07, .1235), (.045, .1355), (.02, .1425), (.012, .1435)], 7)
        d_ = np.r_[0, np.cumsum(np.hypot(*np.diff(prof, axis=0).T))]
        at_z = lambda z: float(np.interp(z, prof[:, 1], d_))
        q_ = lambda d: (np.interp(d, d_, prof[:, 0]), np.interp(d, d_, prof[:, 1]))

        def strip(a0, a1, z0, z1, m, nu=6, nv=14):
            """Printed field between two edges, each an angle that may vary along the profile."""
            d0, d1 = at_z(z0), at_z(z1)

            def f(u, v):
                r, z = q_(d0+(d1-d0)*v)
                a = a0(v)*(1-u)+a1(v)*u
                return r*math.cos(a), r*math.sin(a), z
            sheet(f, nu, nv, m, 0, soft=70)
        tw = lambda v: -9*(q_(at_z(.108)+(d_[-1]-at_z(.108))*v)[0]-.012)*TAU/8
        for i in range(16):
            strip(lambda v: tw(v)+i*TAU/16, lambda v: tw(v)+(i+1)*TAU/16, .108, .1435, ('gloss#f4c430', 'gloss#2f8f4a')[i % 2])
        strip(lambda v: 0, lambda v: TAU, .0885, .108, 'gloss#2f62b0', 72, 5)
        for i in range(12):
            h = TAU/24
            strip(lambda v: i*TAU/12-h*(1-v), lambda v: i*TAU/12+h*(1-v), .0355, .0885, 'gloss#d8302a', 6, 10)
            strip(lambda v: i*TAU/12+h*(1-v), lambda v: i*TAU/12+h*(1+v), .0355, .0885, 'gloss#f4ecd8', 6, 10)
        for r, z in ((.0918, .0878), (.0893, .1086), (.0305, .0355), (.0135, .1437)):
            torus(r, .0017, (0, 0, z), 'gold', seg=72, seg2=6)
        for i in range(14):
            a = i*TAU/14
            with at(.0932*math.cos(a), .0932*math.sin(a), .0985, (0, 0, math.degrees(a)+90)):
                extr(star(5, .0062, .0027), .0014, m='gloss#ffe27a', b=.0004)
        # hum holes, twist-drive spindle and turned knob
        for i in ring(4, 0, 20):
            with at(.0815, 0, .1155, (0, 40, 0)):
                lathe([(.0052, 0), (.005, .001), (.0036, .0012), (.0034, -.001), (0, -.001)], m='gold', seg=18)
                cyl(.0034, .0004, (0, 0, -.0008), 'black', seg=14, b=0)
        lathe([(.0125, .1435), (.0125, .149), (.0095, .153), (.0075, .155)], m='chrome', seg=26)
        lathe([(.0052, .15), (.0052, .226), (0, .226)], m='chrome', seg=16)
        for q in (0, 1):
            t = np.linspace(0, 5*TAU, 90)
            tube(np.c_[.0053*np.cos(t+q*math.pi), .0053*np.sin(t+q*math.pi), .156+.066*t/t[-1]], .0011, 'chrome', 5, 0)
        lathe([(.007, 0), (.0125, .0025), (.0085, .007), (.0125, .0125), (.0195, .02), (.0205, .0275), (.0155, .0365), (.006, .0405), (0, .041)], (0, 0, .2235), 'gloss#d8302a', 38, sm=3, soft=70)
        torus(.0128, .0012, (0, 0, .2262), 'gold', seg=36, seg2=6)


@asset('play', 'yo-yo-and-marbles', TY+' physics-puzzle', 'toy glass balls')
def _():
    with at(-.03, 0, .0305, (0, 0, 25)):
        for s in sides():
            with at(rot=(0, s*90, 0)):
                lathe([(.006, .0045), (.013, .0042), (.026, .0052), (.0295, .0075), (.0305, .011), (.0292, .015), (.025, .0185), (.0215, .0195), (.0205, .0188), (0, .0188)], m='gloss#d8302a', seg=60, sm=1, soft=60)
                torus(.0207, .0009, (0, 0, .0192), 'gold', seg=52, seg2=6)
                torus(.0275, .0006, (0, 0, .0168), 'gloss#f8e6a8', seg=52, seg2=5)
                with at(0, 0, .0188):
                    lathe([(.0198, 0), (.0195, .0007), (0, .0009)], m='gloss#f4ecd8', seg=46)
                    with at(rot=(90, 0, 0)):
                        gemstar(5, .0165, .0066, .0034, 'gloss#2f62b0')
                        extr(star(5, .0185, .0082), .0026, (0, 0, 0), 'gold', b=.0004)
                    ball(.003, (0, 0, .003), 'gold', seg=16, rows=10)
        cyl(.0062, .01, m='wood~.28#c79a63', axis='x', seg=18)
        for i in range(5):
            torus(.0092+.0008*(i % 2), .0009, ((i-2)*.0016, 0, 0), 'rope#fbf6ea', axis='x', seg=30, seg2=5)
    # twisted two-ply string with a finger loop
    q = spline([(-.0205, .0045, .0405), (-.012, -.012, .057), (.006, -.036, .044), (.018, -.056, .008), (.012, -.078, .0014), (-.014, -.089, .0014), (-.034, -.078, .0014), (-.024, -.064, .0014), (-.034, -.052, .0016), (-.05, -.053, .0014)], 13)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    T = np.gradient(q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.cross(T, [.1, .2, 1.])
    X /= np.linalg.norm(X, axis=1)[:, None]
    Y = np.cross(T, X)
    for k in (0, math.pi):
        a = s/.0011+k
        tube(q+.0006*(np.cos(a)[:, None]*X+np.sin(a)[:, None]*Y), .0008, 'rope#fbf6ea', 5, 0)
    torus(.0095, .0012, (-.0595, -.0535, .0014), 'rope#fbf6ea', seg=30, seg2=6)
    ball(.0024, (-.0502, -.053, .0018), 'rope#fbf6ea', seg=10, rows=7)
    # marbles: coloured glass with twisted ribbons at the surface, cat's-eye vanes and a spare onionskin
    for i, (x, y, r, c, d) in enumerate(((.03, .0, .012, '#4aa8e0', '#f4f4f0'), (.056, -.022, .012, '#5ac06a', '#f0d03a'), (.052, .032, .016, '#e8703a', '#f8e8c0'), (.083, .008, .012, '#a05ad0', '#f0a0d0'), (.032, -.037, .0095, '#e0c030', '#d0402a'), (.0, .052, .012, '#e8e8f0', '#2f62b0'), (.08, -.045, .0105, '#d8303a', '#ffffff'))):
        with at(x, y, r, (i*47, i*31, i*70)):
            n0 = len(S.parts)
            ball(r, m='gem', seg=40, rows=26)
            p0, p1 = lin(c), lin(d)

            def sw(V, N, C, i=i, r=r):
                a = np.arctan2(V[:, 1], V[:, 0])
                z = V[:, 2]/r
                k = np.sin(a*(2+i % 2)+z*(2.2+.4*(i % 3))+1.2*waves(V/r, 1.6, i))
                e = np.sin(a*(2+i % 2)+z*(2.2+.4*(i % 3))+1.1+1.2*waves(V/r, 1.6, i))
                c1 = mix(p0*.75, p0*1.15, .5+.5*waves(V/r, 2.4, i+4))
                return mix(mix(c1, p1, (k-.62)*7), lin('#ffffff')*.95, (e-.9)*12)
            rework(S.parts[n0], None, sw)
    # drawstring pouch
    with at(.02, .1, 0):
        n0 = len(S.parts)
        lathe([(0, 0), (.026, .0005), (.0345, .009), (.034, .024), (.024, .037), (.0125, .0435), (.0125, .046), (.019, .053), (.0215, .0565), (.0195, .056), (.011, .047), (0, .046)], m='cloth#3a5a9a', seg=60, sm=3, soft=70)
        rework(S.parts[n0], lambda V, N: .0016*np.cos(np.arctan2(V[:, 1], V[:, 0])*13+waves(V, 40, 2))*np.clip((V[:, 2]-.016)/.02, 0, 1)+.0011*waves(V, 60, 3))
        for z in (.0437, .0457):
            torus(.0138, .0013, (0, 0, z), 'rope#f0d890', seg=30, seg2=6)
        for s in sides():
            tube([(s*.006, -.0125, .0448), (s*.014, -.024, .04), (s*.018, -.0345, .024), (s*.024, -.039, .004), (s*.03, -.046, .0015)], .0011, 'rope#f0d890', 6, 5)
            ball(.0026, (s*.0305, -.0465, .0026), 'gold', seg=12, rows=8)


@asset('play', 'toy-train-wooden', TY, 'nursery railway')
def _():
    Y, K = 'paint#e8b030', 'paint#3a3f48'

    def wheel(s, q, m):
        with at(s*.0345, q, .0175, (0, s*90, 0)):
            lathe([(0, -.0045), (.0145, -.0045), (.0185, -.0042), (.0185, -.0018), (.0165, -.0008), (.0165, .0032), (.0152, .0045), (.012, .0045), (.0112, .0032), (.0062, .0032), (.0055, .0045), (0, .0045)], m=m, seg=36, soft=40)
            for i in ring(5, .0087):
                cyl(.0017, .0002, (0, 0, .0032), 'black', seg=10, b=0)
            lathe([(.0036, .004), (.0036, .006), (.0024, .0072), (0, .0075)], m='wood~.28#c79a63', seg=16)

    def coach(y):
        rbox(.062, .112, .0165, .0035, (0, y, .0185), 'wood~.28#c79a63', k=3)
        for e in sides():
            lathe([(.007, 0), (.007, .003), (.0055, .0045), (0, .0048)], (0, y+e*.056, .0268), 'steel', 18, (-e*90, 0, 0))
            rivets([(s*.024, y+e*.0562, .0268) for s in sides()], .0018, (0, e, 0), 'brass', 8)
    for k, (y, c) in enumerate(((-.12, '#d8402a'), (.02, '#3f7fc0'), (.15, '#4a9a4a'))):
        with node(f'car_{k+1}', 0, y, 0):
            coach(0)
            for s in sides():
                for q in sides():
                    wheel(s, q*.034, Y if k else K)
            for q in sides():
                cyl(.0032, .062, (0, q*.034, .0175), 'wood~.28#c79a63', axis='x', seg=10)
            P = 'paint'+c
            if k == 0:
                # boiler with bands, face, smoke stack and cab
                with at(0, -.02, .0585):
                    lathe([(0, -.036), (.0195, -.036), (.0215, -.034), (.0215, .034), (0, .034)][::-1], m=P, seg=40, rot=(90, 0, 0))
                    for q in (-.026, -.004, .02):
                        torus(.0217, .0013, (0, q, 0), 'gold', axis='y', seg=36, seg2=6)
                    lathe([(.0165, 0), (.0165, .0025), (.0145, .004), (0, .0046)], (0, -.0358, 0), Y, 30, (90, 0, 0))
                    for s in sides():
                        ball(.0033, (s*.0062, -.0405, .0035), 'white', s=(1, .5, 1.2), seg=14, rows=9)
                        ball(.0017, (s*.0062, -.042, .003), 'black', s=(1, .6, 1.2), seg=10, rows=7)
                    tube([(-.0078, -.0402, -.0045), (0, -.0412, -.0078), (.0078, -.0402, -.0045)], .0011, 'black', 6, 5)
                box(.036, .066, .01, (0, -.02, .0345), 'wood~.28#c79a63', b=.0015)
                lathe([(.0085, 0), (.0085, .016), (.0095, .0185), (.0148, .027), (.0152, .031), (.0125, .0315), (.0085, .022), (0, .022)], (0, -.04, .0785), Y, 30)
                lathe([(.0088, 0), (.009, .004), (.007, .01), (.003, .0125), (.003, .0145), (0, .016)], (0, -.012, .079), 'gold', 24)
                with at(0, .0335, .035):
                    box(.052, .04, .03, m=P, b=.0025)
                    for x in sides():
                        for q in sides():
                            box(.007, .007, .0245, (x*.0222, q*.0162, .0295), P, b=.0012)
                    for x in sides():
                        extr(rrect(.028, .018, .003, 4, 0, .0145), .0018, (x*.0262, 0, 0), Y, 'yz', b=.0005)
                    with at(0, 0, .0535):
                        loft([[(x, q*.0275, z) for x, z in np.vstack([arc(.044, 126, 54, 12, 0, -.0355), arc(.0385, 54, 126, 12, 0, -.0355)])[::1]] for q in (1, -1)], K, soft=40)
                    # driver
                    lathe([(0, 0), (.0085, 0), (.0092, .004), (.0068, .012), (.0045, .0145)], (0, 0, .029), 'paint#3f7fc0', 22)
                    ball(.0068, (0, 0, .0475), 'wood~.28#c79a63', seg=20, rows=13)
                    for s in sides():
                        ball(.0008, (s*.0024, -.0065, .0485), 'black', seg=8, rows=5)
                hull([(x*w_, y_, z) for x in sides() for w_, y_, z in ((.026, -.056, .019), (.026, -.056, .026), (.006, -.07, .014), (.02, -.0675, .012), (.026, -.056, .012))], Y, .0012)
            elif k == 1:
                for e in (0, 1, 2):
                    with at(0, (e-1)*.034, .035):
                        lathe([(0, 0), (.0142, 0), (.0152, .001), (.0152, .034), (.0142, .035), (0, .035)], m='wood~.28#c79a63' if e != 1 else P, seg=34)
                        for z in (.006, .029):
                            lathe([(.0153, -.002), (.016, -.0014), (.016, .0014), (.0153, .002)], (0, 0, z), P if e != 1 else Y, 34)
                        lathe([(.0095, 0), (.0088, .0012), (0, .0012)], (0, 0, .035), Y if e == 1 else P, 26)
                        with at(0, 0, .0362):
                            extr(star(5, .0062, .0027), .0008, m='white', plane='xy', b=.0002)
            else:
                for x in sides():
                    for z in (.0365, .0505):
                        box(.0045, .106, .0115, (x*.0275, 0, z), P, b=.0012)
                    for q in (-.045, 0, .045):
                        box(.0065, .0075, .031, (x*.0275, q, .034), Y, b=.0012)
                for q in sides():
                    box(.052, .0045, .0255, (0, q*.0508, .0365), P, b=.0012)
                # cargo: animals and blocks peeking out
                with at(0, .026, .034):
                    c2 = '#e8b878'
                    sculpt([((0, 0, .012), None, (.016, .015, .016), 0, c2), ((0, -.004, .036), None, (.0125, .0115, .0115), 0, c2), ((0, -.0145, .0335), None, (.006, .005, .0045), 0, '#fbe8c8')]+[((s*.0092, 0, .0465), None, (.0045, .003, .0045), 0, c2) for s in sides()], .004, 40, 'paint')
                    for s in sides():
                        ball(.0014, (s*.0045, -.0152, .039), 'black', seg=8, rows=6)
                    ball(.0018, (0, -.0195, .0348), 'black', s=(1.3, .7, 1), seg=10, rows=6)
                box(.021, .021, .021, (-.011, -.03, .0345), Y, (0, 0, 14), b=.002)
                box(.02, .02, .02, (.013, -.028, .0345), 'paint#d8402a', (0, 0, -10), b=.002)
                extr([(-.0115, 0), (.0115, 0), (0, .015)], .018, (-.011, -.03, .0558), 'paint#3f7fc0', rot=(0, 0, 14), b=.0014)
                lathe([(0, 0), (.0085, 0), (.0085, .013), (0, .013)], (.013, -.028, .0547), 'wood~.28#c79a63', 24)
            if k:
                lathe([(.0055, 0), (.0055, .004), (.0035, .0065), (.0035, .009)], (0, -.0605, .0268), 'steel', 14, (90, 0, 0))
    # wooden track with grooves and puzzle joints
    for y, a in ((-.135, 0), (.06, 0)):
        with at(0, y, -.0135):
            o = np.vstack([[(-.045, -.0965), (-.006, -.0965)], arc(.011, 250, -70, 14, 0, -.0855)[::1], [(.006, -.0965), (.045, -.0965), (.045, .0965), (.0052, .0965)], [(.0052, .1035)], arc(.0098, -58, 238, 14, 0, .1095), [(-.0052, .1035), (-.0052, .0965), (-.045, .0965)]])
            extr(o, .0135, (0, 0, 0), 'wood~.28#c79a63', 'xy', b=.0012)
            for s in sides():
                box(.0075, .192, .0006, (s*.0345, 0, .0132), 'wood~.3#7a5a38', b=0)


@asset('play', 'slide-playground-tower', TY+' life-sim', 'park climbing frame children')
def _():
    r, b, y, dk = 'gloss#d8402a', 'gloss#3f7fc0', 'gloss#f0c030', 'rubber#3a3f48'
    for x in sides():
        for q in sides():
            cyl(.055, 2.86, (x*.65, q*.65, 0), b, seg=26)
            lathe([(.056, 0), (.066, .006), (.066, .05), (.045, .085), (0, .1)], (x*.65, q*.65, 2.85), y, 24)
            lathe([(.13, 0), (.13, .012), (.07, .03), (.058, .06)], (x*.65, q*.65, 0), 'steel', 24)
            bolts([(x*.65+.098*math.cos(a), q*.65+.098*math.sin(a), .013) for a in np.arange(4)*TAU/4+.8], .014)
            for z in (1.47, 2.24):
                lathe([(.057, -.035), (.066, -.028), (.066, .028), (.057, .035)], (x*.65, q*.65, z), 'steel', 24)
    # punched deck, skirt boards and roof panels with ribs
    box(1.3, 1.3, .05, (0, 0, 1.4), dk, b=.01)
    for s in sides():
        box(1.18, .04, .12, (0, s*.65, 1.34), y, b=.01)
        box(.04, 1.18, .12, (s*.65, 0, 1.34), y, b=.01)
    stamp(lambda: lathe([(.024, 0), (.022, .003), (.013, .0035), (.012, 0), (0, .0002)], m='black', seg=10), [((-.52+i*.13, -.52+j*.13, 1.4502), (0, 0, 1)) for i in range(9) for j in range(9)])
    hip(1.56, 1.56, .72, (0, 0, 2.74), r)
    for k in range(4):
        with at(0, 0, 2.74, (0, 0, k*90)):
            tube([(.9, .9, .02), (.0, 0, .75)], .035, y, 12, 0)
            tube([(-.9, -.93, .01), (.9, -.93, .01)], .03, y, 12, 0)
            for i in (-2, -1, 0, 1, 2):
                x = i*.29
                tube([(x, -.92, .035), (x, -abs(x)*1.02-.04, .775-.8*abs(x)*1.02-.03)], .016, r, 8, 0)
    lathe([(.08, 0), (.05, .05), (.06, .09), (0, .16)], (0, 0, 3.44), y, 22)
    with at(0, 0, 3.55):
        rod((0, 0, 0), (0, 0, .42), .014, 'steel', seg=10)
        sheet(lambda u, v: (.012+.42*u, .035*math.sin(u*7)*u, .27+(.13-.13*u)*v+.065*u), 14, 4, 'cloth#f0c030', .006)
    # side panels: barred rail on one side, noughts-and-crosses panel on the other
    for s in sides():
        tube([(s*.65, -.6, 2.24), (s*.65, .6, 2.24)], .03, y, 14, 0)
        tube([(s*.65, -.6, 1.55), (s*.65, .6, 1.55)], .03, y, 14, 0)
    for i in range(8):
        cyl(.016, .69, (.65, -.49+i*.14, 1.55), y, seg=12)
    with at(-.65, 0, 1.59, (0, 0, -90)):
        for i in range(3):
            for j in range(3):
                with at((i-1)*.27, 0, .1+j*.215):
                    cyl(.095, .17, m=(r, b, y)[(i+j) % 3], axis='y', seg=26, b=.012)
                    for q in sides():
                        if (i*j+i) % 2:
                            torus(.05, .012, (0, q*.087, 0), 'white', axis='y', seg=24, seg2=6)
                        else:
                            for t in (45, -45):
                                box(.13, .012, .024, (0, q*.089, 0), 'white', (0, t, 0), c=True, b=.003)
        for j in range(3):
            cyl(.012, 1.16, (0, 0, .1+j*.215), 'steel', axis='x', seg=10)
    # moulded slide: one curved trough with rolled lips and a bell-mouth hood
    P = spline([(0, -.64, 1.47), (0, -.86, 1.43), (0, -1.15, 1.24), (0, -1.75, .84), (0, -2.35, .45), (0, -2.75, .3), (0, -3.15, .27)], 6)
    n = len(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    U = np.cross([1., 0, 0], T)
    U *= np.sign(U[:, 2:])
    prof = np.array(spline([(-.36, .17), (-.335, .2), (-.305, .175), (-.285, .07), (-.24, .012), (0, 0), (.24, .012), (.285, .07), (.305, .175), (.335, .2), (.36, .17)], 3))
    k = len(prof)
    sheet(lambda u, v: tuple(P[min(n-1, int(round(v*(n-1))))]+[prof[int(round(u*(k-1)))][0], 0, 0]+U[min(n-1, int(round(v*(n-1))))]*prof[int(round(u*(k-1)))][1]), k-1, n-1, r, .022, soft=70)
    for v in (10, 20, 30):
        if v < n:
            q = P[v]-U[v]*.035
            box(.5, .05, .04, tuple(q), r, (math.degrees(math.atan2(T[v][2], -T[v][1]))*-1, 0, 0), c=True, b=.01)
    for x in sides():
        rod((x*.24, -2.72, 0), (x*.24, -2.72, .28), .028, b)
        rod((x*.24, -1.85, 0), (x*.24, -1.72, .8), .028, b)
        lathe([(.07, 0), (.07, .01), (.03, .02)], (x*.24, -2.72, 0), 'steel', 18)
        lathe([(.07, 0), (.07, .01), (.03, .02)], (x*.24, -1.85, 0), 'steel', 18)
        tube([(x*.36, -.66, 1.5), (x*.37, -.68, 1.95), (x*.28, -.7, 2.15), (0, -.7, 2.2)], .026, y, 12, 4)
        cyl(.016, .72, (x*.5, -.65, 1.52), y, seg=12)
    # stairs with grip treads and handrails
    for s in sides():
        beam((s*.31, 1.42, .02), (s*.31, .67, 1.44), .035, .13, y, (1, 0, 0))
        tube([(s*.33, 1.5, 0), (s*.33, 1.48, .75), (s*.33, 1.38, .86), (s*.33, .8, 1.98), (s*.33, .67, 2.08)], .022, b, 12, 3)
        for t in (.35, .7):
            rod((s*.33, 1.42-.75*t, 1.42*t+.05), (s*.33, 1.42-.75*t+.02, 1.42*t+.72-.1*t), .014, b)
        cap([(s*.33, 1.42-.75*(i+.6)/6, 1.42*(i+.6)/6+.02) for i in range(6)], .014, (s, 0, 0), b)
    for i in range(6):
        t = (i+.6)/6
        box(.59, .19, .035, (0, 1.42-.75*t, 1.42*t), dk, b=.008)
        for q in (-.06, -.02, .02, .06):
            box(.53, .012, .006, (0, 1.42-.75*t+q, 1.42*t+.034), 'black', b=.002)
    # fireman's pole with clamps, and a climbing net on the free side
    tube([(.66, .2, 2.62), (1.0, .2, 2.62), (1.09, .2, 2.55), (1.1, .2, 2.4), (1.1, .2, 0)], .024, 'steel', 12, 4)
    lathe([(.1, 0), (.1, .012), (.03, .03)], (1.1, .2, 0), 'steel', 20)
    for i in range(6):
        y0 = -.5+i*.09
        tube([(.7, y0, 1.36), (.98, y0*1.12+.02, .7), (1.2, y0*1.25+.04, .02)], .011, 'rope#3a5a9a', 7, 3)
    for j in range(6):
        t = (j+.5)/6
        x, z = np.interp(t, [0, .5, 1], [.7, .98, 1.2]), 1.36-1.34*t
        k_ = 1+.25*t
        tube([(x, (-.5+i*.09)*k_+.03*t, z) for i in range(6)], .011, 'rope#3a5a9a', 7, 0)
        rivets([(x+.006, (-.5+i*.09)*k_+.03*t, z) for i in range(6)], .017, (1, 0, 1), r, 8)
    extr(rrect(2.0, .7, .3, 6, 0, -3.45), .025, (0, 0, 0), 'rubber#7a4a3a', 'xy', b=.008)


@asset('play', 'swing-set-double', TY+' walking-sim', 'park playground children')
def _():
    g, y, r = 'gloss#3f9a5a', 'gloss#f0c030', 'gloss#d8402a'
    for x in sides():
        for q in sides():
            rod((x*1.72, q*.82, .02), (x*1.5, q*.03, 2.3), .043, g, seg=20)
            lathe([(.15, -.02), (.15, .02), (.13, .035), (.05, .04)], (x*1.72, q*.82, 0), 'concrete', 22)
            with at(x*1.71, q*.79, .1, (0, 0, 0)):
                lathe([(.046, -.03), (.056, -.022), (.056, .022), (.046, .03)], m='steel', seg=20, rot=(-q*18, -x*5, 0))
        tube([(x*1.635, .52, .87), (x*1.635, -.52, .87)], .03, g, 12, 0)
        for q in sides():
            lathe([(.045, -.04), (.055, -.03), (.055, .03), (.045, .04)], (x*1.635, q*.51, .87), y, 18, (90, 0, 0))
        # cast corner bracket
        with at(x*1.5, 0, 2.3):
            cyl(.085, .2, m=y, axis='x', seg=28, b=.02)
            for q in sides():
                rod((0, 0, 0), (x*.05, q*.18, -.5), .062, y, .055, 20)
            bolts([(x*.101, .05*math.cos(a), .05*math.sin(a)) for a in np.arange(3)*TAU/3+.5], .014, (x, 0, 0))
    cyl(.053, 3.1, (0, 0, 2.3), y, axis='x', seg=26)
    for k, x in enumerate((-.65, .65)):
        for s in sides():
            with at(x+s*.24, 0, 2.3):
                lathe([(.055, -.035), (.068, -.03), (.068, .03), (.055, .035)], m='steel', seg=24, rot=(0, 90, 0))
                box(.045, .05, .055, (0, 0, -.095), 'steel', b=.008)
                bolts([(e*.024, 0, -.07) for e in sides()], .014, lambda p: (1 if p[0] > 0 else -1, 0, 0))
        with node(f'swing_{k+1}', x, 0, 2.2, (14 if k else -9, 0, 0)):
            for s in sides():
                torus(.03, .008, (s*.24, 0, -.005), 'steel', axis='x', seg=20, seg2=7)
                link_chain((s*.24, 0, -.03), (s*.24, 0, -1.6), .062, .0065)
                # rubber hand sleeves
                hose([(s*.24, 0, -.75), (s*.24, 0, -1.12)], .017, 'rubber#3a3f48', pitch=1.1, seg=10, sm=0)
            if k:
                # belt seat, moulded and stitched
                sheet(lambda u, v: ((u-.5)*.5, (v-.5)*(.2-.09*abs(2*u-1)**3), -1.655-.075*(1-(2*u-1)**2)+.02*(2*v-1)**2), 26, 8, 'rubber#d8402a', .02, soft=70)
                for s in sides():
                    extr([(-.045, -.03), (.045, -.03), (.0, .05)], .012, (s*.236, 0, -1.635), 'steel', 'yz', b=.003)
                    bolts([(s*.243, e*.022, -1.65) for e in sides()], .008, (s, 0, 0))
            else:
                # toddler bucket seat
                n0 = len(S.parts)
                sculpt([((0, 0, -1.6), None, (.2, .17, .15), 0, '#d8402a')], .02, 60, 'rubber', cuts=[((0, 0, -1.52), None, (.175, .145, .17), 0, '#d8402a')]+[((s*.09, -.16, -1.63), None, (.055, .12, .07), 0, '#d8402a') for s in sides()])
                for s in sides():
                    extr(rrect(.05, .11, .012, 3), .012, (s*.215, 0, -1.55), 'steel', 'yz', b=.003)
                    bolts([(s*.222, 0, -1.55+e*.03) for e in sides()], .009, (s, 0, 0))
                tube([(-.19, -.085, -1.51), (0, -.17, -1.5), (.19, -.085, -1.51)], .013, y, 10, 5)
    # worn rubber mats under the seats
    for x in (-.65, .65):
        extr(rrect(.95, 1.5, .16, 6, x, 0), .025, m='rubber#4a4e54', plane='xy', b=.008)
        for i in range(5):
            box(.7, .02, .004, (x, -.5+i*.25, .024), 'rubber#6a6e74', b=.001)


@asset('play', 'seesaw-playground', TY, 'park children teeter')
def _():
    b, y, r, st = 'gloss#3f7fc0', 'gloss#f0c030', 'gloss#d8402a', 'steel'
    extr(rrect(.62, .86, .06, 5), .03, m='concrete', plane='xy', b=.008)
    for s in sides():
        o = np.vstack([[(-.33, 0), (.33, 0), (.3, .05)], spline([(.14, .3), (.09, .46), (.06, .545)], 3), arc(.06, 20, 160, 8, 0, .56), spline([(-.06, .545), (-.09, .46), (-.14, .3)], 3), [(-.3, .05)]])
        extr(o, .035, (s*.17, 0, .03), b, 'yz', b=.008, holes=[spline([(-.15, .1), (.15, .1), (.06, .33), (-.06, .33)], 3, True)])
        bolts([(s*.21, q*.28, .06) for q in sides()], .022)
        for q in sides():
            box(.08, .07, .012, (s*.215, q*.28, .03), st, b=.003)
        lathe([(.052, 0), (.052, .012), (.035, .02), (.03, .035), (0, .036)], (s*.187, 0, .59), st, 24, (0, s*90, 0))
    cyl(.03, .38, (0, 0, .59), st, axis='x', seg=20)
    for q in (-.2, .2):
        rod((-.17, q, .13), (.17, q, .13), .018, st, seg=12)
    with node('plank', 0, 0, .59, (12, 0, 0)):
        # box beam with a shaped plank, springs and end caps
        lathe([(.05, -.12), (.065, -.11), (.065, .11), (.05, .12)], m=r, seg=26, rot=(0, 90, 0))
        box(.1, 2.7, .07, (0, 0, .03), b, b=.014)
        extr(spline([(-.12, -.6), (-.105, -1.2), (-.13, -1.5), (0, -1.58), (.13, -1.5), (.105, -1.2), (.12, -.6), (.1, 0), (.12, .6), (.105, 1.2), (.13, 1.5), (0, 1.58), (-.13, 1.5), (-.105, 1.2), (-.12, .6), (-.1, 0)], 5, True), .035, (0, 0, .1), y, 'xy', b=.01)
        bolts([(s*.085, q, .135) for s in sides() for q in (-.58, -.25, .25, .55)], .014)
        for i, q in enumerate(np.linspace(-.5, .5, 7)):
            box(.17, .05, .002, (0, q, .1345), 'rubber', b=.0005) if i % 2 == 0 else None
        for s in sides():
            with at(0, s*1.28, .135, (0, 0, 0 if s > 0 else 180)):
                # moulded saddle seat with back lip and grip ribs
                n0 = len(S.parts)

                def seat(u, v):
                    x = (u-.5)*.36*(1-.18*(1-v)**2)
                    yy = -.2+.42*v
                    return x, yy, .035+.055*max(0, v-.6)**1.2*4-.028*math.sin(math.pi*v)*(1-(2*u-1)**2)-.03*abs(2*u-1)**4
                sheet(seat, 20, 20, r, .028, soft=70)
                for i in range(4):
                    tube([((u-.5)*.26, -.1+i*.055, seat(u, .24+i*.13)[2]+.002) for u in np.linspace(0.05, .95, 9)], .005, 'rubber', 6, 0)
                # T-bar with rubber grips and foot pegs
                tube([(0, -.31, 0), (0, -.32, .13), (0, -.3, .27)], .02, st, 14, 3)
                lathe([(.045, 0), (.045, .01), (.024, .022)], (0, -.31, 0), st, 20)
                tube([(-.17, -.27, .29), (-.09, -.295, .29), (.09, -.295, .29), (.17, -.27, .29)], .016, st, 12, 4)
                for e in sides():
                    with at(e*.135, -.281, .29, (0, 90, e*17)):
                        lathe([(0, -.052), (.02, -.05), (.0235, -.042)]+[(.0235-.003*(i % 2), -.036+i*.0085) for i in range(9)]+[(.026, .042), (.024, .05), (0, .052)], m='rubber#2f3338', seg=18)
                    rod((e*.05, -.36, -.07), (e*.24, -.36, -.07), .014, st)
                    hose([(e*.11, -.36, -.07), (e*.24, -.36, -.07)], .021, 'rubber', pitch=.7, seg=12, sm=0)
            lathe([(.0, 0), (.06, 0), (.075, .015), (.075, .035), (.05, .05), (0, .055)], (0, s*1.42, .03), 'rubber', 22, (180, 0, 0))
    # half-buried tyres as buffers, with tread
    for s in sides():
        with at(0, s*1.42, .0):
            t = np.linspace(-.05, math.pi+.05, 34)
            tube([(.0, .17*math.cos(a), .17*math.sin(a)) for a in t], .062, 'rubber', 18, 0, flat=1.15)
            for a in np.linspace(.08, math.pi-.08, 19):
                for e in sides():
                    with at(0, 0, 0, (math.degrees(a)-90, 0, 0)):
                        box(.045, .017, .012, (e*.024, 0, .224), 'rubber#1e1e20', (0, e*14, e*16), b=.003)
            lathe([(0, 0), (.36, 0), (.3, .02), (.2, .035), (0, .04)], (0, 0, -.005), 'soil#8a7a60', 34, flute=(7, .05))
