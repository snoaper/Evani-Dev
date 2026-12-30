"""Batch 3: shops and birds."""
from batch_03_parts import *  # noqa: F401,F403


# ---- shops
SH = 'tycoon city-builder life-sim open-world-crime-sandbox'


def mould(w, y, z, prof, m, ends=0.):
    """Moulding along X on the front at y: prof lists (out, up) from the wall."""
    P = np.array(prof, float)
    R = [np.c_[np.full(len(P), s*w/2)+s*P[:, 0]*ends, y-P[:, 0], z+P[:, 1]] for s in (-1, 1)]
    return loft(R, m, soft=30)


CORNICE = ((0, 0), (.05, 0), (.06, .05), (.1, .07), (.12, .13), (.2, .16), (.22, .24), (0, .24))
STRING = ((0, 0), (.04, .0), (.07, .04), (.07, .1), (.04, .13), (0, .13))


def pane_window(x, z, w, h, y, trim, frame, lit=None, head='flat', bars=(1, 1), curtain=None, box_=None):
    """Sash window let into a wall whose face is at y: surround, deep reveal, room behind and curtains."""
    with at(x, y, z):
        box(w, .03, h, (0, .0, 0), lit or 'gloss#1f2a33', b=0)
        if curtain:
            for s in sides():
                sheet(lambda u, v, s=s: (s*(w*.5-w*(.16+.12*v**2)*(u if s > 0 else 1-u)), -.022-.012*math.sin(u*19), .04+v*(h-.06)), 9, 3, curtain, .006)
        t = .075
        for s in sides():
            box(t, .13, h, (s*(w/2+t*.3), -.035, 0), frame, b=.008)
            box(.13, .07, h+.04, (s*(w/2+.115), -.035, -.02), trim, b=.012)
        for q in (0, h-.06):
            box(w, .1, .06, (0, -.03, q), frame, b=.008)
        box(w, .075, .05, (0, -.045, h*.5-.025), frame, b=.008)
        for i in range(bars[0]):
            box(.028, .05, h-.06, (-w/2+w*(i+1)/(bars[0]+1), -.032, .03), frame, b=.004)
        box(w-.02, .004, h-.1, (0, -.026, .05), 'glass#a8c4d0', b=0)
        box(w+.5, .2, .085, (0, -.08, -.1), trim, b=.02)
        for s in sides():
            box(.09, .11, .1, (s*(w/2+.1), -.05, -.2), trim, b=.02)
        if head == 'arch':
            q = np.vstack([arc(w/2+.2, 0, 180, 14), arc(w/2+.02, 180, 0, 14)])*[1, .52]
            slab(q, .11, .015, (0, -.04, h+.02), trim, n=1)
            extr(np.vstack([arc(w/2+.02, 0, 180, 14)])*[1, .52], .04, (0, -.01, h+.02), lit or 'gloss#1f2a33', b=0)
            slab([(-.06, 0), (.06, 0), (.085, .2), (-.085, .2)], .16, .015, (0, -.05, h+w*.25), trim, n=1)
        elif head == 'ped':
            box(w+.44, .12, .1, (0, -.05, h+.02), trim, b=.015)
            slab([(-w/2-.3, 0), (w/2+.3, 0), (0, .24)], .16, .02, (0, -.06, h+.12), trim, n=1)
        else:
            slab([(-w/2-.2, 0), (w/2+.2, 0), (w/2+.26, .2), (-w/2-.26, .2)], .1, .012, (0, -.035, h+.02), trim, n=1)
            slab([(-.07, 0), (.07, 0), (.1, .24), (-.1, .24)], .14, .015, (0, -.045, h+.02), trim, n=1)
        if box_:
            planter(w*.98, .2, .18, (0, -.2, -.02), box_, 60)


FLOW = ('#e84a6a', '#f4d03a', '#f8f4ee', '#b06ad0', '#f08a3a', '#e86aa0')


def blooms(pts, r, cols, m='leaf'):
    """Cheap many-petalled flower heads facing up and out, all in one mesh."""
    P, D, N, C, E = [], [], [], [], []
    for p, n in pts:
        n = np.asarray(n, float)/np.linalg.norm(n)
        u = np.cross(n, (0, 1, .3))
        u /= np.linalg.norm(u)
        v = np.cross(n, u)
        c = lin(pick(*cols))*rand(.85, 1.1)
        for k in range(6):
            a = k*TAU/6+rand(0, .4)
            d = u*math.cos(a)+v*math.sin(a)
            P.append(p)
            D.append(d+n*.25)
            N.append(n)
            C.append(np.clip(c*.7, 0, 1))
            E.append(np.clip(c, 0, 1))
    feathers(P, D, N, r, r*.95, C, m, .25, .3, 2, .1, .5, ends=E)


def planter(L, w, h, at_, m='wood#6a4a30', n=70, cols=FLOW, flowers=16, tall=.2):
    """Trough of leaves and flowers; at_ is the middle of its base."""
    with at(*at_):
        box(L, w, h, m=m, b=.015)
        box(L-.05, w-.05, .02, (0, 0, h-.005), 'soil', b=0)
        k = max(2, int(L/.22))
        foliage([((-L/2+L*(i+.5)/k, 0, h+tall*.35), 0) for i in range(k)], tall*.62, max(10, n//k), .11, .045)
        blooms([(np.array([rand(-.47, .47)*L, rand(-.5, .5)*w, h+tall*rand(.55, 1.)]), (rand(-.5, .5), rand(-1, .1), 1)) for _ in range(flowers)], .05, cols)


def lampion(x, y, z, m='paint#2a2b2e', shade='enamel#1d2a26'):
    """Gooseneck sign lamp."""
    lathe(rounded([(0, 0), (.05, 0), (.05, .015), (.02, .03), (0, .03)], .005, 1), (x, y, z), m, 14, (90, 0, 0))
    tube([(x, y, z), (x, y-.18, z+.1), (x, y-.36, z+.06), (x, y-.42, z-.04)], .014, m, 9, 4)
    lathe([(.03, .0), (.035, -.03), (.12, -.12), (.112, -.12), (.03, -.04), (0, -.03)][::-1], (x, y-.43, z-.02), shade, 18)
    dot(.04, (x, y-.43, z-.1), 'glow#ffdf9a*1.4', (1, 1, 1), 2)


def awning(x0, x1, y, z, cs, out=1.05, drop=.5, n=None, kind='scallop'):
    """Striped canvas on a folding frame, with a scalloped valance."""
    n = n or max(4, int((x1-x0)/.42))
    w = (x1-x0)/n
    for i in range(n):
        a = x0+i*w
        f = lambda u, v, a=a: (a+w*u, y-out*v, z-drop*v-.05*math.sin(math.pi*v)*(.5+.5*abs(2*((i+u)/n*3 % 1)-1)))
        sheet(lambda u, v: f(1-u, v), 2, 5, cs[i % 2], .014)
        q = [(a, 0), (a+w, 0), (a+w, -.13)]+[(a+w/2+w/2*math.cos(t), -.13-.075*math.sin(t)) for t in np.linspace(0, math.pi, 7)][1:-1]+[(a, -.13)]
        extr(q, .012, (0, y-out-.004, z-drop+.01), cs[i % 2], b=0)
    tube([(x0+.012, y-out, z-drop), (x1-.012, y-out, z-drop)], .02, 'chrome#b4b8bc', 9, 0)
    box(x1-x0+.06, .14, .13, (x0/2+x1/2, y-.05, z-.05), 'paint#d8d4ca', b=.02)
    for x in (x0+.12, x1-.12):
        rod((x, y-.02, z-.75), (x, y-out+.02, z-drop-.01), .016, 'chrome#b4b8bc', seg=9)
        box(.05, .04, .12, (x, y-.01, z-.81), 'chrome#b4b8bc', b=.008)


def drain(x, y, z1, m='paint#4a4e50'):
    tube([(x, y+.1, z1), (x, y-.05, z1-.12), (x, y-.05, z1-.3)], .045, m, 11, 4)
    rod((x, y-.05, z1-.28), (x, y-.05, .3), .042, m, seg=12)
    tube([(x, y-.05, .32), (x, y-.05, .24), (x, y-.14, .19)], .045, m, 11, 3)
    for z in np.arange(.8, z1-.4, 1.1):
        box(.14, .06, .05, (x, y-.03, z), m, b=.008)
    box(.2, .16, .18, (x, y-.0, z1-.03), m, b=.02, taper=1.2)


def aircon(x, y, z, a=0):
    with at(x, y, z, (0, 0, a)):
        for s in sides():
            box(.1, .8, .1, (s*.42, 0, 0), 'chrome#b4b8bc', b=.01)
        box(1.05, .8, .72, (0, 0, .1), 'paint#c9ccc8', b=.03)
        vent(.86, .5, 7, (0, -.417, .46), 'paint#1a1b1e', 'paint#b4b8b4', .03)
        lathe([(.3, 0), (.32, .0), (.32, .05), (.29, .05), (.29, .0)], (0, 0, .82), 'chrome#b4b8bc', 24)
        cyl(.285, .01, (0, 0, .825), 'paint#1a1b1e', seg=24, b=0)
        for i in range(5):
            box(.5, .07, .008, (0, 0, .845), 'chrome#b4b8bc', (12, 0, i*36), c=True, b=0)
        for r in (.1, .2):
            torus(r, .006, (0, 0, .872), 'chrome#b4b8bc', seg=20, seg2=5)
        tube([(.52, .2, .3), (.7, .25, .28), (.75, .3, .02)], .03, 'paint#1c1c1e', 8)


def chimney(x, y, z, m='brick', pots=2):
    box(.75, .5, .95, (x, y, z), m, b=.01)
    box(.85, .6, .09, (x, y, z+.95), 'stone#a8a49a', b=.02)
    box(.79, .54, .07, (x, y, z+.8), 'stone#a8a49a', b=.02)
    for i in range(pots):
        turn([(.1, 0), (.09, .1), (.075, .3), (.1, .33), (.1, .38), (.07, .38), (.07, .2), (0, .2)], .01, (x-.18+.36*i, y, z+1.03), 'stone#b9643f', 16)


def store(w=6., d=5., h=3.35, floors=1, wall='brick', front='walnut', trim='stone#c9c2b2', sign='enamel#2f4f5a', word='SHOP', ink='gold', awn=None, side=1, win=2, head='flat',
          room='glow#ffe4bc*.6', floor='wood#8a6238', cornice=True, quoins=True, curtain='cloth#e8e0d0', frame='white', door=None, th=None, lamps=2, arched=False, boxes=None, litup=None):
    """Shell of a shop facing -Y with a real display window: hollow, lit and glazed.
    Returns y of the front, the window's span, the door's x and the roof height."""
    H, y = .15+h*floors+.45, -d/2
    dp = .95  # depth of the display
    dx, dw = side*(w/2-1.0), 1.0
    a, b = sorted((-side*(w/2-.34), dx-side*(dw/2+.2)))
    block(w+.5, d+.7, .15, (0, -.05, 0), 'concrete~.4#b0aca2', cell=.6, r=.02, rough=.004, chips=2)
    # masses: the house behind, then piers and lintel round the opening
    box(w, d-dp, H-.15, (0, dp/2, .15), wall, b=0)
    for s in sides():
        box(.3, dp+.02, 2.75, (s*(w/2-.15), y+dp/2, .15), wall, b=0)
    box(w, dp+.02, H-2.88, (0, y+dp/2, 2.88), wall, b=0)
    box(w-.5, dp, .1, (0, y+dp/2, 2.8), 'paint#f0ece0', b=0)
    box(w-.5, dp-.1, .06, (0, y+dp/2+.05, .15), floor, b=0)
    box(w-.56, .04, 2.6, (0, y+dp-.03, .2), room, b=0)
    # timber front: stall riser with fielded panels, posts, transom, glazing bars
    L = b-a
    box(L, .16, .5, (a+L/2, y+.06, .15), front, b=.012)
    box(L+.06, .24, .06, (a+L/2, y+.03, .63), front, b=.018)
    n = max(2, int(round(L/1.0)))
    for i in range(n):
        slab(rrect(L/n-.18, .3, .01, 2, a+L*(i+.5)/n, .4), .03, .014, (0, y-.025, 0), front, n=2)
    for i in range(n+1):
        x = a+L*i/n
        t = .1 if i in (0, n) else .05
        box(t, .12, 2.15, (x, y+.05, .66), front, b=.012)
    box(L, .1, .07, (a+L/2, y+.05, 2.2), front, b=.012)
    for i in range(n*2):
        if i % 2:
            box(.03, .07, .5, (a+L*i/(2*n), y+.05, 2.25), front, b=.005)
    box(L-.04, .012, 1.56, (a+L/2, y+.05, .67), 'glass#b8d4dc', b=0)
    box(L-.04, .012, .52, (a+L/2, y+.05, 2.26), 'glass#e8d8a8', b=0)
    for i in range(n):  # warm strip lights inside
        box(L/n-.3, .08, .04, (a+L*(i+.5)/n, y+.3, 2.75), 'glow#ffe2b0*1.5', b=0)
    # pilasters with base and capital
    for x in (-w/2+.135, w/2-.135, dx-side*(dw/2+.13)):
        box(.24, .135, 2.6, (x, y-.046, .2), front, b=.014)
        box(.3, .2, .24, (x, y-.05, .15), front, b=.02)
        slab(rrect(.12, 1.7, .01, 2, x, 1.55), .03, .012, (0, y-.115, 0), front, n=2)
        box(.3, .2, .1, (x, y-.05, 2.7), front, b=.025)
    # door: glazed leaf set back, fanlight, step, brass
    dm = door or front
    with at(dx, y+.22, .21):
        for s in sides():
            box(.07, .3, 2.6, (s*(dw/2+.02), -.05, -.05), front, b=.01)
        box(dw, .12, .08, (0, 0, 2.08), front, b=.012)
        box(dw, .012, .44, (0, 0, 2.14), 'glass#e8d8a8', b=0)
        with node('door', -dw/2, 0, .0):
            with at(dw/2, 0, 0):
                for s in sides():
                    box(.12, .055, 2.06, (s*(dw/2-.07), 0, 0), dm, b=.008)
                for z, q in ((0, .62), (1.94, .12)):
                    box(dw-.2, .05, q, (0, 0, z), dm, b=.008)
                slab(rrect(dw-.4, .4, .01, 2, 0, .32), .03, .012, (0, -.03, 0), dm, n=2)
                box(dw-.24, .012, 1.34, (0, 0, .61), 'glass#b8d4dc', b=0)
                pull_ = [(side*-.42+.0, -.03, .85), (side*-.42, -.1, .9), (side*-.42, -.1, 1.2), (side*-.42, -.03, 1.25)]
                tube(pull_, .014, 'gold', 10, 3)
                slab(rrect(.3, .16, .01, 2), .008, .002, (.0, -.022, 1.52), 'white', n=1)
                text('OPEN', .075, (0, -.028, 1.485), 'paint#c8302a', t=.004)
                box(.2, .03, .035, (0, -.03, .78), 'gold', b=.006)
    box(dw+.12, .34, .07, (dx, y+.04, .15), 'stone#a8a49a', b=.02)
    box(dw-.2, .5, .015, (dx, y-.42, .15), 'cloth#3a3632', b=0)
    # fascia, letters, moulding, consoles
    box(w-.02, .16, .5, (0, y-.06, 2.86), sign, b=.012)
    slab(rrect(w-.5, .4, .02, 3, 0, 3.11), .03, .01, (0, y-.145, 0), sign, holes=[rrect(w-.58, .33, .015, 3, 0, 3.11)], n=1)
    mould(w+.02, y, 3.36, [(p*1.25, q) for p, q in CORNICE], trim, .5)
    mould(w+.0, y-.08, 2.8, [(p*.6, q*.45) for p, q in CORNICE], trim, .3)
    for s in sides():
        slab(rounded([(0, 0), (.09, .02), (.13, .16), (.12, .4), (.24, .5), (.26, .6), (0, .6)], .03, 3, True)*[-1, 1], .2, .02, (s*(w/2-.13), y-.1, 2.8), trim, 'yz', n=1)
    if word:
        text(word, th or .28, (0, y-.142, 3.11-(th or .28)/2), ink, t=.035)
    for i in range(lamps):
        lampion(-w/2+w*(i+.5)/lamps, y-.02, 3.72)
    if awn:
        awning(a-.1, b+.12, y-.1, 2.78, awn)
    # upper floors
    for f in range(1, floors):
        z = .15+h*f+.72
        for i in range(win):
            pane_window(-w/2+w*(i+.5)/win, z, min(1.15, w/win*.45), 1.5, y, trim, frame, 'glow#ffd890*.5' if litup == i else None, head, curtain=curtain, box_=boxes)
        if f > 1 or floors > 2:
            mould(w+.02, y, .15+h*f+.2, STRING, trim, .5)
    for s in sides():  # side and back openings
        with at(s*w/2, 0, 0, (0, 0, s*90)):
            for f in range(floors):
                pane_window(.35 if f else .9*s, .15+h*f+.95, .8, 1.25, 0, trim, frame, None, 'flat', curtain=curtain if f else None)
    with at(-w*.2, d/2, .15, (0, 0, 180)):
        box(.9, .06, 2.05, (0, 0, 0), 'paint#5a625f', b=.01)
        for s in sides():
            box(.08, .12, 2.1, (s*.49, 0, 0), trim, b=.01)
        box(1.06, .12, .1, (0, 0, 2.05), trim, b=.01)
        dot(.03, (.35, -.05, 1.0), 'chrome#b4b8bc')
        with at(1.4, 0, 1.9):
            vent(.5, .5, 5, (0, -.01, 0), 'paint#1a1b1e', 'chrome#b4b8bc', .04)
    if quoins:
        for s in sides():
            for i in range(int((H-3.75)/.33)):
                q = .34 if i % 2 else .24
                box(q, .06, .3, (s*(w/2-q/2+.02), y-.012, 3.75+i*.33), trim, b=.02)
                box(.06, .6-q, .3, (s*(w/2+.012), y+(.6-q)/2-.03, 3.75+i*.33), trim, b=.02)
    # parapet with coping and a felted roof behind it
    if cornice:
        mould(w+.04, y, H-.42, [(p*1.5, q*1.3) for p, q in CORNICE], trim, .7)
        k = int(w/.28)
        for i in range(k):
            box(.11, .13, .11, (-w/2+w*(i+.5)/k, y-.07, H-.5), trim, b=0)
    for s in sides():
        box(.2, d+.04, .3, (s*(w/2-.1), 0, H), wall, b=.01)
        box(w-.38, .2, .3, (0, s*(d/2-.1), H), wall, b=.01)
        box(.28, d+.14, .07, (s*(w/2-.09), 0, H+.3), trim, b=.02)
        box(w-.4, .28, .07, (0, s*(d/2-.09), H+.3), trim, b=.02)
    box(w-.4, d-.4, .04, (0, 0, H), 'concrete#77756f', b=0)
    drain(-side*(w/2-.02), y-.02, H-.45) if not quoins else drain(-side*(w/2-.4), y-.02, H-.45) if floors > 1 else None
    return y, a+.1, b-.1, dx, H+.04


def shelf(x0, x1, y, z, m='oak', w=.3):
    box(x1-x0, w, .035, ((x0+x1)/2, y, z), m, b=.008)


def aboard(x, y, lines, a=12, m='walnut'):
    """Chalk board on the pavement."""
    with at(x, y, .15, (0, 0, a)):
        for s in sides():
            with at(0, s*.17, 0, (s*12, 0, 0)):
                for q in sides():
                    box(.05, .035, .95, (q*.27, 0, 0), m, b=.006)
                for z in (.16, .9):
                    box(.52, .035, .06, (0, 0, z), m, b=.006)
                box(.5, .02, .7, (0, 0, .2), 'paint#20262a', b=0)
        with at(0, -.17, 0, (-12, 0, 0)):
            for i, t in enumerate(lines):
                text(t, .085, (0, -.013, .72-i*.15), 'paint#f4f0e0' if i else 'paint#f0c040', t=.004)


def crate(at_, L=.6, w=.4, h=.26, m='wood#b88a54', rot=(0, 0, 0)):
    """Slatted produce crate."""
    with at(*at_, rot=rot):
        box(L-.02, w-.02, .02, (0, 0, .01), m, b=0)
        for s in sides():
            for k in range(3):
                box(L, .016, h/3-.018, (0, s*(w/2-.008), k*h/3+.008), m, b=0)
                box(.016, w-.03, h/3-.018, (s*(L/2-.008), 0, k*h/3+.008), m, b=0)
            for q in sides():
                box(.035, .035, h, (s*(L/2-.03), q*(w/2-.03), 0), m, b=0)


def pile(n, L, w, r, at_, m, s=(1, 1, 1), jig=.3, sub=1, rows=None):
    """Fruit or buns heaped in rows."""
    k = max(1, int(L/(r*1.9)))
    q = max(1, int(w/(r*1.9)))
    c = 0
    for lay in range(4):
        for j in range(q-lay):
            for i in range(k-lay):
                if c >= n:
                    return
                dot(r*rand(.92, 1.06), (at_[0]+(i-(k-lay-1)/2)*L/k+rand(-jig, jig)*r*.3, at_[1]+(j-(q-lay-1)/2)*w/q, at_[2]+lay*r*1.35), pick(*m), s, sub)
                c += 1


def books(x0, x1, y, z, h=.26, cols=('#8a2f2a', '#2f5a4a', '#c8a04a', '#2f4a7a', '#5a3a5a', '#d8cdb0'), depth=.2):
    x = x0
    while x < x1-.03:
        t = rand(.03, .065)
        q = h*rand(.78, 1.05)
        c = pick(*cols)
        lean = rand(6, 11) if rand() < .08 else 0
        box(t, depth, q, (x+t/2, y, z), 'paint'+c, (0, lean, 0), b=0)
        if rand() < .6:
            for k in (.2, .75):
                box(t+.002, .004, .012, (x+t/2, y-depth/2, z+q*k), 'gold', (0, lean, 0), b=0)
        x += t+(.03 if lean else .003)


def hanger(x, y, z, out=.75):
    """Wrought bracket for a hanging sign; the sign hangs from its middle."""
    box(.03, .03, .5, (x, y-.015, z-.35), 'paint#2a2b2e', b=.005)
    rod((x, y, z), (x, y-out, z), .016, 'paint#2a2b2e', seg=9)
    dot(.03, (x, y-out-.01, z), 'paint#2a2b2e')
    t = np.linspace(0, 5.2, 18)
    tube([(x, y-.12-(.1-.012*q)*math.sin(q), z-.13+(.1-.012*q)*math.cos(q)) for q in t], .01, 'paint#2a2b2e', 7, 0)
    tube([(x, y, z-.32), (x, y-out*.4, z-.2), (x, y-out*.75, z)], .011, 'paint#2a2b2e', 7, 4)


def steam(at_, h, r=.03, n=3):
    for i in range(n):
        a = i*2.1
        tube([(at_[0]+r*2*math.cos(a), at_[1]+r*2*math.sin(a), at_[2]), (at_[0]+r*4*math.cos(a+1), at_[1]+r*3*math.sin(a+1), at_[2]+h*.35), (at_[0]+r*2*math.cos(a+2.5), at_[1]+r*3*math.sin(a+2), at_[2]+h*.7), (at_[0]+r*4*math.cos(a+3), at_[1], at_[2]+h)], [r*.3, r, r*1.2, r*.1], 'glass#ffffff', 9, 5)


@asset('buildings', 'cafe-corner-coffee', SH, 'shop storefront coffee restaurant')
def _():
    y, a, b, dx, t = store(wall='brick#8f5c44', front='enamel#2f4a40', sign='enamel#2f4a40', word='CAFE', awn=('canvas#3f6f5a', 'canvas#efe6d2'), room='glow#ffe4bc*.6', th=.3)
    # counter with cakes, cups and an espresso machine in the window
    box(b-a, .5, .1, ((a+b)/2, y+.42, .7), 'marble', b=.015)
    for i, c in enumerate(('#e8b0c0', '#5a3018', '#f4e0b0')):
        x = a+.5+i*.62
        lathe(rounded([(0, 0), (.09, 0), (.02, .03), (.02, .14), (.17, .15), (.17, .165), (0, .165)], .01, 2), (x, y+.4, .8), 'ceramic', 20)
        lathe(rounded([(0, 0), (.13, 0), (.13, .1), (0, .1)], .02, 2), (x, y+.4, .965), 'food'+c, 20)
        for k in range(8):
            dot(.017, (x+.105*math.cos(k*TAU/8), y+.4+.105*math.sin(k*TAU/8), 1.075), 'gloss#c8222a' if i != 1 else 'food#f4ead8')
    with at(b-.75, y+.45, .8):
        rbox(.62, .36, .4, (0, 0, .02), 'chrome', .02, .05)
        for s in sides():
            cyl(.03, .08, (s*.14, -.2, .2), 'paint#1a1b1e', seg=12)
            lathe([(0, 0), (.02, 0), (.034, .055), (.03, .055), (0, .01)], (s*.14, -.2, .03), 'ceramic', 14)
        for i in range(6):
            lathe([(0, 0), (.022, 0), (.034, .055), (.03, .055), (0, .01)], (-.22+i*.088, .02, .42), 'ceramic', 12)
    for z in (1.55, 1.95):
        shelf(a+.1, b-.1, y+.82, z, w=.2)
        for i in range(11):
            x = a+.25+i*(b-a-.5)/10
            if (i+int(z*10)) % 3:
                lathe([(0, 0), (.035, 0), (.045, .09), (.04, .09), (0, .01)], (x, y+.8, z+.035), pick('ceramic', 'ceramic#5a8a7a', 'ceramic#c86a4a'), 12)
            else:
                box(.12, .09, .2, (x, y+.8, z+.035), pick('paint#6a4a30', 'paint#2f4a40'), b=.012)
    # pavement tables, bistro chairs, menu
    block(6.5, 1.9, .15, (0, y-1.32, 0), 'concrete~.4#b0aca2', cell=.6, r=.02, rough=.004, chips=2)
    for x in (-1.95, -.3):
        with at(x, y-1.4, .15):
            turn([(0, 0), (.24, 0), (.24, .02), (.05, .05), (.03, .1), (.026, .66), (.08, .7), (0, .7)], .01, m='paint#2a2b2e', seg=20)
            turn([(0, .7), (.34, .7), (.35, .715), (.34, .735), (0, .735)], .006, m='marble', seg=30)
            for s in sides():
                lathe([(0, .0), (.05, 0), (.075, .008), (0, .006)], (s*.17, .02, .735), 'ceramic', 16)
                lathe([(0, 0), (.022, 0), (.036, .055), (.032, .055), (.02, .01), (0, .01)], (s*.17, .02, .74), 'ceramic', 16)
                cyl(.031, .004, (s*.17, .02, .783), 'liquid#5a3418', seg=14, b=0)
            lathe([(0, 0), (.035, 0), (.03, .1), (.022, .1), (0, .02)], (0, -.12, .735), 'glass#c8e0d0', 14)
            blooms([(np.array([rand(-.03, .03), -.12+rand(-.03, .03), .735+rand(.15, .19)]), (rand(-.4, .4), -.5, 1)) for _ in range(4)], .035, FLOW)
            for s in sides():
                with at(s*.62, 0, 0, (0, 0, s*90)):
                    cyl(.19, .03, (0, 0, .43), 'wood#a87a48', seg=22)
                    torus(.185, .012, (0, 0, .43), 'paint#2a2b2e', seg=22, seg2=6)
                    for q in sides():
                        tube([(q*.13, -.13, .43), (q*.16, -.17, 0)], .011, 'paint#2a2b2e', 8, 0)
                        tube([(q*.13, .12, 0), (q*.14, .14, .43), (q*.15, .19, .7), (q*.1, .22, .85), (0, .23, .9)], .011, 'paint#2a2b2e', 8, 4)
                    torus(.075, .008, (0, .205, .68), 'paint#2a2b2e', axis='y', seg=16, seg2=6)
                    torus(.12, .007, (0, 0, .2), 'paint#2a2b2e', seg=18, seg2=6)
    aboard(1.75, y-1.45, ('TODAY', 'LATTE 3', 'MOCHA 4', 'CAKE 3'))
    planter(.8, .28, .3, (2.72, y-.55, .15), 'enamel#2f4a40', 50, ('#f4f0e4', '#e84a6a'), 12)
    # the giant cup on the roof
    with at(-.3, -.9, t):
        turn([(0, .0), (.5, 0), (.95, .1), (1.0, .14), (.95, .15), (.5, .06), (0, .06)], .02, m='ceramic', seg=36)
        turn([(0, .06), (.34, .06), (.36, .12), (.6, .45), (.7, .95), (.66, .98), (.62, .94), (.54, .48), (0, .4)], .03, m='ceramic', seg=36, n=3)
        lathe([(.624, .52), (.692, .85), (.7, .85), (.632, .52)], m='enamel#2f6a52', seg=36)
        cyl(.62, .02, (0, 0, .86), 'liquid#6a3e20', seg=32, b=0)
        for r in (.45, .28, .12):  # latte art
            torus(r, .045, (0, 0, .878), 'food#f0dcb8', seg=26, seg2=6)
        tube([(.66, 0, .82), (.98, 0, .86), (1.05, 0, .62), (.85, 0, .4), (.6, 0, .4)], .065, 'ceramic', 14, 6)
        steam((0, 0, .9), 1.0, .06)
        rod((-.4, -.75, .17), (-.95, -.1, .19), .03, 'chrome', seg=10)
    aircon(1.9, 1.3, t, 90)


@asset('buildings', 'bookshop-old-town', SH, 'shop storefront books store')
def _():
    y, a, b, dx, t = store(w=5.5, floors=2, wall='brick#a5745a', front='wood#4a2418', sign='enamel#4f1f2a', word='BOOKS', room='glow#ffe4bc*.6', head='arch', curtain='cloth#7a3038', litup=0, frame='paint#e8e0cc')
    for z in (.72, 1.12, 1.52, 1.92):  # shelves full of spines
        shelf(a, b, y+.78, z, 'walnut', .26)
        books(a+.05, b-.05, y+.78, z+.035)
    for i in range(6):  # featured titles on stands
        with at(a+.35+i*(b-a-.7)/5, y+.38, .7, (-16, 0, rand(-8, 8))):
            c = ('#c8302a', '#2f6a9a', '#e0b040', '#3a7a5a', '#7a4a8a', '#d8703a')[i]
            box(.25, .045, .34, (0, 0, .06), 'paint'+c, b=.006)
            box(.235, .038, .33, (.012, 0, .065), 'paint#ece2c8', b=0)
            box(.16, .004, .025, (0, -.0245, .3), 'gold', b=0)
            box(.11, .004, .1, (0, -.0245, .14), 'paint#f0e6cc', b=0)
            box(.2, .1, .03, (0, .0, .02), 'walnut', b=.005)
    # hanging book sign
    hanger(-2.1, y-.02, 4.3)
    with at(-2.1, y-.48, 3.92):
        for s in sides():
            rod((0, s*.18, .2), (0, s*.18, .38), .006, 'paint#2a2b2e', seg=6)
        for s in sides():
            sheet(lambda u, v, s=s: (s*.0-.0+.05*math.sin(u*math.pi*.6)*1, s*.02+s*.3*u, -.18+.38*v), 6, 1, 'paint#ece2c8', .05)
        box(.035, .66, .43, (-.045, 0, -.2), 'enamel#4f1f2a', b=.01)
        for s in sides():
            for k in range(5):
                box(.006, .2, .012, (.085, s*.17, -.1+k*.055), 'paint#1a1b1e', b=0)
    # barrow of bargain books
    with at(-1.0, y-.62, .15, (0, 0, 0)):
        for s in sides():
            for q in sides():
                box(.05, .05, .55, (s*.62, q*.2, 0), 'walnut', b=.006)
        box(1.4, .52, .04, (0, 0, .55), 'walnut', b=.008)
        for s in sides():
            box(1.4, .025, .16, (0, s*.25, .57), 'walnut', b=.006)
        books(-.66, .66, -.11, .59, .2, depth=.17)
        books(-.66, .66, .1, .59, .22, depth=.17)
        box(.34, .02, .14, (0, -.27, .4), 'paint#f0e6cc', b=.004)
        text('SALE', .08, (0, -.284, .43), 'paint#a82a24', t=.004)
    for i in range(5):
        box(.26, .19, .045, (1.05+rand(-.02, .02), y-.5, .15+i*.046), 'paint'+pick('#8a2f2a', '#2f5a4a', '#2f4a7a'), (0, 0, rand(-14, 14)), b=.006)
    lathe([(.0, 0), (.1, 0), (.13, .3), (.115, .3), (0, .05)], (2.45, y-.35, .15), 'stone#b9643f', 18)
    tuft(26, .55, .035, .32, 'leaf', (2.45, y-.35, .42), .6)
    chimney(1.7, 1.2, t, 'brick#8a5a44')
    # dormer with a round window behind the parapet
    with at(-1.0, -.3, t):
        box(1.5, 1.6, 1.0, (0, 0, 0), 'tile#5a5c62', b=.02)
        slab([(-.95, 0), (.95, 0), (0, .8)], 1.9, .04, (0, .0, .98), 'tile#4e5056', n=1)
        slab([(-.8, 0), (.8, 0), (0, .67)], .05, .01, (0, -.955, 1.02), 'paint#e8e0cc', n=1)
        torus(.32, .05, (0, -.81, .55), 'stone#c9c2b2', axis='y', seg=26, seg2=8)
        cyl(.31, .03, (0, -.8, .55), 'glow#ffd890*.6', axis='y', seg=24, b=0)
        for q in (0, 90):
            box(.6, .03, .03, (0, -.83, .55), 'paint#e8e0cc', (0, q, 0), c=True, b=.004)


@asset('buildings', 'flower-shop-pastel', SH, 'shop storefront florist plants store')
def _():
    y, a, b, dx, t = store(wall='plaster~.45#f0cfd4', front='paint#f4f0e6', sign='enamel#7aa88a', word='FLOWERS', ink='white', awn=('canvas#f0a8b8', 'canvas#fdf6ee'), trim='paint#f8f2e6', room='glow#ffe4bc*.6', quoins=False, th=.27)
    block(6.5, 1.5, .15, (0, y-1.1, 0), 'concrete~.4#b8b2a8', cell=.6, r=.02, rough=.004, chips=2)
    def bucket(x, yy, z, c, r=.15, h=.28, tall=.34, kind=0):
        lathe([(0, 0), (r*.78, 0), (r*.98, h), (r*1.06, h+.012), (r*1.02, h+.024), (r*.92, h), (r*.75, .03), (0, .03)], (x, yy, z), ('chrome#b4b8bc', 'paint#8fb8a0', 'paint#e8b8c0')[kind % 3], 18)
        pts = []
        for i in range(8):
            q, k = i*2.4, r*.95*math.sqrt((i+.5)/8)
            e = np.array([x+1.35*k*math.cos(q), yy+1.35*k*math.sin(q), z+h+tall*rand(.62, 1.)])
            tube([(x+.4*k*math.cos(q), yy+.4*k*math.sin(q), z+h*.6), e], .006, 'leaf#5f8f3a', 5, 0)
            pts.append((e, (math.cos(q)*.6, math.sin(q)*.6-.5, 1)))
        blooms(pts, .072, (c,))
        foliage([((x, yy, z+h+tall*.3), 0)], r*1.0, 26, .14, .05)
    C = ('#e84a6a', '#f4c83a', '#f8f4ee', '#b06ad0', '#f08a3a', '#e86aa0', '#6a8ae0', '#d83a3a')
    for lv, (yy, z) in enumerate(((y-.98, .15), (y-.6, .45))):  # stepped stand
        if lv:
            box(3.7, .38, .045, (-1.05, yy, z-.045), 'wood#b88a54', b=.008)
            for x in (-2.8, -1.05, .7):
                box(.05, .34, .26, (x, yy, .15), 'wood#b88a54', b=.006)
        for i in range(7-lv):
            bucket(-2.72+i*.56+lv*.28, yy, z, C[(i+lv*3) % 8], kind=i+lv)
    # orchids and wreaths in the window
    for i in range(6):
        x = a+.35+i*(b-a-.7)/5
        lathe([(0, 0), (.07, 0), (.09, .14), (.08, .14), (0, .03)], (x, y+.4, .7), pick('ceramic', 'stone#b9643f', 'ceramic#8fb8d0'), 16)
        foliage([((x, y+.4, .92), 0)], .1, 16, .15, .06)
        blooms([(np.array([x+rand(-.1, .1), y+.36+rand(-.08, .05), rand(.95, 1.2)]), (rand(-.4, .4), -1, .6)) for _ in range(6)], .05, (C[(i*3) % 8],))
    for x in (a+.8, b-.8):
        torus(.22, .05, (x, y+.8, 1.75), 'leaf#4f7f3a', axis='y', seg=20, seg2=7)
        blooms([(np.array([x+.23*math.cos(q), y+.74, 1.75+.23*math.sin(q)]), (.3*math.cos(q), -1, .3*math.sin(q))) for q in np.arange(9)*TAU/9], .06, ('#e86aa0', '#f8f4ee'))
    for s in sides():  # hanging baskets
        x = s*2.82
        hanger(x, y-.135, 2.55, .5)
        ball(.17, (x, y-.52, 2.2), 'wood#7a5a38', (1, 1, .8), seg=16, rows=6, hi=0)
        for q in range(3):
            c = q*TAU/3
            rod((x+.16*math.cos(c), y-.52+.16*math.sin(c), 2.2), (x, y-.52, 2.55), .004, 'paint#2a2b2e', seg=5)
        foliage([((x, y-.52, 2.24), 0)], .2, 44, .12, .05)
        blooms([(np.array([x+rand(-.22, .22), y-.52+rand(-.22, .16), rand(2.12, 2.4)]), (rand(-1, 1), -1, .7)) for _ in range(14)], .055, ('#e84a6a', '#b06ad0', '#f8f4ee'))
    # climbing rose up the corner and over the roof
    P = [(-2.95, y-.06, .15), (-2.86, y-.08, 1.2), (-2.97, y-.08, 2.4), (-2.8, y-.16, 3.3), (-2.4, y-.2, 3.72), (-1.7, y-.12, 3.86), (-.9, y-.12, 3.9)]
    tube(P, [.03, .026, .022, .018, .015, .01, .005], 'wood#5a4630', 9, 5)
    Q = spline(P, 8)
    foliage([(tuple(q), 0) for q in Q[4::3]], .2, 15, .11, .06)
    blooms([(Q[int(rand(6, len(Q)-1))]+[rand(-.16, .16), rand(-.2, -.1), rand(-.14, .14)], (rand(-.4, .4), -1, .4)) for _ in range(30)], .07, ('#e8567a', '#f8b0c0'))
    # glasshouse on the roof
    with at(.7, .7, t):
        box(2.4, 1.8, .3, (0, 0, 0), 'paint#f4f0e6', b=.02)
        for x in np.linspace(-1.15, 1.15, 5):
            for s in sides():
                box(.05, .05, .9, (x, s*.85, .3), 'paint#f4f0e6', b=.008)
                beam((x, s*.87, 1.18), (x, 0, 1.75), .05, .05, 'paint#f4f0e6')
        for s in sides():
            box(2.4, .06, .06, (0, s*.86, 1.17), 'paint#f4f0e6', b=.01)
            box(2.3, .015, .85, (0, s*.84, .32), 'glass#c8e8dc', b=0)
            loft([np.array([(-1.15, s*.87, 1.21), (1.15, s*.87, 1.21), (1.15, s*.87, 1.225), (-1.15, s*.87, 1.225)])-[0, 0, .03], np.array([(-1.15, 0, 1.76), (1.15, 0, 1.76), (1.15, 0, 1.775), (-1.15, 0, 1.775)])-[0, 0, .03]], 'glass#c8e8dc', soft=20)
        box(2.45, .08, .07, (0, 0, 1.74), 'paint#f4f0e6', b=.015)
        foliage([((x, 0, .75), 0) for x in (-.8, -.25, .3, .85)], .35, 26, .25, .1)


@asset('buildings', 'toy-store-bright', SH, 'shop storefront toys store')
def _():
    y, a, b, dx, t = store(floors=2, wall='plaster~.45#f0c23c', front='gloss#2f8f92', sign='gloss#d83a3a', word='TOYS', ink='gloss#f6e04a', awn=('canvas#2f7fd0', 'canvas#f6e04a'), trim='paint#f8f2e6', room='glow#ffe4bc*.6', quoins=False, th=.3, head='arch', frame='gloss#2f7fd0', curtain=None, door='gloss#d83a3a')
    P = ('#d83a3a', '#2f7fd0', '#3fa84a', '#f6d02a', '#e87ab0', '#7a4ac0')
    # window: teddy, train, blocks, drum, balls
    with at(a+.55, y+.45, .7):
        f = '#a8713c'
        sdf([((0, 0, .17), None, (.13, .115, .15), 0, f), ((0, -.01, .39), None, (.11, .1, .1), 0, f), ((0, -.09, .37), None, (.045, .045, .038), 0, '#e0b888')] + [((s*.085, 0, .47), None, (.04, .025, .04), 0, f) for s in sides()]
            + [((s*.1, -.02, .25), (s*.17, -.09, .15), .042, .038, f) for s in sides()]+[((s*.07, -.06, .06), (s*.1, -.19, .05), .05, .045, f) for s in sides()], .018, 30, 'fur~.4')
        for s in sides():
            dot(.011, (s*.04, -.1, .415), 'gloss#15100d')
        dot(.015, (0, -.137, .385), 'gloss#15100d', (1.2, .7, .8))
        for s in sides():
            ball(.045, (s*.045, -.1, .295), 'gloss#d83a3a', (1, .4, .7), seg=12, rows=8)
    x0 = a+1.05
    for i in range(3):  # wooden train
        with at(x0+.2+i*.33, y+.32, .7):
            box(.28, .14, .06, (0, 0, .04), 'gloss'+P[i], b=.01)
            for s in sides():
                for q in sides():
                    cyl(.035, .02, (s*.09, q*.08, .035), 'gloss#f6d02a', axis='y', seg=14)
            if i:
                box(.25, .12, .09, (0, 0, .1), 'gloss'+P[i+2], b=.01)
                pile(4, .2, .1, .035, (0, 0, .2), ['gloss'+c for c in P])
            else:
                cyl(.055, .18, (-.04, 0, .15), 'gloss#3fa84a', axis='x', seg=16)
                box(.1, .13, .17, (.09, 0, .1), 'gloss#2f7fd0', b=.012)
                box(.14, .16, .025, (.09, 0, .27), 'gloss#f6d02a', b=.008)
                lathe([(.018, 0), (.018, .06), (.03, .08), (.03, .1), (0, .1)], (-.09, 0, .19), 'gloss#f6d02a', 12)
    for i, (x, z, q) in enumerate(((b-.62, 0, 10), (b-.38, 0, -8), (b-.5, .2, 22))):
        with at(x, y+.45, .7+z, (0, 0, q)):
            box(.2, .2, .2, m='gloss'+P[i], b=.018)
            text('ABC'[i], .12, (0, -.103, .04), 'white', t=.006)
    for z in (1.5, 1.95):
        shelf(a, b, y+.8, z, 'gloss#f6d02a', .26)
        for i in range(9):
            x = a+.2+i*(b-a-.4)/8
            k = (i+int(z*10)) % 3
            c = 'gloss'+P[(i*2+int(z*10)) % 6]
            if k == 0:
                dot(.09, (x, y+.78, z+.125), c, sub=2)
            elif k == 1:
                box(.17, .13, .22, (x, y+.78, z+.035), c, b=.01)
                box(.1, .004, .1, (x, y+.713, z+.1), 'white', b=0)
            else:
                cyl(.075, .11, (x, y+.78, z+.035), c, seg=16)
                torus(.076, .008, (x, y+.78, z+.14), 'gloss#f6d02a', seg=16, seg2=6)
    # letters' bunting and pencils as corner columns
    for s in sides():
        x = s*(3.0-.12)
        lathe([(0, 0), (.13, 0), (.13, 2.2), (.0, 2.2)], (x, y-.1, 4.05), 'gloss'+P[1 if s < 0 else 2], 6, soft=20)
        lathe([(.13, 0), (.04, .28), (0, .28)], (x, y-.1, 6.25), 'wood#e0b888', 6, soft=20)
        lathe([(.045, 0), (0, .11)], (x, y-.1, 6.51), 'gloss'+P[1 if s < 0 else 2], 6, soft=20)
        cyl(.135, .12, (x, y-.1, 3.93), 'chrome', seg=16)
        cyl(.13, .13, (x, y-.1, 3.8), 'gloss#e87ab0', seg=16)
    for i in range(14):
        q = (i+.5)/14
        z = 7.0-.35*math.sin(math.pi*((q*2) % 1))
        extr([(-.13, 0), (.13, 0), (0, -.26)], .012, (-2.8+5.6*q, y-.3, z), 'cloth'+P[i % 6], b=0)
    tube([(-2.8+5.6*q, y-.3, 7.0-.35*math.sin(math.pi*((q*2) % 1))) for q in np.linspace(0, 1, 41)], .008, 'rope', 6, 0)
    # roof: stacked blocks, a beach ball and a jack-in-the-box
    for x, z, c, l, r in ((-1.85, 0, 0, 'A', 6), (-1.05, 0, 1, 'B', -5), (-1.45, .72, 2, 'C', 14)):
        with at(x, -1.7, t+z, (0, 0, r)):
            box(.7, .7, .7, m='gloss'+P[c], b=.06)
            for q in (0, 90, 270):
                with at(0, 0, 0, (0, 0, q)):
                    slab(rrect(.54, .54, .04, 3, 0, .35), .02, .006, (0, -.355, 0), 'gloss#f8f2e6', n=1)
                    text(l, .36, (0, -.37, .17), 'gloss'+P[c], t=.02)
    with at(1.5, -1.6, t+.62):
        for i in range(6):
            q = np.linspace(i*TAU/6, (i+1)*TAU/6, 7)
            sheet(lambda u, v: (.62*math.cos(q[0]+u*TAU/6)*math.cos((v-.5)*math.pi*.999), .62*math.sin(q[0]+u*TAU/6)*math.cos((v-.5)*math.pi*.999), .62*math.sin((v-.5)*math.pi)), 6, 16, 'gloss'+(P[i % 3] if i % 2 else '#f8f2e6'), .01)
        cyl(.1, .02, (0, 0, .61), 'gloss#f8f2e6', seg=16)
    # a rocking horse waits outside
    with at(-2.35, y-.75, .15, (0, 0, -62), ):
        for s in sides():
            tube([(s*.14, -.5, .13), (s*.14, -.25, .03), (s*.14, .15, .02), (s*.14, .45, .1)], .022, 'gloss#d83a3a', 9, 5)
        sdf([((0, -.17, .5), (0, .18, .48), .115, .11), ((0, -.2, .54), (0, -.33, .75), .075, .055), ((0, -.33, .76), (0, -.45, .68), .055, .038)] + [((s*.07, yy, .44), (s*.13, yy*1.5, .08), .045, .028) for s in sides() for yy in (-.18, .18)], .03, 34, 'gloss#f8f2e6')
        slab(rrect(.2, .24, .06, 4), .05, .02, (0, .02, .59), 'gloss#2f7fd0', 'xy', n=2)
        for i in range(7):
            dot(.04, (0, -.17-.022*i, .67+.032*i), 'gloss#7a4a2a', (.5, 1, 1))
        tube([(0, .28, .52), (0, .4, .5), (0, .43, .32)], [.03, .045, .008], 'gloss#7a4a2a', 9)
        for s in sides():
            dot(.011, (s*.043, -.365, .765), 'gloss#15100d')
        rod((-.16, -.29, .68), (.16, -.29, .68), .014, 'gloss#f6d02a', seg=10)


@asset('buildings', 'barber-shop-pole', SH, 'shop storefront hair salon')
def _():
    y, a, b, dx, t = store(w=4.6, wall='brick#a8988a', front='enamel#22325a', sign='enamel#22325a', word='BARBER', awn=('canvas#c42a30', 'canvas#f4f1ea'), room='glow#ffe4bc*.6', floor='marble')
    # chair, mirror and bottles in the window
    x = (a+b)/2-.35
    with at(x, y+.5, .15, (0, 0, 28)):
        turn([(0, 0), (.24, 0), (.24, .03), (.06, .07), (.05, .34), (.12, .38), (0, .38)], .01, m='chrome', seg=24)
        rbox(.48, .46, .13, (0, 0, .4), 'leather#a82a28', .035, .06)
        with at(0, .22, .5, (-12, 0, 0)):
            rbox(.46, .11, .55, (0, 0, .02), 'leather#a82a28', .035, .05)
            rbox(.26, .1, .16, (0, .01, .62), 'leather#a82a28', .035, .045)
            rod((0, .03, .5), (0, .03, .68), .015, 'chrome', seg=8)
        for s in sides():
            tube([(s*.27, .2, .5), (s*.28, .16, .7), (s*.28, -.18, .7), (s*.27, -.22, .5)], .018, 'chrome', 10, 3)
            rbox(.07, .32, .045, (s*.28, -.02, .71), 'leather#a82a28', .015, .02)
        tube([(0, -.2, .42), (0, -.42, .25)], .02, 'chrome', 9, 0)
        box(.34, .16, .025, (0, -.46, .2), 'chrome', (20, 0, 0), b=.008)
    slab(rrect(.7, .95, .3, 7, b-.55, 1.6), .03, .01, (0, y+.88, 0), 'gold', holes=[rrect(.62, .87, .27, 7, b-.55, 1.6)], n=1)
    extr(rrect(.64, .89, .28, 7, b-.55, 1.6), .01, (0, y+.885, 0), 'chrome', b=0)
    shelf(b-1.0, b-.1, y+.78, .98, 'marble', .26)
    for i in range(7):
        c = pick('glass#3a8ad0', 'glass#c8862a', 'glass#4aa06a', 'ceramic')
        turn([(0, 0), (.028, 0), (.028, .1), (.012, .13), (.012, .16), (0, .16)], .006, (b-.93+i*.125, y+.76, 1.015), c, 14)
        cyl(.014, .025, (b-.93+i*.125, y+.76, 1.17), 'chrome', seg=10)
    # the pole: glass cylinder with true helical stripes
    with at(-2.02, y-.36, 1.25):
        tube([(0, .24, .1), (0, .1, .1), (0, 0, .02)], .025, 'chrome', 10, 3)
        tube([(0, .24, 1.15), (0, .1, 1.15), (0, 0, 1.22)], .025, 'chrome', 10, 3)
        turn([(0, -.1), (.03, -.08), (.05, -.03), (.12, .0), (.125, .06), (.1, .1), (0, .1)], .01, m='chrome', seg=28)
        turn([(0, 1.12), (.1, 1.12), (.125, 1.16), (.12, 1.22), (.07, 1.26), (0, 1.27)], .01, m='chrome', seg=28)
        ball(.095, (0, 0, 1.34), 'glow#fff4e0*1.1', seg=24, rows=14)
        n, k = 36, 34
        V = np.array([(.088*math.cos(i*TAU/n+j*.21), .088*math.sin(i*TAU/n+j*.21), .09+1.05*j/k) for j in range(k+1) for i in range(n)])
        bands = ('#f4f1ea', '#c42a30', '#f4f1ea', '#24509a')
        for q in range(4):
            F = [f for j in range(k) for i in range(n) if (i*8//n) % 4 == q for f in ((j*n+i, j*n+(i+1) % n, (j+1)*n+(i+1) % n), (j*n+i, (j+1)*n+(i+1) % n, (j+1)*n+i))]
            emit(V, F, 'gloss'+bands[q], soft=80)
        lathe([(.105, .09), (.105, 1.13)], m='glass', seg=28)
    # window gilding, bench, giant scissors on the roof
    extr(rrect(1.1, .02, .008, 2, x+.2, 2.02), .004, (0, y+.036, 0), 'gold', b=0)
    text('CUTS', .15, (x+.0, y+.038, 1.82), 'gold', t=.006)
    text('SHAVES', .11, (x+.3, y+.038, 1.66), 'gold', t=.006)
    with at(-.8, y-.62, .15):
        for s in sides():
            box(.06, .34, .42, (s*.45, 0, 0), 'paint#2a2b2e', b=.01)
        for k_ in range(3):
            box(1.1, .1, .035, (0, -.12+k_*.12, .42), 'wood#a87a48', b=.008)
    with at(0, -1.7, t+.15, (0, 0, 0)):
        box(1.5, .3, .25, (0, 0, -.15), 'enamel#22325a', b=.02)
        for s in sides():
            with at(0, s*.03, .75, (0, s*24, 0)):
                slab(rounded([(-.055, -.06), (.055, -.06), (.05, .4), (.0, 1.0), (-.035, .4)], .02, 2, True)*[s, 1], .045, .015, m='chrome#b4b8bc', n=2)
                tube([(0, 0, -.02), (s*.02, 0, -.22), (s*.04, 0, -.34)], [.05, .04, .04], 'enamel#c42a30', 12, 4)
                torus(.15, .042, (s*.06, 0, -.46), 'enamel#c42a30', axis='y', seg=26, seg2=10)
        bolt((0, -.06, .75), .045, 'gold', kind='pan')
    aircon(1.2, 1.2, t, 0)


@asset('buildings', 'pharmacy-green-cross', SH, 'shop storefront chemist medical store')
def _():
    y, a, b, dx, t = store(floors=2, wall='plaster~.45#e4ece4', front='paint#f2f4ee', sign='enamel#1f8a5a', word='PHARMACY', ink='white', trim='paint#cfdcd0', room='glow#ffe4bc*.6', head='ped', frame='paint#2f7a58', curtain='cloth#d8ece0', th=.26, lamps=3, floor='marble')
    # shelves of boxes and bottles, apothecary jars in front
    for z in (.95, 1.3, 1.65, 2.0):
        shelf(a, b, y+.8, z, 'paint#f2f4ee', .22)
        for i in range(19):
            x = a+.12+i*(b-a-.24)/18
            if (i*7+int(z*20)) % 4:
                h = rand(.12, .23)
                c = pick('#ffffff', '#4aa0d8', '#e86a5a', '#4ab88a', '#f0c84a')
                box(.13, .1, h, (x, y+.78, z+.035), 'paint'+c, b=.004)
                box(.132, .004, h*.25, (x, y+.7285, z+.035+h*.5), 'paint'+pick('#1f8a5a', '#24509a', '#c83a3a'), b=0)
            else:
                lathe([(0, 0), (.04, 0), (.04, .11), (.02, .14), (0, .14)], (x, y+.78, z+.035), pick('glass#c8862a', 'paint#f0ece0'), 12)
                cyl(.024, .035, (x, y+.78, z+.17), 'white', seg=10)
    for i, c in enumerate(('#2f9ad0', '#d8483a', '#3fa86a', '#e0a030')):
        x = a+.45+i*(b-a-.9)/3
        turn([(0, 0), (.08, 0), (.06, .03), (.13, .12), (.14, .3), (.08, .4), (.08, .43), (0, .43)], .02, (x, y+.36, .7), 'glass', 22)
        lathe(spline([(0, .1), (.11, .12), (.13, .2), (.128, .29), (0, .29)], 3), (x, y+.36, .7), 'liquid'+c, 20)
        turn([(0, .43), (.1, .43), (.1, .46), (.03, .48), (.035, .53), (0, .56)], .01, (x, y+.36, .7), 'glass#d8e8e0', 18)
    # projecting light-up cross, both faces
    with at(2.62, y-.1, 5.0):
        for z in (-.25, .25):
            rod((0, .1, z), (0, -.32, z), .025, 'chrome#b4b8bc', seg=10)
        with at(0, -.85, 0, (0, 0, 90)):
            def plus(r, q):
                return np.array([(-q, -r), (q, -r), (q, -q), (r, -q), (r, q), (q, q), (q, r), (-q, r), (-q, q), (-r, q), (-r, -q), (-q, -q)])
            slab(plus(.52, .19), .2, .02, m='enamel#17694a', n=1)
            for s in sides():
                for r, q, k in ((.47, .15, 1.5), (.35, .09, 1.1), (.23, .035, 1.5)):
                    p = plus(r, q)
                    tube(np.c_[p[:, 0], np.full(12, s*.11), p[:, 1]], .014, f'glow#3cff96*{k}', 7, 0, True)
    # serpent and bowl over the door, mortar on the roof
    with at(0, -1.7, t):
        box(1.3, 1.0, .3, m='paint#cfdcd0', b=.03)
        turn([(0, .3), (.36, .3), (.36, .36), (.2, .42), (.24, .5), (.5, .75), (.6, 1.15), (.66, 1.2), (.62, 1.24), (.54, 1.18), (.42, .8), (0, .62)], .03, m='marble', seg=36, n=3)
        tube([(.05, 0, .75), (.35, -.05, 1.35), (.55, -.08, 1.8)], [.12, .06, .07], 'marble', 16, 4)
        dot(.1, (.56, -.08, 1.83), 'marble', sub=2)
        with at(0, -.505, .84):
            bend(slab(plus(.16, .055), .03, .008, m='enamel#1f8a5a', n=1), lambda V: V+np.c_[np.zeros(len(V)), .8*V[:, 0]**2, np.zeros(len(V))])
    for x in (dx-.95, ):
        lathe([(0, 0), (.17, 0), (.21, .42), (.19, .42), (0, .36)], (x, y-.42, .15), 'ceramic#2f7a58', 20)
        rod((x, y-.42, .5), (x, y-.42, .85), .02, 'wood#5a4630', seg=8)
        foliage([((x, y-.42, 1.08), 0)], .26, 110, .09, .05)
    aircon(-1.7, 1.2, t, 0)
    aircon(1.7, 1.2, t, 0)


@asset('buildings', 'butcher-shop', SH, 'shop storefront meat store')
def _():
    y, a, b, dx, t = store(wall='brick#c9bfb2', front='enamel#ece6da', sign='enamel#8a2424', word='BUTCHER', awn=('canvas#8a2424', 'canvas#f4efe6'), room='glow#ffe4bc*.6', floor='marble', door='enamel#8a2424', th=.27)
    # tiled stall riser
    n = int((b-a)/.16)
    for i in range(n):
        for j in range(3):
            if (i+j) % 2 == 0:
                box((b-a)/n-.008, .02, .145, (a+(b-a)*(i+.5)/n, y-.055, .18+j*.15), 'ceramic#8a2424', b=.004)
    # hams, sausages and ribs on a rail
    rod((a, y+.55, 2.35), (b, y+.55, 2.35), .018, 'chrome', seg=10)
    for i in range(7):
        x = a+.3+i*(b-a-.6)/6
        tube([(x, y+.55, 2.38), (x+.02, y+.55, 2.33), (x, y+.55, 2.27)], .007, 'chrome#b4b8bc', 7, 3)
        if i % 3 == 0:
            p = lathe(spline([(0, -.52), (.09, -.5), (.13, -.36), (.105, -.18), (.045, -.06), (.03, 0), (0, .0)], 5), (x, y+.55, 2.27), 'gloss~.4#ffffff', 11, soft=80)
            paint(p, lambda V: mix('#a8483a', '#e8c0a0', .5+.5*waves(V+3, 18, 3)))
            dot(.03, (x, y+.55, 2.27), 'bone', (1, 1, 1.4))
        elif i % 3 == 1:
            for k in range(2):
                q = np.linspace(0, 1, 5)
                for j in range(5):
                    s = -1 if k else 1
                    tube([(x+s*.05*math.sin(j*.7+.2), y+.55, 2.27-j*.11), (x+s*(.09), y+.53, 2.215-j*.11), (x+s*.05*math.sin(j*.7+.9), y+.55, 2.165-j*.11)], [.012, .032, .012], 'gloss~.4#a83a2a', 7, 3)
        else:
            sheet(lambda u, v, x=x: (x-.13+.26*u, y+.55-.05*math.sin(u*math.pi), 2.26-.55*v), 10, 4, 'gloss~.4#b8443a', .045)
            for k in range(6):
                box(.022, .07, .56, (x-.11+k*.044, y+.51-.04*math.sin((k+.5)/6*math.pi), 1.7), 'bone', b=.008)
    # chilled counter with trays
    box(b-a, .55, .08, ((a+b)/2, y+.4, .69), 'chrome#b4b8bc', b=.01)
    for i in range(5):
        x = a+.33+i*(b-a-.66)/4
        slab(rrect(.5, .36, .03, 3), .03, .008, (x, y+.38, .77), 'white', 'xy', n=1)
        for k in range(6):
            p = (x-.16+(k % 3)*.16, y+.3+(k//3)*.16, .81)
            if i % 2:
                ball(.07, p, 'gloss~.4#c0392f', (1, .8, .3), seg=14, rows=7)
                dot(.018, (p[0]+.02, p[1], p[2]+.017), 'bone', (1, 1, .5))
            else:
                tube([(p[0]-.06, p[1], p[2]+.01), (p[0], p[1]-.015, p[2]+.018), (p[0]+.06, p[1], p[2]+.01)], [.012, .026, .012], 'gloss~.4#b8564a', 7, 3)
        tuft(8, .07, .012, .05, 'leaf', (x+.2, y+.5, .8), .6)
        box(.09, .008, .06, (x, y+.2, .79), 'white', (-20, 0, 0), b=0)
    # cleaver and steel crossed over the shop, pig above
    with at(0, -1.75, t):
        box(1.9, .8, .22, m='enamel#8a2424', b=.03)
        c = '#e39a92'
        with at(0, 0, .2):
            V = sdf([((-.55, 0, .72), (.38, 0, .76), .4, .36, c), ((.55, 0, .86), None, (.29, .26, .28), 0, c), ((.75, 0, .8), (.93, 0, .78), .135, .125, c), ((.46, 0, 1.0), (.3, 0, .9), .2, .24, c)]
                    + [((x, s*.2, .5), (x+.02, s*.21, .1), .125, .078, c) for x in (-.68, .34) for s in sides()], .06, 34, 'skin~3')
            paint(S.parts[-1], lambda V: mix(c, '#b8645c', .7*np.clip(np.exp(-((V[:, 0]-.9)/.1)**2)+step(V[:, 2], .3, .1), 0, 1)+.15*(waves(V+3, 5, 4)+1)))
            for s in sides():
                eye((.7, s*.185, .98), (.55, s, .2), .035, '#3a2416', .7, 'skin~3#d88c84')
                leaf(.3, .24, (.5, s*.13, 1.08), 'skin~3#d8847c', (0, -38, s*52), t=.03, droop=.5)
                dot(.028, (1.045, s*.042, .79), 'skin#7a3a36', (.5, .8, 1.2), 2)
                for x in (-.68, .34):
                    lathe([(0, 0), (.09, 0), (.08, .09), (0, .1)], (x+.02, s*.21, .0), 'gloss#6a3a34', 14)
            torus(.105, .025, (1.03, 0, .79), 'skin~3#d8807a', axis='x', seg=22, seg2=8)
            tube([(-.95, 0, .85), (-1.08, .04, .92), (-1.12, -.03, 1.0), (-1.05, -.06, .96), (-1.1, .0, .87), (-1.2, .02, .92)], [.035, .03, .026, .022, .018, .008], 'skin~3#d8908a', 9, 5)
            for k in (-.5, -.12, .2):  # butcher's cut lines
                tube([(k+.05*math.sin(q), -.385*math.cos(q*.8)-.012, .74+.36*math.sin(q)) for q in np.linspace(-.9, 1.1, 14)], .008, 'paint#7a2a24', 6, 0)
    aboard(-1.5, y-.72, ('FRESH', 'BEEF 9', 'PORK 7', 'LAMB 8'))
    chimney(2.0, 1.4, t, 'brick#b0a698')
    aircon(-1.7, 1.3, t, 0)


@asset('buildings', 'ice-cream-parlour', SH, 'shop storefront gelato dessert store')
def _():
    y, a, b, dx, t = store(w=5, wall='plaster~.45#a4dad2', front='paint#fbf4e8', sign='gloss#ee7fa0', word='GELATO', ink='white', awn=('canvas#ee9ab4', 'canvas#fbf4e8'), trim='paint#fbf4e8', room='glow#ffe4bc*.6', quoins=False, floor='marble', door='gloss#ee7fa0')
    C = ('#f6a8bc', '#fbf1d8', '#7a4a2c', '#a8dcb0', '#f8d060', '#e85a6a', '#b48ad0', '#8ad0e8')
    # tubs under curved glass
    box(b-a, .55, .12, ((a+b)/2, y+.42, .68), 'chrome', b=.02)
    for i in range(6):
        x = a+.27+i*(b-a-.54)/5
        box(.33, .4, .1, (x, y+.42, .79), 'chrome#b4b8bc', b=.01)
        blob(.15, (x, y+.42, .9), 'gloss~.4'+C[i], (1, 1.2, .5), n=.14, freq=3, sub=2)
        tube([(x+.05, y+.4, .95), (x+.1, y+.33, 1.12)], .009, 'chrome', 7, 0)
    for z in (1.4, 1.85):
        shelf(a, b, y+.82, z, 'gloss#ee7fa0', .2)
        for i in range(8):
            x = a+.2+i*(b-a-.4)/7
            if i % 2:
                lathe([(0, 0), (.02, 0), (.05, .1), (.055, .22), (.05, .22), (0, .1)], (x, y+.8, z+.035), 'glass', 14)
                dot(.05, (x, y+.8, z+.25), 'gloss'+C[(i*3) % 8])
            else:
                for k in range(4):
                    lathe([(0, 0), (.014, 0), (.036, .14), (.032, .14), (0, .02)], (x, y+.8, z+.05+k*.035), 'food#d8a45a', 10)
    # scalloped sprinkles along the fascia
    for i in range(46):
        x = -2.3+4.6*rand()
        if abs(x) > 1.0:
            box(.06, .012, .018, (x, y-.15, rand(3.0, 3.22)), 'gloss'+pick(*C), (0, rand(0, 180), 0), c=True, b=0)
    for i in range(12):  # drips from the cornice
        x = -2.4+4.8*(i+.5)/12
        l = rand(.12, .34) if abs(x) > 1.1 else rand(.1, .15)
        tube([(x, y-.3, 3.6), (x, y-.31, 3.6-l*.6), (x, y-.31, 3.6-l)], [.13, .075, .085], 'gloss#fbf1d8', 12, 4, flat=.55)
    box(4.98, .16, .12, (0, y-.27, 3.55), 'gloss#fbf1d8', b=.05)
    # roof cone: waffle grid, drooling scoops, cherry, wafer and sprinkles
    with at(0, -1.6, t):
        turn([(0, 0), (.42, 0), (.42, .1), (.2, .16), (0, .16)], .02, m='chrome', seg=28)
        r = lambda z: .07+.45*(z-.12)/1.3
        lathe([(.0, .1), (.07, .12), (.52, 1.42), (.56, 1.44), (.56, 1.54), (.5, 1.54), (0, 1.4)], m='food#d8a052', seg=30)
        for d in (1, -1):
            for i in range(12):
                q = np.linspace(.16, 1.4, 8)
                tube([(r(z)*1.012*math.cos(i*TAU/12+d*z*1.3), r(z)*1.012*math.sin(i*TAU/12+d*z*1.3), z) for z in q], .014, 'food#b8792e', 6, 0)
        for (x, yy, z, R, c) in ((-.05, 0, 1.78, .56, C[0]), (.06, -.02, 2.42, .47, C[1]), (-.02, 0, 2.95, .37, C[3])):
            blob(R, (x, yy, z), 'gloss~2'+c, (1, 1, .86), n=.05, freq=3, sub=3)
            for k in range(11):
                q = k*TAU/11+rand(-.1, .1)
                dot(R*.21, (x+R*.9*math.cos(q), yy+R*.9*math.sin(q), z-R*.52), 'gloss~2'+c, (1.1, 1.1, rand(.8, 1.6)), 1)
        blob(.33, (-.02, 0, 3.08), 'gloss#5a2e18', (1.06, 1.06, .62), n=.05, freq=4, sub=3)
        for k in range(9):
            q = k*TAU/9
            l = rand(.1, .3)
            tube([(-.02+.3*math.cos(q), .3*math.sin(q), 3.1), (-.02+.365*math.cos(q), .365*math.sin(q), 3.02-l*.3), (-.02+.375*math.cos(q), .375*math.sin(q), 2.98-l)], [.05, .045, .05], 'gloss#5a2e18', 9, 3)
        dot(.12, (0, 0, 3.36), 'gloss#c8222a', sub=3)
        tube([(0, 0, 3.46), (.03, 0, 3.6), (.1, 0, 3.7)], .012, 'leaf#5f8f3a', 7, 4)
        with at(.3, .1, 2.7, (0, 22, 0)):
            lathe([(0, 0), (.06, 0), (.06, 1.0), (0, 1.0)], m='food#c88a42', seg=16)
            coil(.062, .012, 7, .9, (0, 0, .05), 'food#8a5424', 14, 6)
        for i in range(44):
            q, k = rand(0, TAU), rand(.15, .95)
            x, yy, z, R = ((-.05, 0, 1.78, .57), (.06, -.02, 2.42, .48))[i % 2]
            p = np.array([math.cos(q)*math.sqrt(1-k*k), math.sin(q)*math.sqrt(1-k*k), k*.86])
            box(.075, .02, .02, tuple(np.array([x, yy, z])+p*R*1.01), 'gloss'+pick(*C[2:]), (rand(-40, 40), rand(-40, 40), rand(0, 180)), c=True, b=0)
    # pastel stools and a round table
    with at(-1.2, y-.72, .15):
        for x in (-.55, .55):
            turn([(0, 0), (.16, 0), (.16, .02), (.025, .05), (.025, .42), (0, .42)], .008, (x, 0, 0), 'chrome', 20)
            turn([(0, .42), (.17, .42), (.19, .45), (.17, .5), (0, .51)], .015, (x, 0, 0), 'gloss#ee7fa0', 26)
            torus(.187, .01, (x, 0, .45), 'chrome', seg=26, seg2=6)
        turn([(0, 0), (.2, 0), (.2, .02), (.03, .06), (.03, .7), (.1, .72), (0, .72)], .008, m='chrome', seg=22)
        turn([(0, .72), (.3, .72), (.3, .75), (0, .75)], .008, m='white', seg=30)
        lathe([(0, 0), (.05, 0), (.015, .02), (.015, .08), (.075, .16), (.07, .16), (0, .1)], (0, 0, .75), 'glass', 18)
        for k in range(3):
            dot(.042, (.03*math.cos(k*2.1), .03*math.sin(k*2.1), .925), 'gloss'+C[k], sub=2)


@asset('buildings', 'arcade-neon', SH, 'shop storefront games amusement')
def _():
    w = 7
    y, a, b, dx, t = store(w=w, floors=2, wall='plaster~.45#2f2848', front='paint#1c1a28', sign='paint#14121e', word=None, trim='paint#4a4270', room='glow#8a5ae0*.45', floor='gloss#3a1a5a', quoins=False, win=3, head='flat', frame='paint#4a4270', curtain=None, lamps=0, litup=1)
    N = ('#ff4ac0', '#3fe0ff', '#ffe04a', '#7aff5a', '#ff7a2a')
    # cabinets behind the glass
    k = 5
    for i in range(k):
        with at(a+.4+i*(b-a-.8)/(k-1), y+.55, .21, (0, 0, rand(-6, 6))):
            c = ('#e0304a', '#2f6ae0', '#f0b020', '#2fb070', '#a040d0')[i]
            o = [(-.3, 0), (.3, 0), (.3, 1.75), (-.26, 1.75), (-.3, 1.55), (-.14, 1.5), (-.02, 1.05), (-.36, .92), (-.36, .8), (-.26, .72)]
            for s in sides():
                slab(rounded(o, .03, 2, True), .03, .008, (s*.29, 0, 0), 'gloss'+c, 'yz', n=1)
            box(.55, .5, 1.7, (0, .04, .02), 'paint#1a1b1e', b=0)
            with at(0, -.1, 1.27, (-15, 0, 0)):
                box(.5, .03, .42, (0, 0, -.2), 'screen#1a2a6a*.9', b=0)
                for q in range(9):
                    box(.035, .008, .035, (rand(-.2, .2), -.018, rand(-.16, .16)), f'glow{N[q % 5]}*1.4', b=0)
            box(.54, .03, .16, (0, -.27, 1.57), f'glow{N[i]}*1.1', b=.004)
            with at(0, -.2, .975, (17, 0, 0)):
                box(.55, .32, .03, m='paint#2a2834', b=.006)
                rod((-.15, -.02, .03), (-.15, -.02, .1), .008, 'chrome#b4b8bc', seg=8)
                dot(.022, (-.15, -.02, .11), 'gloss#e0304a', sub=2)
                for q in range(4):
                    cyl(.018, .015, (.02+(q % 2)*.08, -.05+(q//2)*.07, .03), 'gloss'+N[q], seg=12)
            box(.2, .01, .2, (0, -.225, .3), 'chrome#b4b8bc', b=.004)
            for s in sides():
                box(.03, .008, .05, (s*.05, -.232, .4), 'glow#ff5a3a*1.2', b=0)
    # sign: letters on a stepped marquee ringed with chasing bulbs
    with at(0, y-.32, 3.62):
        slab(rounded([(-2.7, -.62), (2.7, -.62), (2.7, .2), (2.1, .2), (2.1, .5), (1.4, .5), (1.4, .8), (-1.4, .8), (-1.4, .5), (-2.1, .5), (-2.1, .2), (-2.7, .2)], .05, 3, True), .4, .03, m='gloss#2a1a5a', n=2)
        e = rounded(inset(np.array([(-2.7, -.62), (2.7, -.62), (2.7, .2), (2.1, .2), (2.1, .5), (1.4, .5), (1.4, .8), (-1.4, .8), (-1.4, .5), (-2.1, .5), (-2.1, .2), (-2.7, .2)][::1], float), .09), .04, 3, True)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([e, e[:1]]), axis=0), axis=1))]
        E = np.vstack([e, e[:1]])
        for i in range(74):
            q = i*L[-1]/74
            dot(.034, (np.interp(q, L, E[:, 0]), -.215, np.interp(q, L, E[:, 1])), 'glow#ffe8a0*1.5' if i % 2 else 'glow#ff9a3a*1.2')
        tube(np.c_[inset(e, .09)[:, 0], np.full(len(e), -.215), inset(e, .09)[:, 1]], .016, 'glow#3fe0ff*1.4', 8, 0, True)
        text('ARCADE', .56, (0, -.215, -.3), 'paint#1a1b1e', t=.05, w=.115)
        text('ARCADE', .56, (0, -.255, -.3), 'glow#ff4ac0*1.5', t=.03, w=.055)
        text('PLAY ALL NIGHT', .13, (0, -.21, .5), 'glow#ffe04a*1.3', t=.02)
    # neon bands climb the corners and wrap the cornice
    for z, c in ((4.55, N[1]), (6.62, N[0]), (6.78, N[1])):
        P = [(-w/2-.1, y+1.6, z), (-w/2-.1, y-.14, z), (w/2+.1, y-.14, z), (w/2+.1, y+1.6, z)]
        tube(rounded(P, .15, 3), .028, f'glow{c}*1.4', 9, 0)
        for x in np.linspace(-3.2, 3.2, 8):
            box(.03, .12, .03, (x, y-.09, z), 'chrome#b4b8bc', c=True, b=0)
    for s in sides():
        for j, c in enumerate((N[0], N[2], N[1])):
            tube([(s*(w/2-.16-.1*j), y-.1, 4.7), (s*(w/2-.16-.1*j), y-.1, 6.45-.2*j)], .022, f'glow{c}*1.4', 9, 0)
    # pixel invader and coin on the roof
    with at(0, -1.9, t):
        for s in sides():
            beam((s*.7, .5, 0), (s*.7, .06, .5), .06, .06, 'chrome#b4b8bc')
            box(.08, .08, .55, (s*.7, 0, 0), 'chrome#b4b8bc', b=.01)
        rows = ('00100000100', '00010001000', '00111111100', '01101110110', '11111111111', '10111111101', '10100000101', '00011011000')
        u = .17
        for j, r in enumerate(rows):
            x = 0
            while x < 11:
                if r[x] == '1':
                    x2 = x
                    while x2 < 11 and r[x2] == '1':
                        x2 += 1
                    box((x2-x)*u, .22, u, (((x+x2)/2-5.5)*u, 0, .5+(7-j)*u), 'gloss#1f8a4a', b=0)
                    for q in range(x, x2):
                        box(u*.8, .03, u*.8, ((q-5)*u, -.12, .5+(7-j)*u+u*.1), 'glow#5aff8a*1.3', b=.012)
                    x = x2
                x += 1
    for s in sides():
        with at(s*2.55, -1.9, t+.55, (0, 0, s*-14)):
            rod((0, .05, -.55), (0, .05, 0), .035, 'chrome#b4b8bc', seg=10)
            lathe(rounded([(0, -.06), (.42, -.06), (.45, -.03), (.45, .03), (.42, .06), (.36, .06), (.34, .035), (0, .035)], .01, 2), m='gold', seg=36, rot=(90, 0, 0))
            extr(star(5, .27, .115), .04, (0, -.045, 0), 'glow#ffe04a*1.2', b=.008)
    # claw machine by the door
    with at(-w/2+.75, y-.62, .15):
        box(.7, .6, .75, m='gloss#ff5aa8', b=.03)
        for s in sides():
            for q in sides():
                box(.04, .04, .95, (s*.32, q*.27, .74), 'chrome', b=.006)
        for q in sides():
            box(.62, .008, .9, (0, q*.27, .76), 'glass#c8e8f8', b=0)
            box(.008, .52, .9, (q*.32, 0, .76), 'glass#c8e8f8', b=0)
        box(.72, .62, .25, (0, 0, 1.68), 'gloss#ffe04a', b=.03)
        text('WIN', .15, (0, -.318, 1.73), 'gloss#e0304a', t=.012)
        pile(26, .56, .46, .075, (0, 0, .8), ['gloss'+c for c in N])
        rod((.05, 0, 1.4), (.05, 0, 1.68), .012, 'chrome', seg=8)
        dot(.045, (.05, 0, 1.4), 'chrome', sub=2)
        for q in range(3):
            c = q*TAU/3
            tube([(.05, 0, 1.4), (.05+.09*math.cos(c), .09*math.sin(c), 1.33), (.05+.03*math.cos(c), .03*math.sin(c), 1.24)], .009, 'chrome', 7, 3)
        box(.5, .14, .03, (0, -.34, .68), 'paint#2a2834', b=.008)
        dot(.03, (-.12, -.36, .78), 'gloss#e0304a', sub=2)
        rod((-.12, -.36, .7), (-.12, -.36, .77), .01, 'chrome#b4b8bc', seg=8)
        cyl(.03, .02, (.1, -.36, .71), 'glow#7aff5a*1.2', seg=14)


@asset('buildings', 'grocery-minimart', SH, 'shop storefront supermarket convenience store')
def _():
    w = 8
    y, a, b, dx, t = store(w=w, d=6, wall='brick#b9ab98', front='paint#3a6a44', sign='enamel#e07a24', word='GROCERY', ink='white', awn=('canvas#3f9a4a', 'canvas#f4f1e4'), room='glow#ffe4bc*.6', th=.32, lamps=3, quoins=False)
    block(w+.5, 1.7, .15, (0, y-1.2, 0), 'concrete~.4#b0aca2', cell=.6, r=.02, rough=.004, chips=2)
    # stocked shelves
    for z in (.72, 1.1, 1.48, 1.86):
        shelf(a, b, y+.78, z, 'chrome#b4b8bc', .3)
        for i in range(20):
            x = a+.12+i*(b-a-.24)/19
            q = (i//4+int(z*10)) % 4
            c = ('#d8322a', '#f0b020', '#2f7fd0', '#3fa84a', '#f4f0e4', '#8a4ac0')[(i//4*5+int(z*7)) % 6]
            if q < 2:
                box(.15, .12, .26 if q else .2, (x, y+.76, z+.035), 'paint'+c, b=0)
                box(.1, .004, .07, (x, y+.698, z+.12), 'white', b=0)
            elif q == 2:
                for kk in range(2):
                    cyl(.05, .11, (x, y+.76, z+.035+.115*kk), 'gloss'+c, seg=8, b=0)
            else:
                lathe([(0, 0), (.045, 0), (.045, .15), (.016, .2), (.016, .24), (0, .24)], (x, y+.76, z+.035), 'gloss'+c, 7, soft=60)
    # stepped fruit stand
    G = (('gloss#d8322a', 'gloss#c02a24'), ('gloss#f0942a',), ('gloss#7ab83a', 'gloss#8fc44a'), ('gloss#f0d03a',), ('gloss#7a3a7a',), ('gloss#e86a3a', 'gloss#f0a040'), ('leaf#5f9a3a',), ('gloss#b8854a',))
    for j, (yy, z, tl) in enumerate(((y-.98, .5, 14), (y-.55, .78, 14))):
        box(5.6, .05, z-.17, (-.9, yy+.2, .15), 'wood#8a6238', b=.006)
        for x in np.linspace(-3.6, 1.8, 5):
            box(.06, .36, z-.17, (x, yy, .15), 'wood#8a6238', b=.006)
        for i in range(8):
            x = -3.35+i*.7
            m = G[(i+j*3) % 8]
            with at(x, yy, z, (tl, 0, 0)):
                crate((0, 0, 0), .64, .42, .17)
                k = (i+j*3) % 8
                if k == 6:
                    for q in range(6):
                        blob(.095, (-.2+(q % 3)*.2, -.09+(q//3)*.18, .16), 'leaf', (1, 1, .85), n=.3, freq=3, sub=1, tint=('#4a7a2a', '#a8d068'))
                elif k == 3:
                    for q in range(9):
                        x_ = -.24+q*.06
                        tube([(x_, -.13, .17), (x_+.012, -.02, .24), (x_, .1, .18)], [.008, .025, .007], 'gloss#f0d03a', 7, 3)
                else:
                    pile(9, .56, .36, .078, (0, 0, .145), m, (1, 1, 1.25 if k == 4 else .94))
            with at(x, yy-.225, z-.02, (0, 0, 0)):
                box(.2, .012, .11, m='white', b=0)
                box(.14, .004, .03, (0, -.008, .06), 'paint#d8322a', b=0)
                box(.1, .004, .015, (0, -.008, .025), 'paint#1a1b1e', b=0)
    # trolley
    with at(2.95, y-1.35, .15, (0, 0, 24)):
        st = 'chrome'
        bx = lambda z, k: [(-.26*k, -.42, z), (.26*k, -.42, z), (.29*k, .38, z+.04), (-.29*k, .38, z+.04)]
        for z, k in ((.45, .86), (.62, .93), (.79, 1)):
            tube(bx(z, k)+[], .009, st, 7, 0, True)
        lo, hi = bx(.45, .86), bx(.79, 1)
        for e in range(4):
            p0, p1, q0, q1 = (np.array(v) for v in (lo[e], lo[(e+1) % 4], hi[e], hi[(e+1) % 4]))
            for f in np.linspace(0, 1, 9 if e % 2 else 6)[:-1]:
                rod(tuple(p0+(p1-p0)*f), tuple(q0+(q1-q0)*f), .004, st, seg=5)
        for f in np.linspace(.06, .94, 9):
            rod((-.23+.46*f, -.42, .45), (-.25+.5*f, .38, .49), .004, st, seg=5)
        for s in sides():
            tube([(s*.27, .38, .83), (s*.27, .46, .98)], .012, st, 8, 0)
            tube([(s*.24, .36, .49), (s*.26, .3, .12), (s*.2, -.4, .12)], .012, st, 8, 2)
            for yy in (-.38, .3):
                cyl(.05, .03, (s*.22, yy, .05), 'paint#1c1c1e', axis='x', seg=16)
                box(.045, .05, .05, (s*.22, yy, .08), 'chrome#b4b8bc', b=.004)
        rod((-.27, .46, .98), (.27, .46, .98), .018, 'gloss#e07a24', seg=12)
        box(.17, .13, .24, (-.08, -.2, .47), 'paint#c89a64', b=.01)
        tube([(-.08, -.2, .6), (-.02, -.24, .95)], [.03, .022], 'gloss#c88a42', 10, 0)
        dot(.07, (.12, -.05, .55), 'gloss#7ab83a', sub=2)
        box(.14, .1, .2, (.1, .15, .48), 'paint#2f7fd0', b=.006)
    # crates
    for i in range(2):
        crate((-3.75, y-1.55, .15+i*.24), .5, .38, .23, 'paint#c8302a', (0, 0, i*4))
    aboard(1.95, y-1.55, ('SALE', 'EGGS 2', 'MILK 1', 'BREAD 2'), -8)
    aircon(-2.2, 1.2, t, 0)
    aircon(-.8, 1.2, t, 0)
    with at(2.2, .9, t):  # skylight
        box(1.7, 1.2, .25, m='paint#d8d4ca', b=.02)
        slab([(-.6, 0), (.6, 0), (0, .4)], 1.6, .01, (0, 0, .25), 'glass#a8c8d0', 'yz', n=1)
        for x in np.linspace(-.8, .8, 5):
            for s in sides():
                beam((x, s*.6, .25), (x, 0, .66), .035, .035, 'paint#d8d4ca')
    # apple on the parapet
    with at(0, y+.1, t+.33):
        box(.9, .22, .12, m='enamel#e07a24', b=.02)
        lathe(spline([(0, .2), (.12, .12), (.3, .16), (.42, .45), (.4, .72), (.25, .86), (.08, .84), (0, .76)], 5), m='gloss#d02a24', seg=20)
        tube([(0, 0, .76), (.02, 0, .92), (.08, 0, 1.04)], [.022, .02, .028], 'wood#5a4630', 9, 4)
        leaf(.36, .18, (.04, 0, .93), 'leaf#5f9a3a', (0, -25, -14), t=.012, n=6)


# ---- birds
BD = 'open-world-adventure virtual-pet walking-sim'


def barbs(P, D, N, L, W, C, m=None, lift=.12, curl=.15, seg=3, cup_=.12, tip=.35, ends=None):
    """feathers() drawn with the shared feather picture: barbs, a shaft and soft edges."""
    k = len(np.atleast_2d(P))
    f = lambda c: np.broadcast_to(np.asarray(c, float), (k, 3))
    return shapes.plumage(P, D, N, L, np.asarray(W, float)*1.25, f(C), f(C if ends is None else ends), lift, curl, 'feather', cup_, min(seg, 3))


class Fowl:
    """A bird's body lofted along a spine in the YZ plane, then feathered from beak to rump.
    sp lists (y, z, half width, half height) from rump to face; col(V, t) gives plumage colours, t running 0..1 the same way."""

    def __init__(self, sp, col, rings=46, seg=30, skin=.62):
        from scipy.interpolate import PchipInterpolator
        from scipy.spatial import cKDTree
        sp = np.asarray(sp, float)
        s = np.r_[0, np.cumsum(np.hypot(*np.diff(sp[:, :2], axis=0).T))]
        s /= s[-1]
        P = spline(np.c_[np.zeros(len(sp)), sp[:, :2]], 12)
        q = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        self.t = np.linspace(0, 1, rings)
        k = np.interp(np.linspace(0, len(sp)-1, len(P)), np.arange(len(sp)), s)
        self.C = np.stack([np.interp(self.t, k, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.C, axis=0)
        self.T = T/np.linalg.norm(T, axis=1)[:, None]
        self.U = np.c_[np.zeros(rings), self.T[:, 2], -self.T[:, 1]]
        self.w, self.h = PchipInterpolator(s, sp[:, 2])(self.t), PchipInterpolator(s, sp[:, 3])(self.t)
        self.col = col
        a = np.arange(seg)*TAU/seg
        V = np.concatenate([self.C[i]+np.c_[self.w[i]*np.cos(a), np.zeros(seg), np.zeros(seg)]+self.h[i]*np.sin(a)[:, None]*self.U[i] for i in range(rings)])
        F = []
        for i in range(rings-1):
            for j in range(seg):
                b, c = i*seg+j, i*seg+(j+1) % seg
                F += [(b, c, c+seg), (b, c+seg, b+seg)]
        V = np.vstack([V, self.C[0], self.C[-1]])
        n = rings*seg
        for j in range(seg):
            F += [(n, (j+1) % seg, j), (n+1, n-seg+j, n-seg+(j+1) % seg)]
        F = np.array(F)
        x, y, z = V[F].transpose(1, 0, 2)
        if np.einsum('ij,ij->i', x, np.cross(y, z)).sum() < 0:
            F = F[:, ::-1]
        self.V, self.tv = V, np.r_[np.repeat(self.t, seg), 0, 1]
        self.tree = cKDTree(V)
        self.part = emit(V, F, 'leaf#ffffff', soft=80, tint=np.clip(col(V, self.tv)*skin, 0, 1))

    def pt(self, t, deg, out=0.):
        i = t*(len(self.t)-1)
        f = lambda A: np.array([np.interp(i, np.arange(len(A)), A[:, k]) for k in range(3)])
        w, h = np.interp(t, self.t, self.w)+out, np.interp(t, self.t, self.h)+out
        a = math.radians(deg)
        return f(self.C)+[w*math.cos(a), 0, 0]+f(self.U)*h*math.sin(a)

    def plumage(self, size, gap=.5, width=.62, keep=None, seg=2, lift=.1, curl=.12, sag=0., jitter=.1, seed=3, tip=.4):
        """Cover the body: size(t) is the feather length, 0 for bare skin."""
        at_t = lambda P: self.tv[self.tree.query(P)[1]]
        ok = lambda P, N: (np.array([size(q) for q in at_t(P)]) > 1e-5) & (keep(P, N) if keep else True)
        P, N = scatter(self.part, lambda P: np.maximum([size(q) for q in at_t(P)], .003)*gap*width*1.01, seed, ok)
        t = at_t(P)
        L = np.array([size(q) for q in t])*.78
        i = np.round(t*(len(self.t)-1)).astype(int)
        g = np.random.default_rng(seed)
        D = -self.T[i]+g.normal(0, .1, (len(P), 3))+np.array([0, 0, -1])*sag
        c = self.col(P, t)*(1+g.uniform(-jitter, jitter, len(P)))[:, None]
        return barbs(P+N*(L*.045+.0006)[:, None], D, N, L*g.uniform(.9, 1.12, len(P)), L*width, c*.82, 'leaf', lift+.03, curl, seg, .05, tip, ends=np.clip(c*1.12, 0, 1))


def ribbon(P, W, face, c0, c1=None, cup_=.14, sm=6, m='leaf', bars=None):
    """One long curved feather along a path, facing a direction."""
    Q = spline(P, sm)
    n = len(Q)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    N = np.tile(np.asarray(face, float), (n, 1))
    N -= T*np.einsum('ij,ij->i', N, T)[:, None]
    N /= np.linalg.norm(N, axis=1)[:, None]
    B = np.cross(N, T)
    t = np.linspace(0, 1, n)
    w = np.interp(t, np.linspace(0, 1, len(W)), W)
    V = np.stack([Q+B*(s*w/2)[:, None]-N*(abs(s)*cup_*w)[:, None] for s in (-1, 0, 1)], 1).reshape(-1, 3)
    F = [f for i in range(n-1) for j in (0, 1) for a in [i*3+j] for f in ((a, a+1, a+4), (a, a+4, a+3))]
    c = mix(c0, c1 or c0, t)
    if bars:
        c = c*(1-.5*(np.sin(t*bars*TAU) > .2))[:, None]
    C = np.repeat(c, 3, 0)*np.tile([1, .7, 1], n)[:, None]
    return emit(V, F, m+'#ffffff', soft=70, tint=np.clip(C, 0, 1))


def folded(s, sh, tip, wd, x, ranks, base, bulge=.35, seg=3, top=(0, -.35, 1)):
    """Closed wing on side s. sh and tip are (y, z) of shoulder and wing tip, x their distances from the middle.
    ranks lists (t of roots, v from, v to, count, length, width, colour, tip colour) with the longest feathers first."""
    A, E = np.array([s*x[0], *sh]), np.array([s*x[1], *tip])
    a = E-A
    La = np.linalg.norm(a)
    a /= La
    n = np.array([s, 0, 0.])-a*(a[0]*s)
    n /= np.linalg.norm(n)
    d = np.cross(a, n)
    d = d if d[2] < 0 else -d
    prof = lambda t: float(np.interp(t, [0, .08, .3, .6, 1], [.3, .75, 1, .7, .1]))
    f = lambda t, v, o=0.: A+a*La*t+d*(v-.5)*wd*prof(t)+n*(-.32*wd*max(0, 1-t/.14)**1.5+bulge*wd*(1-(2*v-1)**2)*prof(t)+o)
    g = (lambda u, v: f(u*.66, v)) if (np.cross(a, d) @ n) > 0 else (lambda u, v: f(u*.66, 1-v))
    paint(sheet(g, 12, 8, 'leaf', wd*.05), lambda V: np.tile(lin(base)*.9, (len(V), 1)))
    P, D, N, L, W, C, K = [], [], [], [], [], [], []
    for r, (t0, v0, v1, cnt, l, w, c, k) in enumerate(ranks):
        for i in range(cnt):
            q = i/max(1, cnt-1)
            v = v0+(v1-v0)*q
            tt = t0+.05*math.sin(math.pi*q)
            P.append(f(tt, v, wd*(.02+.018*r)+.0009*i*wd/.1))
            e = 1e-2
            nn = np.cross(f(tt+e, v)-f(tt-e, v), f(tt, v+e)-f(tt, v-e))
            nn /= np.linalg.norm(nn)
            N.append(nn if nn @ n > 0 else -nn)
            D.append(a+d*(.5-v)*.35*(1-t0))
            L.append(l*(1-.12*abs(2*q-1))*rand(.95, 1.05))
            W.append(w)
            j = rand(.9, 1.1)
            C.append(lin(c)*j)
            K.append(lin(k or c)*j)
    barbs(P, D, N, L, W, np.clip(C, 0, 1), 'leaf', .05, .1, seg, .14, .35, ends=np.clip(K, 0, 1))
    return f


def tailfan(base, d, up, n, L, W, spread, c, tip=None, seg=4, droop=.1, stack=.0015, cen=1.):
    """Tail feathers from one point: d is the middle direction, up the side they show."""
    d, up = np.asarray(d, float), np.asarray(up, float)
    d /= np.linalg.norm(d)
    side = np.cross(up, d)
    side /= np.linalg.norm(side)
    up = np.cross(d, side)
    q = np.linspace(-1, 1, n)
    a = np.radians(q*spread)
    P = np.asarray(base)+side*(q*W*.4)[:, None]-up*(np.abs(q)*n*stack)[:, None]+up*(np.arange(n) % 2*stack)[:, None]
    D = d*np.cos(a)[:, None]+side*np.sin(a)[:, None]
    N = up+side*(q*.25)[:, None]
    l = L*(1-(1-cen)*np.abs(q)) if cen <= 1 else L*(1+(cen-1)*(1-np.abs(q))**2)
    return barbs(P, D, N, l, W, np.tile(lin(c), (n, 1)), 'leaf', .0, droop, seg, .1, .25, ends=np.tile(lin(tip or c), (n, 1)))


def shank(hip, ankle, foot, r, c, toe, claw='#1c1a18', web=None, dirs=(-30, 0, 30, 180), yaw=0., curl=0., spur=False):
    """Scaly leg from hip to foot with jointed toes, claws and optional webbing."""
    m = 'skin~.6'+c
    H, A, B = (np.asarray(q, float) for q in (hip, ankle, foot))
    n = 13
    P = np.array([A+(B-A)*t for t in np.linspace(0, 1, n)])
    tube(np.vstack([H, H+(A-H)*.5, P]), [r*1.5, r*1.25, r*1.35]+[r*(1.02 if i % 2 else .88) for i in range(n-3)]+[r, r*1.25], m, 9, 0)
    dot(r*1.4, tuple(A), m, (1, 1.15, 1.1), 2)
    dot(r*1.45, tuple(B), m, (1, 1.1, .8), 2)
    if spur:
        tube([B+(A-B)*.35, B+(A-B)*.35+[0, r*3, r*.3], B+(A-B)*.35+[0, r*5, r*1.6]], [r*.7, r*.45, r*.05], 'bone', 7, 3)
    tips = []
    for q in dirs:
        a = math.radians(q+yaw)
        l = toe*(.5 if abs(q) > 120 else 1 if q == 0 else .86)
        e = np.array([math.sin(a), -math.cos(a), 0])
        z = np.array([0, 0, 1.])
        K = [B+z*r*.0, B+e*l*.3+z*r*.35, B+e*l*.62-z*(r*.1+curl*l*.12), B+e*l-z*(r*.3+curl*l*.45)]
        Q = spline(K, 4)
        tube(Q, [r*(.95-.4*t)*(1.08 if i % 2 else .92) for i, t in enumerate(np.linspace(0, 1, len(Q)))], m, 8, 0)
        t_ = Q[-1]
        dn = np.array([0, 0, -1.])
        tube([t_-e*r*.4, t_+e*r*1.1+z*r*.15, t_+e*r*2.1+dn*r*(.5+curl)], [r*.52, r*.36, r*.03], 'gloss'+claw, 7, 3)
        tips.append(Q)
    if web:
        for i in (0, 1):
            a, b = tips[i], tips[i+1]
            g = lambda u, v: a[int(round(v*(len(a)-1)))]*(1-u)+b[int(round(v*(len(b)-1)))]*u-np.array([0, 0, r*.25])+(B-(a[-1]+b[-1])/2)*(.16*math.sin(math.pi*u)*v)
            sheet(g, 6, 6, 'skin~.6'+web, r*.3)


def bill(at_, L, w, h, c, tip=None, hook=0., low=.86, gape=.0, down=0., nostril=.3, n=9):
    """Two-part beak pointing to -Y from at_. hook bends its tip down; w and h are half sizes at the base."""
    B = np.asarray(at_, float)
    tip = tip or c
    t = np.linspace(0, 1, n)
    y = -L*t*(1-.12*hook*t**3)
    z = -down*L*t-hook*L*.62*t**2.6+.1*h*np.sin(t*math.pi)
    a = np.linspace(0, math.pi, 9)
    R = []
    for i in range(n):
        k = (1-t[i]**(1.5+hook))*.97+.03
        R.append(np.vstack([np.c_[w*k*np.cos(a), np.full(9, y[i]), z[i]+h*k*np.sin(a)], [[-w*k*.4, y[i], z[i]-h*.12*k], [w*k*.4, y[i], z[i]-h*.12*k]]])+B)
    col = lambda V: mix(c, tip, step(B[1]-V[:, 1], L*.55, L*.95))
    paint(loft(R[::-1], 'gloss', soft=60), col)
    R = []
    for i in range(n):
        k = (1-t[i]**2)*.95+.03
        R.append(np.c_[w*.88*k*np.cos(-a), np.full(9, y[i]*low), z[min(i, n-1)]*(.35 if hook else 1)-h*.1-gape*L*t[i]-h*.55*k*np.sin(a)]+B)
    paint(loft(R, 'gloss', soft=60), lambda V: col(V)*.8)
    if nostril:
        for s in sides():
            dot(h*.16, (s*w*.86+B[0], B[1]-L*nostril, B[2]+h*.52+np.interp(nostril, t, z)), 'black', (.5, 1.6, .8))


def peepers(f, t, deg, r, iris, out=.12, ring_=None, pupil=.6, fwd=.25):
    for s in sides():
        d = deg if s > 0 else 180-deg
        p = f.pt(t, d, r*out)
        eye(p, (s, -fwd, .12), r, iris, pupil, ring_)


def perch(L, r, z, y=0., m='bark'):
    """Branch along X with knots, a broken twig and a few leaves."""
    P = [(-L/2, y+.01, z-.012), (-L*.2, y-.006, z), (L*.1, y+.004, z), (L*.32, y-.004, z+.004), (L/2, y+.012, z+.02)]
    Q = spline(P, 6)
    tube(Q, [r*(1.05-.25*t)*(1+.05*math.sin(t*31)) for t in np.linspace(0, 1, len(Q))], m, 14, 0)
    for x, a, l in ((-L*.36, 40, L*.2), (L*.38, -35, L*.24)):
        q = np.array([x, y, z+r*.4])
        e = q+[math.sin(math.radians(a))*l*.5, l*.35, l*.6]
        tube([q, (q+e)/2+[.008, .0, .0], e], [r*.42, r*.3, r*.12], m, 8, 4)
        for k in range(4):
            p = q+(e-q)*(.45+.18*k)
            leaf(l*.42, l*.2, tuple(p), 'leaf#5f8f3a' if k % 2 else 'leaf#4c7a30', (k*40, -20-k*8, k*110), t=0, n=4)
    for x in (-L*.1, L*.22):
        dot(r*.42, (x, y-r*.75, z+r*.1), m, (1, .5, 1), 2)


@asset('creatures', 'rooster-farmyard', BD+' farming-sim', 'bird chicken farm')
def _():
    def col(V, t):
        c = mix('#7a2f14', '#b4501c', .5+.5*np.sin(V[:, 1]*60+V[:, 2]*40))
        c = c+(lin('#1c2a24')-c)*np.clip(step(V[:, 2], .3, .22)+step(V[:, 1], .05, .12)*.6, 0, 1)[:, None]
        n = step(t, .5, .62)
        return c+(mix('#d9761c', '#f0b83c', step(t, .6, .85))-c)*n[:, None]
    f = Fowl([(.15, .35, .012, .02), (.125, .345, .05, .055), (.06, .315, .086, .092), (-.02, .3, .098, .108), (-.09, .33, .088, .098), (-.125, .4, .06, .066), (-.138, .47, .041, .046), (-.15, .52, .034, .037), (-.178, .537, .026, .026), (-.196, .536, .009, .01)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .5, .62, .8, .88, .92, .925], [.05, .042, .046, .062, .042, .02, .014, 0])), .52, .42, lambda P, N: ~((np.abs(P[:, 0]) > .07) & (P[:, 1] > -.04) & (P[:, 1] < .08) & (P[:, 2] > .28)), 3, .08, .06, .25)
    for s in sides():
        folded(s, (-.075, .355), (.135, .315), .105, (.074, .06), ((.36, .2, .95, 8, .115, .024, '#7a2f16', '#c8702a'), (.24, .05, .95, 8, .07, .026, '#1f4a44', '#2f7a68'), (.13, .05, .9, 7, .055, .026, '#a8401a', '#d06a24'), (.03, .1, .85, 6, .05, .026, '#c2541e', '#e08a30')), '#5a2412')
        for i in range(6):  # saddle hackles falling over the wing
            ribbon([(s*.03, .06+.012*i, .4-.005*i), (s*(.07-.004*i), .08+.012*i, .37-.006*i), (s*(.082-.005*i), .1+.012*i, .3)], [.006, .013, .012, .002], (s, .1, .3), '#d8862a', '#f2c04a', sm=4)
        shank((s*.045, -.0, .2), (s*.048, .012, .125), (s*.05, -.004, .012), .0075, '#d8a03a', .062, spur=True)
        lathe(spline([(.012, -.09), (.026, -.05), (.036, .0), (.02, .03), (0, .035)], 3), (s*.045, 0, .235), 'leaf#2a2420', 16)
        # wattles, ear lobe
        with at(s*.012, -.183, .505):
            sdf([((0, 0, .012), (s*.002, .002, -.012), .007, .0125, '#c81f1c')], .004, 16, 'skin~.5')
        dot(.0085, (s*.0335, -.158, .52), 'skin~.5#e8b8a8', (.4, .7, 1.05), 2)
    # comb: five points, thick at the root
    o = rounded([(-.205, .552), (-.196, .575), (-.188, .565), (-.18, .594), (-.171, .574), (-.158, .604), (-.15, .578), (-.134, .598), (-.13, .572), (-.114, .578), (-.118, .553), (-.135, .54), (-.18, .546)], .003, 2, True)
    slab(o, .011, .005, (0, 0, 0), 'skin~.5#c81f1c', 'yz', n=3)
    bill((0, -.19, .534), .036, .009, .0105, '#d8a040', '#8a6a3a', .35, .85)
    peepers(f, .905, 18, .0062, '#d8641c')
    # sickle tail
    for i in range(16):
        s, k = (-1 if i % 2 else 1), i//2/7
        r = 1-.45*k
        x = s*(.006+.03*k)
        c = ('#0f3a34', '#123048', '#1a2030')[i % 3]
        ribbon([(x*.4, .115, .355), (x, .19, .355+.15*r), (x*1.5, .29, .355+.2*r), (x*1.9, .29+.11*r, .355+.12*r-.02*k), (x*2.1, .29+.13*r, .33-.02*k)], [.012, .03, .03, .022, .003], (s*1., .15, .2), c, '#2f8a72', .2, 5)
    tailfan((0, .115, .345), (0, .55, .8), (0, -.9, .5), 7, .17, .036, 34, '#14181c', '#1f4a44')


@asset('creatures', 'mallard-duck', BD+' farming-sim', 'bird water farm pond')
def _():
    def col(V, t):
        c = mix('#a39a8c', '#c9c2b4', .5+.5*np.sin(V[:, 1]*160))
        c = c+(lin('#17191a')-c)*step(V[:, 1], .125, .15)[:, None]
        c = c+(lin('#5a2e1c')-c)*(step(t, .56, .62))[:, None]
        c = c+(lin('#f4f1e8')-c)*((t > .70) & (t < .735))[:, None]
        return c+(mix('#0f5a3a', '#1c8a5a', step(V[:, 2], .3, .37))-c)*(t >= .735)[:, None]
    f = Fowl([(.19, .2, .012, .012), (.15, .185, .05, .04), (.08, .165, .088, .075), (-.02, .16, .1, .088), (-.1, .185, .083, .083), (-.14, .235, .05, .056), (-.147, .285, .034, .038), (-.157, .328, .037, .038), (-.19, .338, .031, .03), (-.215, .33, .013, .014)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .2, .55, .68, .8, .93, .97, .975], [.03, .036, .036, .024, .015, .011, .009, 0])), .5, .7, lambda P, N: ~((np.abs(P[:, 0]) > .07) & (P[:, 1] > -.07) & (P[:, 1] < .1) & (P[:, 2] > .15)), 2, .05, .08)
    for s in sides():
        folded(s, (-.105, .205), (.2, .205), .115, (.068, .022), ((.5, .2, .7, 6, .13, .022, '#4a3f36', '#2a2420'), (.34, .1, .95, 7, .085, .026, '#7a6a5a', '#9a8a78'), (.29, .62, .97, 4, .06, .024, '#2348a8', '#f4f1e8'), (.16, .05, .95, 7, .07, .03, '#8a7f72', '#b0a696'), (.04, .1, .9, 6, .055, .03, '#9a8f80', '#c0b6a6')), '#6a5f52')
        shank((s*.04, .01, .1), (s*.042, .02, .062), (s*.045, .0, .009), .0072, '#e07a24', .075, web='#d8681c', dirs=(-28, 0, 28, 180), yaw=s*8)
        ribbon([(s*.008, .165, .205), (s*.01, .2, .222), (s*.012, .212, .245), (s*.012, .196, .255), (s*.012, .188, .244)], [.012, .014, .012, .003], (0, -.5, .8), '#17191a', sm=4)
    tailfan((0, .165, .195), (0, 1, .22), (0, -.2, 1), 9, .062, .026, 34, '#e8e4da', '#ffffff')
    # broad bill
    R = []
    for t, w, h, z in ((0, .017, .017, .335), (.25, .0165, .013, .331), (.55, .018, .008, .326), (.85, .0205, .0055, .324), (.97, .016, .004, .3235), (1, .008, .002, .323)):
        a = np.arange(16)*TAU/16
        R.append(np.c_[w*np.cos(a), np.full(16, -.208-.066*t), z+h*np.where(np.sin(a) > 0, 1, .35)*np.sin(a)])
    loft(R[::-1], 'gloss#dcb02c', soft=60)
    loft([r*[.9, 1, 1]-[0, -.002, .0055] for r in R][::-1], 'gloss#a87f20', soft=60)
    dot(.0062, (0, -.272, .3245), 'gloss#3a3020', (1, .6, .6))
    for s in sides():
        dot(.0022, (s*.0105, -.226, .3425), 'black', (.6, 1.8, 1))
    peepers(f, .885, 22, .0068, '#3a2416', pupil=.75)


@asset('creatures', 'emperor-penguin', BD+' endless-runner', 'bird antarctic snow ice')
def _():
    def col(V, t):
        front_ = step(-V[:, 1]-.62*np.abs(V[:, 0]), -.02, .03)
        c = mix('#2c323b', '#4a525e', .5+.5*waves(V+2, 40, 3))
        belly = mix('#f7f3e8', '#f4d98a', step(V[:, 2], .62, .78))
        c = c+(belly-c)*(front_*(V[:, 2] < .8)*(V[:, 2] > .1))[:, None]
        head_ = step(V[:, 2], .79, .82)
        c = c+(lin('#15171c')-c)*head_[:, None]
        pat = np.exp(-(((np.abs(V[:, 0])-.075)/.045)**2+((V[:, 1]+.03)/.04)**2+((V[:, 2]-.835)/.052)**2))
        return c+(lin('#f2a62c')-c)*step(pat, .3, .55)[:, None]
    f = Fowl([(.1, .035, .05, .05), (.095, .075, .125, .11), (.065, .2, .172, .165), (.03, .43, .182, .18), (.02, .58, .16, .152), (.02, .7, .118, .112), (.015, .79, .08, .078), (.0, .87, .072, .076), (-.03, .925, .06, .056), (-.075, .935, .03, .03), (-.1, .93, .012, .014)], col, 60, 36, .8)
    f.plumage(lambda t: float(np.interp(t, [0, .1, .6, .8, .94, .945], [.05, .046, .042, .026, .017, 0])), .56, .75, None, 2, .03, .06, .0, .07)
    for s in sides():  # flippers
        o = lambda u, v, s=s: (s*(.172+.075*math.sin(min(1, u*1.2)*math.pi*.5)+.02*u+.012*math.sin(v*math.pi)), -.0+.085*(v-.5)*(1-.55*u**3)*(1.15 if u > .06 else .8)-.03*u, .635-.36*u)
        p = sheet(o if s < 0 else (lambda u, v, o=o: o(u, 1-v)), 14, 6, 'leaf', .016)
        paint(p, lambda V, s=s: mix('#262b33', '#dcd8cc', (np.arange(len(V)) < len(V)/2)*.8))
        ps, ns = scatter(p, .017, 5, lambda P, N, s=s: N[:, 0]*s > .5)
        feathers(ps, np.tile([s*.15, 0, -1.], (len(ps), 1)), ns, .03, .02, np.tile(lin('#39414c'), (len(ps), 1)), 'leaf', .03, .05, 2, .08)
        # feet
        with at(s*.08, -.045, 0):
            for q in (-24, 0, 24):
                a = math.radians(q+s*10)
                e = np.array([math.sin(a), -math.cos(a), 0])
                l = .115 if q == 0 else .1
                tube([np.array([0, .06, .035]), e*.03+[0, 0, .034], e*.075+[0, 0, .026], e*l+[0, 0, .016]], [.022, .023, .019, .013], 'skin#38343a', 11, 5)
                tube([e*(l-.004)+[0, 0, .018], e*(l+.02)+[0, 0, .016], e*(l+.036)+[0, 0, .003]], [.009, .0065, .0006], 'gloss#17161a', 9, 3)
            slab(rounded([(-.05, -.075), (.0, -.09), (.05, -.075), (.03, .05), (-.03, .05)], .02, 3, True), .016, .006, (s*.006, 0, .004), 'skin#38343a', 'xy', n=2)
    tailfan((0, .17, .15), (0, .55, -.62), (0, .7, .6), 9, .15, .03, 30, '#23272e')
    bill((0, -.092, .935), .1, .0135, .013, '#1d1a20', None, .22, .93, down=.12, nostril=0)
    for s in sides():
        tube([(s*.0125, -.098, .9285), (s*.01, -.14, .9225), (s*.004, -.172, .911)], [.004, .0048, .001], 'gloss#e88a4a', 8, 4)
    peepers(f, .925, 28, .0085, '#4a2c14', pupil=.7)
    # snow underfoot and a stone it is guarding
    blob(.3, (0, -.01, -.01), 'snow', (1, 1, .055), n=.22, freq=2.2, sub=4)
    for i in range(7):
        a = i*2.1
        blob(rand(.02, .045), (.22*math.cos(a), -.02+.2*math.sin(a), .008), 'snow', (1.2, 1, .7), n=.25, sub=2)


@asset('creatures', 'flamingo-pink', BD, 'bird tropical lagoon')
def _():
    def col(V, t):
        c = mix('#f4a0a8', '#e8687c', .5+.5*waves(V*1.+3, 14, 4))
        c = c+(lin('#f8c0c0')-c)*(.6*step(t, .55, .8))[:, None]
        return c
    f = Fowl([(.24, .82, .012, .015), (.18, .835, .06, .055), (.08, .845, .1, .098), (-.03, .855, .108, .11), (-.12, .87, .078, .082), (-.19, .9, .045, .05), (-.245, .965, .031, .034), (-.255, 1.05, .026, .028), (-.205, 1.13, .024, .026), (-.15, 1.2, .023, .025), (-.145, 1.28, .0225, .025), (-.185, 1.35, .024, .026), (-.24, 1.372, .032, .033), (-.285, 1.355, .025, .026), (-.302, 1.34, .012, .014)], col, 84, 24)
    f.plumage(lambda t: float(np.interp(t, [0, .15, .32, .42, .55, .86, .95, .955], [.05, .06, .055, .035, .022, .018, .013, 0])), .52, .62, lambda P, N: ~((np.abs(P[:, 0]) > .08) & (P[:, 1] > -.06) & (P[:, 1] < .12) & (P[:, 2] > .84)), 2, .06, .1)
    for s in sides():
        folded(s, (-.115, .9), (.27, .8), .15, (.078, .03), ((.5, .25, .8, 6, .15, .03, '#2a1c20', '#17151a'), (.34, .1, .95, 8, .12, .036, '#e0506c', '#f08a9a'), (.2, .05, .95, 8, .09, .036, '#e45a70', '#f6a0aa'), (.08, .08, .9, 7, .075, .036, '#ee7a8a', '#f8b4b8')), '#d8506a')
        for i in range(5):  # loose plumes over the back
            ribbon([(s*.03, .07+.02*i, .945-.006*i), (s*(.07-.006*i), .13+.02*i, .93-.01*i), (s*(.075-.01*i), .2+.02*i, .87-.012*i)], [.012, .026, .022, .002], (s, .1, .5), '#ee7a8a', '#fcd0d0', sm=4)
    # one leg planted, the other tucked up
    c = '#e8808c'
    shank((.03, .01, .77), (.028, .035, .42), (.02, .0, .012), .0095, c, .085, web='#d86a7a', dirs=(-30, 0, 30, 180))
    tube([(-.03, .01, .77), (-.035, -.07, .66), (-.036, -.15, .585)], [.017, .012, .0115], 'skin~.6'+c, 10, 5)
    dot(.0165, (-.036, -.155, .58), 'skin~.6'+c, sub=2)
    tube([(-.036, -.155, .58), (-.036, -.03, .53), (-.036, .1, .485)], [.0115, .0092, .0105], 'skin~.6'+c, 10, 5)
    for q in (-16, 0, 16):
        a = math.radians(q)
        tube([(-.036, .1, .485), (-.036+.05*math.sin(a), .125, .45), (-.036+.085*math.sin(a), .13, .4)], [.0095, .0065, .004], 'skin~.6'+c, 8, 4)
    sheet(lambda u, v: (-.036+(u-.5)*.05*v, .1+.03*v**.6, .485-.075*v), 5, 5, 'skin~.6#d86a7a', .003)
    # bent bill: pale, then black
    P = spline([(0, -.292, 1.35), (0, -.33, 1.337), (0, -.358, 1.305), (0, -.366, 1.268), (0, -.36, 1.25)], 6)
    t = np.linspace(0, 1, len(P))
    p = tube(P, .0225*(1-t**2.6*.9), 'gloss', 16, 0, flat=.8)
    paint(p, lambda V: mix('#f6d8cc', '#17151a', step(V[:, 2], 1.303, 1.293)))
    for s in sides():
        tube([(s*.0165, -.3, 1.338), (s*.0165, -.335, 1.318), (s*.012, -.352, 1.28)], .0011, 'black', 5, 4)
        dot(.0032, (s*.0155, -.318, 1.348), 'black', (.5, 1.6, .7))
    peepers(f, .925, 14, .0085, '#e8c83a', pupil=.5)
    # a patch of lagoon with ripples
    lathe([(0, .0), (.27, .0), (.275, .003), (0, .004)], (0, 0, 0), 'liquid#6fb8c4', 40)
    for r in (.05, .085, .13):
        torus(r, .0022, (.02, 0, .0045), 'liquid#c8ecf0', seg=36, seg2=5)
    lily(-.15, -.14, .006, .055, 40, '#f08ab0')
    lily(-.2, .02, .006, .04, 160)
    lily(.17, -.13, .006, .045, 250)
    reeds(.12, .19, 0, .46, 9, .05)


@asset('creatures', 'toucan-tropical', BD, 'bird jungle rainforest')
def _():
    def col(V, t):
        c = mix('#14161b', '#2a2f3a', .5+.5*waves(V+1, 30, 2))
        bib = step(-V[:, 1]-.75*np.abs(V[:, 0]), .055, .068)*step(V[:, 2], .245, .265)*step(V[:, 2], .39, .37)
        c = c+(mix('#f6e27a', '#fbf4d8', step(V[:, 2], .27, .33))-c)*bib[:, None]
        red = step(-V[:, 1]-.75*np.abs(V[:, 0]), .045, .055)*np.exp(-((V[:, 2]-.247)/.012)**2)
        return c+(lin('#d02a20')-c)*np.clip(red*1.4, 0, 1)[:, None]
    f = Fowl([(.13, .1, .012, .014), (.105, .13, .046, .04), (.06, .18, .073, .066), (.0, .24, .083, .08), (-.04, .3, .068, .068), (-.055, .345, .05, .052), (-.068, .385, .047, .048), (-.1, .402, .036, .036), (-.12, .4, .02, .024)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .6, .8, .95, .955], [.03, .036, .032, .02, .013, 0])), .52, .7, lambda P, N: ~((np.abs(P[:, 0]) > .055) & (P[:, 1] > -.03) & (P[:, 2] > .13) & (P[:, 2] < .27)), 2, .06, .08)
    for s in sides():
        folded(s, (-.035, .315), (.15, .1), .1, (.062, .03), ((.42, .2, .85, 7, .12, .022, '#121318', '#23262e'), (.26, .05, .95, 7, .085, .028, '#16181f', '#2f3542'), (.12, .05, .95, 7, .06, .03, '#1a1d25', '#363d4c'), (.02, .1, .9, 6, .045, .028, '#1a1d25', '#3a4252')), '#121318')
        # legs grip the branch, two toes forward and two back
        shank((s*.032, .01, .15), (s*.034, .03, .1), (s*.036, -.002, .052), .0062, '#5f8fb8', .05, dirs=(-14, 14, 166, 194), curl=.9)
        with at(*f.pt(.865, 14 if s > 0 else 166, -.004), rot=(0, 0, 0)):  # bare blue skin round the eye
            dot(.0185, (0, 0, 0), 'skin~.5#4aa0e0', (.42, 1, 1), 3)
            dot(.0135, (s*.0035, 0, 0), 'skin~.5#8fd06a', (.42, 1, 1), 3)
            eye((s*.0055, -.001, 0), (s, -.12, .1), .0068, '#2a1a10', .72)
    tailfan((0, .11, .12), (0, .5, -.75), (0, .8, .5), 8, .15, .026, 12, '#121318', '#2a2f3a')
    # great bill: orange ridge, yellow side, black tip, serrated edge
    def B(sg):
        R, n = [], 16
        for i in range(n):
            t = i/(n-1)
            k = (1-t**2.6)*.96+.04
            zc = .398+.012*math.sin(t*math.pi*.8)-.055*t**2.3
            hh = (.031+.006*math.sin(t*math.pi))*k
            a = np.linspace(0, math.pi, 12)
            w = .0205*k
            if sg > 0:
                R.append(np.c_[w*np.cos(a), np.full(12, -.108-.185*t), zc+hh*np.sin(a)])
            else:
                R.append(np.c_[w*.94*np.cos(-a), np.full(12, -.108-.172*t), zc-.0015-hh*.62*np.sin(a)])
        def cc(V):
            t = (-.108-V[:, 1])/.185
            r = (V[:, 2]-(.398+.012*np.sin(t*math.pi*.8)-.055*np.clip(t, 0, 1)**2.3))/.034
            c = mix('#f2b02a', '#f27a1c', step(r, .35, .8)) if sg > 0 else mix('#f0a028', '#d8481c', step(t, .1, .7))
            c = c+(lin('#141216')-c)*np.maximum(step(t, .8, .83), step(t, .05, .025))[:, None]
            return c
        paint(loft(R, 'gloss', soft=60), cc)
    B(1)
    B(-1)
    for s in sides():
        for i in range(9):
            y = -.128-.0145*i
            t = (-.108-y)/.185
            box(.0012, .006, .0022, (s*.0202*(1-t**2.6), y, .3975+.012*math.sin(t*math.pi*.8)-.055*t**2.3), 'black', c=True, b=0)
    perch(.5, .021, .03, 0)


@asset('creatures', 'bald-eagle-perched', BD+' flight', 'bird raptor mountain')
def _():
    def col(V, t):
        c = mix('#3a2617', '#6a4a30', .5+.5*waves(V+4, 16, 3))
        return c+(mix('#ece6d8', '#ffffff', step(t, .75, .9))-c)*(t > .69+.02*np.sin(V[:, 0]*160))[:, None]
    f = Fowl([(.2, .2, .02, .02), (.16, .26, .075, .06), (.09, .36, .122, .11), (.01, .47, .138, .128), (-.045, .56, .115, .11), (-.07, .63, .076, .078), (-.083, .69, .06, .064), (-.105, .735, .058, .056), (-.15, .742, .042, .042), (-.178, .735, .018, .022)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .6, .72, .85, .95, .985, .99], [.07, .075, .068, .055, .034, .02, .013, 0])), .5, .55, lambda P, N: ~((np.abs(P[:, 0]) > .09) & (P[:, 1] > -.03) & (P[:, 2] > .25) & (P[:, 2] < .52)), 3, .08, .06)
    for s in sides():
        folded(s, (-.06, .615), (.25, .13), .185, (.105, .05), ((.42, .15, .85, 9, .3, .042, '#2a1b10', '#1a110a'), (.3, .05, .95, 9, .2, .048, '#33210f', '#54381f'), (.18, .05, .95, 8, .13, .052, '#3d2917', '#6a4a2c'), (.09, .05, .92, 8, .095, .05, '#46301c', '#7a5836'), (.01, .1, .85, 7, .075, .046, '#50371f', '#86633e')), '#2a1b10', .3)
        lathe(spline([(.02, -.13), (.036, -.09), (.062, -.02), (.05, .06), (0, .09)], 3), (s*.066, -.03, .25), 'leaf#4a3220', 18)
        t_ = S.parts[-1]
        p, n = scatter(t_, .021, 6, lambda P, N: P[:, 2] < .06)
        barbs(p+[s*.066, -.03, .25]+n*.002, np.tile([0, 0, -1.], (len(p), 1)), n, .05, .03, mix('#3a2617', '#5f4128', np.linspace(0, 1, len(p)) % .13/.13), 'leaf', .1, .05, 3, .1)
        shank((s*.066, -.03, .2), (s*.066, -.03, .115), (s*.066, -.035, .062), .0165, '#e0a82a', .098, dirs=(-26, 0, 26, 180), curl=.95, claw='#141214')
    tailfan((0, .175, .22), (0, .42, -.85), (0, .85, .42), 11, .27, .05, 17, '#efe9dc', '#ffffff')
    bill((0, -.166, .737), .068, .0195, .024, '#efb428', '#e8a420', 1., .72, nostril=.2)
    dot(.021, (0, -.163, .738), 'gloss#f2c23c', (.98, .5, 1.12), 3)
    peepers(f, .885, 24, .0125, '#f0cf50', pupil=.45)
    for s in sides():  # stern brow
        q = [f.pt(t, 42 if s > 0 else 138, .001) for t in (.83, .875, .92, .95)]
        tube(q, [.003, .0075, .0065, .002], 'leaf#e8e0d0', 9, 4, flat=.6)
    perch(.8, .042, .02, -.02)


@asset('creatures', 'raven-black', BD+' survival-horror', 'bird crow gothic horror')
def _():
    def col(V, t):
        return mix(mix('#101119', '#222a48', .5+.5*waves(V+3, 24, 4)), '#2e2650', .45*(np.sin(V[:, 2]*90+V[:, 1]*40) > .3))
    f = Fowl([(.17, .19, .012, .014), (.14, .2, .045, .042), (.07, .225, .08, .076), (-.01, .245, .09, .09), (-.075, .285, .075, .08), (-.11, .335, .054, .058), (-.13, .378, .046, .05), (-.165, .398, .041, .041), (-.197, .392, .025, .026), (-.21, .388, .014, .016)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .55, .72, .82, .95, .96], [.035, .042, .042, .036, .022, .013, 0])), .5, .55, lambda P, N: ~((np.abs(P[:, 0]) > .06) & (P[:, 1] > -.05) & (P[:, 1] < .11) & (P[:, 2] > .22)), 3, .1, .05)
    for i in range(16):  # shaggy throat
        a = -90+(i-7.5)*11
        p = f.pt(.68+.05*(i % 3), a, -.002)
        ribbon([p, p+[0, -.012, -.022], p+[0, -.014, -.05]], [.007, .012, .009, .001], (0, -1, .2), '#14151e', '#2c3148', sm=3)
    for s in sides():
        folded(s, (-.085, .31), (.24, .175), .115, (.07, .022), ((.46, .2, .8, 7, .17, .024, '#0c0d13', '#20274a'), (.32, .05, .95, 8, .11, .028, '#101219', '#292a50'), (.19, .05, .95, 7, .075, .03, '#12141d', '#2c3c60'), (.09, .08, .92, 7, .055, .03, '#14161f', '#33345e'), (.0, .1, .85, 6, .045, .028, '#14161f', '#333a58')), '#0c0d13')
        lathe(spline([(.009, -.06), (.018, -.03), (.03, .01), (.022, .035), (0, .04)], 3), (s*.036, -.005, .165), 'leaf#14151c', 14)
        shank((s*.036, -.005, .13), (s*.038, .012, .092), (s*.042, -.01, .011), .0068, '#24242a', .062, claw='#0c0c0e')
    tailfan((0, .15, .195), (0, .95, -.22), (0, .2, 1), 9, .19, .032, 13, '#0e0f15', '#262c42', cen=1.1)
    bill((0, -.2, .389), .078, .0135, .0175, '#1a1a1f', '#0e0e12', .42, .88, gape=.12, nostril=.0)
    for s in sides():
        for q in (-.3, 0, .3):
            tube([(s*.009, -.2, .401), (s*.0125, -.215, .4+q*.012), (s*.0105, -.232, .394+q*.016)], [.0012, .001, .0002], 'gloss#0c0c10', 5, 3)
    peepers(f, .875, 20, .0088, '#6a4a22', ring_='gloss#4a4c5a', pupil=.62)


@asset('creatures', 'parrot-scarlet-macaw', BD, 'bird jungle pirate tropical')
def _():
    def col(V, t):
        return mix('#b81a14', '#e23a22', .5+.5*waves(V+5, 26, 3))
    f = Fowl([(.13, .21, .014, .016), (.11, .24, .05, .044), (.065, .31, .076, .07), (.015, .385, .086, .083), (-.02, .45, .073, .073), (-.038, .5, .055, .057), (-.05, .54, .05, .052), (-.078, .562, .045, .044), (-.1, .558, .026, .028)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .6, .8, .93, .935], [.035, .04, .036, .022, .013, 0])), .52, .7, lambda P, N: ~((np.abs(P[:, 0]) > .055) & (P[:, 1] > -.03) & (P[:, 2] > .23) & (P[:, 2] < .42)), 2, .07, .08)
    for s in sides():
        folded(s, (-.035, .465), (.17, .12), .115, (.066, .028), ((.4, .15, .85, 8, .215, .026, '#173a9a', '#2f6fd8'), (.29, .05, .95, 8, .13, .03, '#1c48b0', '#3a86e0'), (.18, .05, .95, 8, .085, .032, '#d8981c', '#f8d83a'), (.09, .05, .95, 7, .06, .032, '#e8a820', '#4a9a4a'), (.0, .08, .9, 7, .05, .03, '#c01c14', '#ea4a28')), '#173a9a')
        shank((s*.034, .0, .27), (s*.035, .015, .215), (s*.036, -.004, .152), .0078, '#6a645c', .055, dirs=(-15, 15, 165, 195), curl=.9)
        q = f.pt(.875, 8 if s > 0 else 172, -.006)  # bare cheek with rows of tiny feathers
        dot(.029, tuple(q+[0, -.006, -.004]), 'skin~.5#f4ece0', (.45, .95, 1.05), 3)
        for i in range(4):
            tube([q+np.array([s*.0135, -.02+.004*i, -.013-.0045*i]), q+np.array([s*.014, .0, -.01-.005*i]), q+np.array([s*.0105, .014, -.006-.005*i])], .0009, 'leaf#c8281c', 5, 3)
        eye(q+[s*.009, -.004, .006], (s, -.15, .1), .0098, '#f0d85a', .5, 'skin~.5#d8ccb8')
    # long graduated tail hanging behind the perch
    for i in range(9):
        k = (i-4)/4
        l = .42*(1-.55*abs(k))
        b = np.array([k*.026, .118, .225])
        ribbon([b, b+[k*.012, .07*l/.42, -l*.35], b+[k*.018, .1, -l*.7], b+[k*.012, .115, -l]], [.018, .028, .026, .02, .003], (0, .9, .3), '#c01c14' if abs(k) < .6 else '#1c48b0', '#e8582c' if abs(k) < .6 else '#3f8ae0', sm=5)
    # big hooked bill, pale above and black below
    P = spline([(0, -.092, .566), (0, -.125, .566), (0, -.15, .545), (0, -.154, .512), (0, -.147, .492)], 5)
    t = np.linspace(0, 1, len(P))
    p = tube(P, .0195*(1-t**2.2*.95), 'gloss', 18, 0, flat=.8)
    paint(p, lambda V: mix('#f2ead8', '#1d1a1a', step(V[:, 2], .515, .498)))
    tube([(0, -.095, .543), (0, -.118, .53), (0, -.132, .522)], [.0145, .012, .004], 'gloss#1c1a1c', 14, 5, flat=.9)
    for s in sides():
        dot(.0026, (s*.012, -.1, .584), 'black')
    # turned perch on a stand
    turn([(0, 0), (.12, 0), (.122, .01), (.105, .022), (.03, .032), (.018, .05), (.013, .07), (.02, .085), (.013, .1), (.013, .115), (0, .115)], .004, m='walnut', seg=26)
    tube([(-.2, 0, .13), (0, 0, .13), (.2, 0, .13)], [.0165, .0175, .0165], 'walnut', 14, 0)
    for s in sides():
        turn([(0, -.012), (.021, -.01), (.024, 0), (.021, .01), (.01, .016), (0, .017)], .003, (s*.2, 0, .13), 'walnut', 20, rot=(0, 90*s, 0))
        lathe(rounded([(0, 0), (.022, .002), (.026, .02), (.024, .02), (.02, .006), (0, .005)], .002, 2), (s*.15, 0, .146), 'steel', 22)
        for i in range(6):
            dot(.006, (s*.15+rand(-.014, .014), rand(-.014, .014), .163), 'food'+pick('#d8a85a', '#8a5a30', '#c8482a'), (1, .8, .7))


@asset('creatures', 'swan-white', BD, 'bird lake water')
def _():
    def col(V, t):
        return mix('#e4e4de', '#ffffff', .5+.5*waves(V+2, 10, 3)+.3*step(V[:, 2], .1, .3))
    f = Fowl([(.42, .3, .012, .014), (.34, .26, .08, .06), (.2, .2, .155, .13), (.02, .17, .19, .165), (-.16, .19, .165, .16), (-.27, .24, .1, .11), (-.335, .32, .062, .068), (-.35, .42, .048, .052), (-.32, .53, .041, .044), (-.28, .63, .037, .04), (-.275, .73, .036, .039), (-.315, .8, .038, .04), (-.375, .815, .044, .044), (-.43, .795, .032, .033), (-.455, .782, .016, .018)], col, 84, 28)
    f.plumage(lambda t: float(np.interp(t, [0, .2, .4, .5, .62, .9, .955, .957], [.08, .09, .085, .05, .03, .025, .018, 0])), .52, .62, lambda P, N: (P[:, 2] > .03) & ~((np.abs(P[:, 0]) > .13) & (P[:, 1] > -.12) & (P[:, 1] < .22) & (P[:, 2] > .16)), 2, .07, .09)
    for s in sides():  # wings half lifted like sails
        folded(s, (-.2, .27), (.4, .37), .27, (.13, .07), ((.46, .1, .8, 8, .3, .055, '#eeeeea', '#ffffff'), (.32, .03, .95, 9, .22, .06, '#ecece6', '#ffffff'), (.2, .03, .95, 9, .15, .06, '#eaeae4', '#ffffff'), (.1, .05, .95, 8, .11, .06, '#e8e8e2', '#ffffff'), (.01, .1, .9, 7, .09, .055, '#e8e8e2', '#ffffff')), '#c8c8c2', .28, 4)
        for i in range(7):  # curled scapulars over the back
            y = .02+.045*i
            ribbon([(s*.05, y-.04, .33), (s*(.1-.006*i), y+.03, .39), (s*(.085-.006*i), y+.13, .4), (s*(.05-.004*i), y+.17, .36)], [.02, .05, .045, .003], (s*.6, 0, 1), '#e8e8e2', '#ffffff', .2, 4)
    tailfan((0, .37, .28), (0, .9, .3), (0, -.3, 1), 9, .15, .055, 24, '#ecece6', '#ffffff')
    # bill: orange with a black base, knob and nail
    bill((0, -.443, .787), .105, .0165, .0185, '#ee8424', '#2a1c14', .12, .95, down=.22, nostril=.45)
    dot(.0155, (0, -.455, .806), 'gloss#141214', (.85, 1, .9), 3)
    for s in sides():
        q = f.pt(.93, 6 if s > 0 else 174, .0005)
        tube([(s*.0155, -.462, .788), (s*.023, -.44, .796), tuple(q)], [.0075, .0065, .002], 'gloss#141214', 9, 4, flat=.5)
    peepers(f, .915, 16, .0085, '#2a1a10', pupil=.8)
    # still water round it
    def water(u, v):
        r, a = .02+.62*v, u*TAU
        return r*.72*math.cos(a), .02+r*math.sin(a), .012+.0045*math.sin(r*70)*math.exp(-((r-.38)/.12)**2)
    sheet(water, 72, 22, 'liquid#4f93a4', .006)
    lily(-.3, -.2, .021, .085, 40, '#f4a0c0')
    lily(-.38, .0, .021, .06, 160)
    lily(.33, -.16, .021, .075, 250)
    reeds(-.3, .3, .01, .62, 13, .05)


@asset('creatures', 'peacock-displaying', BD, 'bird garden royal')
def _():
    def col(V, t):
        c = mix('#1c3f8c', '#1f78c8', .5+.5*waves(V+2, 22, 4))
        c = c+(mix('#1a6a5a', '#3fa878', .5+.5*np.sin(V[:, 1]*120))-c)*(step(t, .4, .25))[:, None]
        return c+(lin('#16285a')-c)*(step(V[:, 2], .34, .27)*.7)[:, None]
    f = Fowl([(.15, .38, .012, .014), (.12, .385, .05, .05), (.05, .375, .092, .092), (-.03, .375, .104, .11), (-.105, .41, .082, .092), (-.145, .48, .049, .055), (-.155, .56, .034, .038), (-.155, .64, .029, .032), (-.168, .695, .031, .032), (-.2, .708, .024, .024), (-.217, .702, .01, .011)], col)
    f.plumage(lambda t: float(np.interp(t, [0, .3, .45, .6, .85, .94, .945], [.04, .045, .042, .026, .019, .012, 0])), .52, .62, lambda P, N: ~((np.abs(P[:, 0]) > .07) & (P[:, 1] > -.05) & (P[:, 1] < .1) & (P[:, 2] > .35)), 2, .06, .08)
    for s in sides():
        folded(s, (-.09, .43), (.16, .345), .12, (.08, .05), ((.36, .15, .9, 7, .14, .028, '#8a5a30', '#5a3a20'), (.22, .05, .95, 7, .085, .03, '#b8a888', '#3a3228'), (.1, .05, .95, 7, .06, .03, '#c0b090', '#443a2e'), (.0, .1, .9, 6, .05, .03, '#1c5a8a', '#2f8ac0')), '#6a5a44')
        lathe(spline([(.012, -.08), (.024, -.04), (.036, .0), (.024, .035), (0, .04)], 3), (s*.045, .0, .285), 'leaf#4a4034', 14)
        shank((s*.045, 0, .23), (s*.047, .018, .16), (s*.05, -.005, .013), .0082, '#8a8078', .075, spur=True)
        # white face bars
        for d0, d1, h in ((26, 34, .0035), (-14, -22, .004)):
            tube([f.pt(t, (d if s > 0 else 180-d), .0005) for t, d in ((.88, d0), (.915, (d0+d1)/2), (.95, d1))], [.0015, h, .0015], 'skin~.5#f4f0e6', 8, 4, flat=.5)
    bill((0, -.212, .702), .038, .0078, .0085, '#8a8478', '#5a544c', .3, .88)
    peepers(f, .905, 8, .0066, '#4a2c18')
    for i in range(9):  # crest
        a = math.radians((i-4)*8)
        b = np.array([0, -.165, .722])
        e = b+np.array([math.sin(a)*.03, .03+.012*math.cos(i), .068+.01*math.cos(a*3)])
        tube([b, (b+e)/2+[0, -.004, 0], e], .0009, 'leaf#2f5a7a', 5, 3)
        ribbon([e, e+(e-b)*.14, e+(e-b)*.3], [.003, .012, .002], (0, -1, .2), '#1f6a9a', '#2f9ad0', sm=3)
    # train: rows of eyed feathers, each with loose barbs
    base = np.array([0, .12, .4])
    for row, (r, k, sp) in enumerate(((1.02, 23, 93), (.86, 20, 90), (.7, 17, 87), (.54, 13, 82), (.38, 9, 74))):
        P, D, N, L, W, C, K = [], [], [], [], [], [], []
        for i in range(k):
            a = math.radians(-sp+2*sp*i/(k-1))
            d = np.array([math.sin(a), 0, math.cos(a)])
            lean = np.array([0, .12+.05*(1-r)-.022*row+.004*(i % 2), 0])
            f_ = lambda t: base+d*r*t+lean*(1-(1-t)**2)+np.array([0, -.06*t**3, 0])
            tip = f_(1)
            face = np.array([0, -1., 0])
            side = np.cross(face, d)
            if row in (0, 1) or i % 2 == 0:
                tube([f_(.12), f_(.4), f_(.7), f_(1)], [.0032, .0026, .002, .0012], 'leaf#a8a86a', 5, 2)
            P.append(f_(.42))  # vane under the eye
            D.append(tip-f_(.42))
            N.append(face)
            L.append(np.linalg.norm(tip-f_(.42))+.012)
            W.append(.062)
            C.append(lin('#34501c'))
            K.append(lin('#7f9a34'))
            for t in np.linspace(.34, .9, 7 if row < 2 else 5):  # loose barbs
                for s in (-1, 1):
                    P.append(f_(t)+face*.002)
                    D.append(d+side*s*.62)
                    N.append(face)
                    L.append(.085)
                    W.append(.011)
                    C.append(lin('#4a6a24'))
                    K.append(lin('#8fa83a'))
            # eye: nested ovals
            wd = .036
            for q, (rad, c, dz) in enumerate(((1.55, '#6f8f2e', 0), (1.22, '#2f7a3f', .0), (.98, '#c08a30', .002), (.74, '#1fa0b0', .004), (.46, '#1c2a7a', .005))):
                n_ = 14 if q else 16
                b_ = np.arange(n_)*TAU/n_
                xx = np.cos(b_)*rad*wd*.82*(1-.12*np.sin(b_))
                zz = np.sin(b_)*rad*wd+dz
                if q == 4:
                    zz = zz-.012*np.exp(-(np.cos(b_)/.35)**2)*(np.sin(b_) > 0)
                V = tip-d*.03+face*(.0035+.0022*q)+side*xx[:, None]+d*zz[:, None]
                V = np.vstack([V, V.mean(0)+face*.0015])
                F = [(j, (j+1) % n_, n_) for j in range(n_)]
                nn = np.cross(V[1]-V[0], V[n_]-V[0])
                F = F if nn @ face > 0 else [t_[::-1] for t_ in F]
                emit(V, F, ('leaf#ffffff'), soft=70, tint=np.vstack([np.tile(lin(c)*.75, (n_, 1)), lin(c)]))
        feathers(P, D, N, L, W, C, 'leaf', .02, .1, 2, .1, .45, ends=K)
    tailfan((0, .13, .39), (0, .5, .86), (0, .86, -.5), 11, .34, .06, 62, '#6a4a30', '#8a6a48', seg=3)
    for i in range(26):  # small scale feathers where the train starts
        a = math.radians(-80+160*(i % 13)/12)
        r = .1+.06*(i//13)
        d = np.array([math.sin(a), 0, math.cos(a)])
        feathers([base+d*r+[0, .0, 0]], [d], [(0, -1, 0)], [.085], [.04], [lin('#2f7a4a')], 'leaf', .05, .1, 3, .12, ends=[lin('#b8a03a')])
