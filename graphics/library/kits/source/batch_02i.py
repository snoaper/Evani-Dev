"""Batch 2: houses with real wall openings, laid roof courses, joinery, gutters and planting. Fronts face -Y."""
import detail
from batch_02_kit import *  # noqa: F401,F403

HS = 'life-sim city-builder open-world-crime-sandbox tycoon'
ROOM = 'paint#15181c'


def thrifty():
    S.budget = 16000


def quads(Q, m, tint=None, soft=20, grain=None):
    """Merge loose quads (a, b, c, d, counter-clockwise from outside) into one mesh; tint is one linear colour per quad."""
    Q = np.asarray(Q, float).reshape(-1, 4, 3)
    n = len(Q)
    F = (np.arange(n)[:, None, None]*4+np.array([(0, 1, 2), (0, 2, 3)])).reshape(-1, 3)
    return emit(Q.reshape(-1, 3), F, m, grain=grain, soft=soft, tint=None if tint is None else np.repeat(np.clip(tint, 0, 1), 4, 0))


def tones(n, *cols, v=.12):
    """n linear colours picked from cols with uneven brightness."""
    c = np.array([lin(x) for x in cols])
    return c[S.rng.integers(0, len(c), n)]*S.rng.uniform(1-v, 1+v, (n, 1))


# ---- roofs
def slope(P, m, cols, cw=.36, ch=.27, lift=.035, deck='paint#5a4634', t=.1, wild=.0, barrel=False, v=.16):
    """Lay shingles or tiles on a roof plane. P is eave-left, eave-right, ridge-right, ridge-left seen from outside."""
    if S.lean > 1.01:
        cw, ch = cw*1.22, ch*(1.12 if barrel else 1.2)
    P = np.asarray(P, float)
    e = P[1]-P[0]
    W = np.linalg.norm(e)
    u = e/W
    n = np.cross(P[1]-P[0], P[3]-P[0]) if np.linalg.norm(P[3]-P[0]) > 1e-6 else np.cross(P[1]-P[0], P[2]-P[0])
    n /= np.linalg.norm(n)
    w = np.cross(n, u)
    H = (P[3]-P[0]) @ w
    a3, a2 = (P[3]-P[0]) @ u, (P[2]-P[0]) @ u
    if deck:
        top, bot = P-n*.012, P-n*t
        V = np.vstack([bot, top])
        k = 4
        F = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7)]+[f for i in range(k) for f in ((i, (i+1) % k, k+(i+1) % k), (i, k+(i+1) % k, k+i))]
        emit(V, F, deck, soft=20)
    rows = max(2, round(H/ch))
    Q, lips = [], []
    R = []
    for r in range(rows):
        v0, v1 = r/rows, min(1, (r+1.12)/rows)
        l0, l1 = a3*v0, a3*v1
        r0, r1 = W+(a2-W)*v0, W+(a2-W)*v1
        if r0-l0 < .02:
            break
        off = (r % 2)*cw/2
        xs = np.arange(math.floor(min(l0, l1)/cw)*cw-off, max(r0, r1)+cw, cw)
        for x in xs:
            a, b = x+.006, x+cw-.006
            a0, b0, a1, b1 = np.clip([a, b], l0, r0).tolist()+np.clip([a, b], l1, r1).tolist()
            if b0-a0 < .015:
                continue
            j = S.rng.uniform(-wild, wild, 2) if wild else (0, 0)
            h = lift*(1+S.rng.uniform(-.25, .25))
            pt = lambda s, v_, z: P[0]+u*s+w*(H*v_)+n*z
            if barrel:
                R.append((a0, b0, a1, b1, v0, v1))
                continue
            A, B, D, E = pt(a0, v0+j[0]/H, h), pt(b0, v0+j[1]/H, h), pt(b1, v1, .003), pt(a1, v1, .003)
            Q.append((A, B, D, E))
        if not barrel:
            pt = lambda s, z: P[0]+u*s+w*(H*v0)+n*z
            lips.append((pt(l0, -.012), pt(r0, -.012), pt(r0, lift*.8), pt(l0, lift*.8)))
    if barrel:
        V, F, K = [], [], []
        T = tones(len(R), *cols, v=v)
        for (a0, b0, a1, b1, v0, v1), c in zip(R, T):
            o = len(V)
            q = np.linspace(0, math.pi, 5)
            for l, r, vv, z in ((a0, b0, v0, lift*1.0), (a1, b1, v1, lift*.35)):
                for x in q:
                    V.append(P[0]+u*((l+r)/2-(r-l)/2*math.cos(x)*.98)+w*(H*vv)+n*(z+math.sin(x)*min(cw*.36, (r-l)*.45)))
                    K.append(c*(.72+.28*math.sin(x)))
            F += [f for i in range(4) for f in ((o+i, o+i+1, o+6+i), (o+i, o+6+i, o+5+i))]
            o = len(V)
            V += V[o-10:o-5]
            K += [c*.45]*5
            F += [(o, o+2, o+1), (o, o+3, o+2), (o, o+4, o+3)]
        return emit(V, F, m, soft=45, tint=np.clip(K, 0, 1), grain='z')
    T = np.vstack([tones(len(Q), *cols, v=v), np.repeat(lin(cols[0])[None]*.5, len(lips), 0)])
    return quads(Q+lips, m, T, 15)


def caps(a, b, r, m, col, step_=.34, up=.02, lap=1.12):
    """Row of ridge tiles from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b-a)
    d = (b-a)/L
    s = np.cross(d, [0, 0, 1.])
    s /= np.linalg.norm(s)
    n = np.cross(s, d)
    k = max(1, round(L/step_))
    V, F, C = [], [], []
    q = np.linspace(-.12*math.pi, 1.12*math.pi, 7)
    T = tones(k, *col)
    for i in range(k):
        o = len(V)
        for t, g in ((i/k, 1.0), (min(1, (i+lap)/k), .84)):
            V += [a+d*L*t+s*(r*g*math.cos(x))+n*(r*g*math.sin(x)*.75+up-r*.3) for x in q]
        V += V[o:o+7]
        F += [f for j in range(6) for f in ((o+j, o+j+1, o+8+j), (o+j, o+8+j, o+7+j))]+[(o+14, o+14+j+1, o+14+j) for j in range(1, 6)]
        C += [T[i]]*14+[T[i]*.5]*7
    p = emit(V, F, m, soft=50, tint=np.clip(C, 0, 1))
    if np.cross(p.V[p.F[0, 1]]-p.V[p.F[0, 0]], p.V[p.F[0, 2]]-p.V[p.F[0, 0]]) @ (p.V[p.F[0]].mean(0)-(S.stack[-1][:3, :3] @ ((a+b)/2)+S.stack[-1][:3, 3])) < 0:
        p.F = p.F[:, ::-1]
    return p


def gutter(a, b, r=.06, m='paint#e4e2da', down=()):
    """Half-round gutter along X at (y, z) of a, with downpipes at the listed x going to the ground."""
    x0, y, z = a
    x1 = b
    q = np.linspace(math.pi, TAU, 8)
    o = [(y+r*math.cos(t), z+r*math.sin(t)) for t in q]+[(y+(r-.012)*math.cos(t), z+(r-.012)*math.sin(t)) for t in q[::-1]]
    extr(o, x1-x0, ((x0+x1)/2, 0, 0), m, 'yz', b=0, soft=40)
    for x, dy in down:
        tube([(x, y, z-r), (x, y, z-r-.1), (x, y+dy, z-r-.1-abs(dy)*.7), (x, y+dy, .25), (x, y+dy-math.copysign(.09, dy), .12)], .035, m, 10, 3)
        for k in (.3, .75):
            pipe(.045, .034, .05, (x, y+dy, .3+(z-.5)*k), m, 14)


def pitched(w, d, rh, z, over, m, cols, t=.12, trim='white', gut='paint#e4e2da', down=True, ends=True, ridge=None, wall_z=0, **kw):
    """Gabled roof, ridge along X, with bargeboards, fascia, ridge tiles and gutters."""
    D, W = d/2+over, w/2+over*.8
    dz = rh*over/(d/2)
    for s in sides():
        slope([(-W*-s*-1 if s > 0 else W*-1, 0, 0)]*4 if False else [(s*W, s*D, z-dz), (-s*W, s*D, z-dz), (-s*W, 0, z+rh), (s*W, 0, z+rh)], m, cols, t=t, **kw)
        a = math.degrees(math.atan2(rh, d/2))
        box(2*W-.02, .03, .2, (0, s*(D-.02), z-dz-.17), trim, b=.004)
        box(2*W-.1, over-.02, .02, (0, s*(D-over/2-.01), z-dz-.13), trim, b=0)
        if gut:
            gutter((-W, s*(D+.05), z-dz-.02), W, m=gut, down=[(x*(w/2-.12), -s*(over+.02)) for x in ((-1, 1) if s < 0 else (1,))] if down else ())
    for s in sides() if ends else ():
        for q in sides():
            beam((s*(W+.018), q*(D+.02), z-dz-.09), (s*(W+.018), 0, z+rh-.075), .2, .035, trim, (s, 0, 0))
    caps((-W-.02, 0, z+rh), (W+.02, 0, z+rh), .12, m, ridge or cols, up=.05)


def hipped(w, d, rh, z, over, m, cols, trim='white', gut='paint#e4e2da', x=0, y=0, ridge=None, down=True, capr=.11, **kw):
    """Hipped roof over a w by d plan."""
    W, D = w/2+over, d/2+over
    r = max(W-D, 0)
    with at(x, y, 0):
        slope([(-W, -D, z), (W, -D, z), (r, 0, z+rh), (-r, 0, z+rh)], m, cols, **kw)
        slope([(W, D, z), (-W, D, z), (-r, 0, z+rh), (r, 0, z+rh)], m, cols, **kw)
        slope([(W, -D, z), (W, D, z), (r, 0, z+rh), (r, 0, z+rh)], m, cols, **kw)
        slope([(-W, D, z), (-W, -D, z), (-r, 0, z+rh), (-r, 0, z+rh)], m, cols, **kw)
        for s in sides():
            for q in sides():
                caps((s*W, q*D, z+.01), (s*r, 0, z+rh), capr, m, ridge or cols)
        if r > .05:
            caps((-r, 0, z+rh), (r, 0, z+rh), capr*1.1, m, ridge or cols, up=.05)
        box(2*W-.06, 2*D-.06, .16, (0, 0, z-.2), trim, b=.01)
        if gut:
            for s in sides():
                gutter((-W, s*(D+.05), z-.03), W, m=gut, down=[(k*(w/2-.58), -s*(over+.03)) for k in sides()] if down and s < 0 else ())
                with at(rot=(0, 0, 90)):
                    gutter((-D, s*(W+.05), z-.03), D, m=gut)


def chimney(x, y, z0, z1, w=.75, d=.55, m='brick', pots=2, cap='concrete#a8a49a'):
    box(w, d, z1-z0, (x, y, z0), m, b=.01)
    for i, k in enumerate((.05, .1, .06)):
        box(w+k*2, d+k*2, .08, (x, y, z1-.3+i*.08), m, b=.008)
    box(w+.16, d+.16, .07, (x, y, z1), cap, b=.015)
    for i in range(pots):
        with at(x+(i-(pots-1)/2)*.3, y, z1+.06):
            lathe([(.12, 0), (.105, .05), (.095, .3), (.12, .33), (.12, .37), (.095, .38), (.08, .36), (.08, .05)], m='stone#b9643f', seg=16)
    box(w+.05, d+.05, .02, (x, y, z0-.011), 'paint#7f858b', b=0)


# ---- walls
def boards(w, h, ops, m, cols, gab=0, ch=.17, e=.085, v=.05, corner=.09):
    """Lapped weatherboards over a wall facing -Y, cut around its openings."""
    Q, C = [], []
    H = h+gab
    n = int(round(H/ch))
    for k in range(n):
        z0, z1 = H*k/n, H*(k+1)/n
        hw = lambda z: w/2-corner if z <= h or not gab else (w/2)*max(0, 1-(z-h)/gab)
        iv = [(-hw(z0), hw(z0))]
        zm = (z0+z1)/2
        for x, zz, ow, oh, *_ in ops:
            if zz-e < zm < zz+oh+e:
                a, b = x-ow/2-e, x+ow/2+e
                iv = [q for l, r in iv for q in ((l, min(r, a)), (max(l, b), r)) if q[1]-q[0] > .02]
        for l, r in iv:
            l1, r1 = max(l, -hw(z1)), min(r, hw(z1))
            if r1 < l1:
                l1 = r1 = (l+r)/2
            # long runs are butt-jointed from several boards
            nb = max(1, round((r-l)/3.2))
            cut_ = np.linspace(0, 1, nb+1)
            if nb > 1:
                cut_[1:-1] += S.rng.uniform(-.12, .12, nb-1)
            for a, b in zip(cut_, cut_[1:]):
                g = .003 if nb > 1 else 0
                A, B = l+(r-l)*a+g, l+(r-l)*b-g
                A1, B1 = np.clip([A, B], l1, r1)
                Q += [((A, -.034, z0), (B, -.034, z0), (B1, -.012, z1), (A1, -.012, z1)), ((A, -.002, z0), (B, -.002, z0), (B, -.034, z0), (A, -.034, z0))]
                C += [0, 1]
    T = np.repeat(tones(len(Q)//2, *cols, v=v), 2, 0)*np.where(np.array(C)[:, None], .55, 1)
    return quads(Q, m, T, 15, grain='x')


def wall(w, h, ops, m, gab=0, t=.22, clad=None, corner=None):
    """Wall facing -Y with cut openings (x, z, w, h, draw). clad = (material, colours) adds boards."""
    out = [(-w/2, 0), (w/2, 0), (w/2, h)]+([(0, h+gab)] if gab else [])+[(-w/2, h)]
    extr(out, t, (0, t/2, 0), clad[0]+clad[1][0] if clad else m, 'xz', b=0, holes=[[(x-a/2, z), (x+a/2, z), (x+a/2, z+b), (x-a/2, z+b)] for x, z, a, b, *_ in ops], soft=20, grain='x')
    if clad:
        boards(w, h, ops, clad[0], clad[1], gab)
    if corner:
        for s in sides():
            box(.11, .05, h, (s*(w/2-.045), -.027, 0), corner, b=.004)
    for x, z, a, b, draw in ops:
        with at(x, 0, z):
            draw(a, b)


def around(w, d, z=0, x=0, y=0):
    """Yield (index, width) in the frame of the front, right, back and left walls."""
    with at(x, y, z):
        for i, (px, py, r, k) in enumerate(((0, -d/2, 0, w), (w/2, 0, 90, d-.44), (0, d/2, 180, w), (-w/2, 0, -90, d-.44))):
            with at(px, py, 0, (0, 0, r)):
                yield i, k


def win(frame='white', bars=(1, 1), sash=True, shutters=None, sill='same', head='plain', lit=None, curtain='paint#d8d2c4', depth=.1, trim=.085, case=True, box_=None, broken=False, pane='glass#8fa6ae'):
    """Window drawn in an opening: lined reveal, sashes, bars, glass, curtains and a dark or lit room behind."""
    def go(w, h):
        lean = S.lean > 1.01
        g = lambda x0, z0, x1, z1: [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
        f = .055
        # reveal and outer frame
        extr(g(-w/2, 0, w/2, h), .14, (0, .11, 0), frame, 'xz', b=0, holes=[g(-w/2+f*.7, f*.7, w/2-f*.7, h-f*.7)])
        iw, ih = w-f*1.4, h-f*1.4
        z0 = f*.7
        parts = ((z0, ih/2+.02, .075), (z0+ih/2-.02, ih/2+.02, .045)) if sash else ((z0, ih, .06),)
        for zz, hh, y in parts:
            n = 1 if sash else (2 if w > .85 else 1)
            for i in range(n):
                sw = iw/n
                with at(-iw/2+sw*(i+.5), depth*.2+y, zz):
                    extr(g(-sw/2, 0, sw/2, hh), .035, (0, 0, 0), frame, 'xz', b=0 if lean else .005, holes=[g(-sw/2+f*.75, f*.8, sw/2-f*.75, hh-f*.7)])
                    if not broken:
                        quads([((-sw/2+f*.7, .006, f*.7), (sw/2-f*.7, .006, f*.7), (sw/2-f*.7, .006, hh-f*.6), (-sw/2+f*.7, .006, hh-f*.6))], pane)
                    t = .011
                    if lean:
                        X = [-sw/2+sw*(k+1)/(bars[0]+1) for k in range(bars[0])]
                        Z = [hh*(k+1)/(bars[1]+1) for k in range(bars[1])]
                        q = [((x-t, -.012, f*.7), (x+t, -.012, f*.7), (x+t, -.012, hh-f*.6), (x-t, -.012, hh-f*.6)) for x in X]+[((-sw/2+f*.65, -.0115, v-t), (sw/2-f*.65, -.0115, v-t), (sw/2-f*.65, -.0115, v+t), (-sw/2+f*.65, -.0115, v+t)) for v in Z]
                        quads(q, frame) if q else None
                    for k in range(0 if lean else bars[0]):
                        box(.022, .024, hh-f*1.3, (-sw/2+sw*(k+1)/(bars[0]+1), 0, f*.7), frame, b=0)
                    for k in range(0 if lean else bars[1]):
                        box(sw-f*1.3, .0225, .022, (0, 0, hh*(k+1)/(bars[1]+1)-.011), frame, b=0)
        # room
        y = .42
        quads([((-w/2, y, 0), (w/2, y, 0), (w/2, y, h), (-w/2, y, h))], lit or ROOM)
        quads([((-w/2, .23, 0), (-w/2, y, 0), (-w/2, y, h), (-w/2, .23, h)), ((w/2, y, 0), (w/2, .23, 0), (w/2, .23, h), (w/2, y, h)), ((-w/2, .23, 0), (w/2, .23, 0), (w/2, y, 0), (-w/2, y, 0)), ((-w/2, y, h), (w/2, y, h), (w/2, .23, h), (-w/2, .23, h))], ROOM)
        if curtain:
            for s in sides():
                k = 5 if lean else 10
                xs = np.linspace(0, 1, k+1)
                top = np.array([(s*(w/2-.02-w*.27*q), .26+.022*math.sin(q*k*2.2), h-.02) for q in xs])
                bot = np.array([(s*(w/2-.02-w*.2*q), .26+.03*math.sin(q*k*2.2+.5), .03) for q in xs])
                q = [(top[i], top[i+1], bot[i+1], bot[i]) if s > 0 else (top[i+1], top[i], bot[i], bot[i+1]) for i in range(k)]
                quads(q, curtain, soft=70)
        # outside trim
        if case:
            c = trim
            for s in sides():
                box(c, .045, h+.0, (s*(w/2+c/2-.004), -.0275, 0), frame, b=0 if lean else .005)
            box(w+2*c+.03, .055, c*1.15, (0, -.03, h-.002), frame, b=0 if lean else .006)
            if head == 'cap':
                box(w+2*c+.12, .11, .035, (0, -.055, h+c*1.15), frame, b=0 if lean else .006)
        if head == 'lintel':
            q = [(-w/2-.09, h), (w/2+.09, h), (w/2+.16, h+.22), (-w/2-.16, h+.22)]
            extr(q, .05, (0, -.018, .005), 'concrete#cfc8b8', 'xz', b=0 if lean else .006)
            extr([(-.07, h-.02), (.07, h-.02), (.1, h+.26), (-.1, h+.26)], .08, (0, -.03, 0), 'concrete#d8d2c4', 'xz', b=0 if lean else .008)
        elif head == 'arch':
            n = 9
            for i in range(n):
                x = (i-(n-1)/2)/(n-1)
                box((w+.18)/n-.012, .03, .2, (x*(w+.18), -.008, h-abs(x)**2*.0), 'brick~.5#8a4634', (0, x*24, 0), b=0)
        if sill:
            sm = frame if sill == 'same' else sill
            box(w+.26, .16, .05, (0, -.055, -.042), sm, b=0 if lean else .008)
            box(w+.12, .05, .06, (0, -.026, -.105), sm, b=0)
        for s in sides() if shutters else ():
            sw = w*.46
            with at(s*(w/2+trim+sw/2+.01), -.045, 0):
                extr(g(-sw/2, 0, sw/2, h), .035, m=shutters, plane='xz', b=0 if lean else .004, holes=[g(-sw/2+.045, .07, sw/2-.045, h/2-.03), g(-sw/2+.045, h/2+.03, sw/2-.045, h-.06)])
                Q = []
                for a, b in ((.07, h/2-.03), (h/2+.03, h-.06)):
                    n = max(3, int((b-a)/(.09 if lean else .062)))
                    for i in range(n):
                        z = a+(b-a)*i/n
                        zz = (b-a)/n
                        Q += [((-sw/2+.04, -.014, z), (sw/2-.04, -.014, z), (sw/2-.04, .012, z+zz), (-sw/2+.04, .012, z+zz)), ((-sw/2+.04, .012, z), (sw/2-.04, .012, z), (sw/2-.04, -.014, z), (-sw/2+.04, -.014, z))]
                quads(Q, shutters)
        if box_:
            with at(0, -.2, -.1):
                extr([(-.13, 0), (.1, 0), (.13, .2), (-.15, .2)], w+.1, m=box_, plane='yz', b=.008)
                shrub(w*.5, (0, -.01, .22), (1, .28, .24), 90, .09, flowers=14)
        if broken:
            for a, b, r in ((-.12, h*.3, 14), (.05, h*.62, -9)):
                box(w+.24, .03, .16, (a*.2, -.07, b), 'wood#6a5f58', (0, r, 0), b=.004)
                for s in sides():
                    cyl(.008, .012, (s*(w/2+.06), -.085, b+.08-s*math.tan(math.radians(r))*(w/2+.06)), 'paint#35373b', axis='y', seg=8)
    return go


def door_(m='paint#4a2f20', frame='white', panels=(2, 3), glass=False, transom=0., knob='gold', side=0., hood=None, knocker=False, planks_=False, step_=None):
    """Panelled front door in an opening, with casing and optional transom light."""
    def go(w, h):
        g = lambda x0, z0, x1, z1: [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
        dh = h-transom
        for s in sides():
            box(.05, .2, h, (s*(w/2-.025), .1, 0), frame, b=0)
            box(.12, .06, h, (s*(w/2+.055), -.03, 0), frame, b=.006)
        box(w-.1, .2, .05, (0, .1, h-.05), frame, b=0)
        box(w+.28, .07, .15, (0, -.034, h), frame, b=.008)
        box(w+.36, .12, .04, (0, -.055, h+.15), frame, b=.008)
        iw = w-.1
        if transom:
            box(iw, .12, .05, (0, .1, dh-.02), frame, b=0)
            quads([((-iw/2, .11, dh+.03), (iw/2, .11, dh+.03), (iw/2, .11, h-.05), (-iw/2, .11, h-.05))], 'glass#8fa6ae')
            for i in range(1, 4):
                box(.02, .03, transom-.08, (-iw/2+iw*i/4, .1, dh+.03), frame, b=0)
        quads([((-w/2, .3, 0), (w/2, .3, 0), (w/2, .3, h), (-w/2, .3, h))], ROOM)
        H = dh-.03
        if planks_:
            n = 6
            for i in range(n):
                box(iw/n-.006, .05, H, (-iw/2+iw*(i+.5)/n, .1, .01), m, b=.006)
            for z in (H*.18, H*.78):
                rextr([(-iw/2+.02, z), (iw*.28, z+.012), (iw*.38, z+.03), (iw*.28, z+.048), (-iw/2+.02, z+.06)], .014, .003, (0, .068, 0), 'paint#35373b', 'xz')
                rivets([(-iw/2+.08+i*.13, .061, z+.03) for i in range(4)], .009, (90, 0, 0), 'paint#35373b')
        else:
            nx, nz = panels
            cw, st = (iw-.09*(nx+1))/nx, .1
            zs = [0]+list(np.cumsum(np.array([1.25, 1., .55][:nz])/sum([1.25, 1., .55][:nz])))
            zz = [(st+.06+(H-st*1.6)*a, st+.06+(H-st*1.6)*b-.09) for a, b in zip(zs, zs[1:])]
            hol = [g(-iw/2+.09+i*(cw+.09), a, -iw/2+.09+i*(cw+.09)+cw, b) for i in range(nx) for a, b in zz]
            extr(g(-iw/2+.004, .01, iw/2-.004, H), .05, (0, .1, 0), m, 'xz', b=.004, holes=hol)
            for k, q in enumerate(hol):
                (x0, z0), (x1, _), (_, z1), _ = q
                if glass and k % nz == nz-1 or glass == 'all' and k % nz:
                    quads([((x0, .1, z0), (x1, .1, z0), (x1, .1, z1), (x0, .1, z1))], 'glass#a8bcc0')
                else:
                    a, b = min(.05, (x1-x0)*.2), .018
                    I, J = [(x0, .112, z0), (x1, .112, z0), (x1, .112, z1), (x0, .112, z1)], [(x0+a, .112-b, z0+a), (x1-a, .112-b, z0+a), (x1-a, .112-b, z1-a), (x0+a, .112-b, z1-a)]
                    quads([(I[i], I[(i+1) % 4], J[(i+1) % 4], J[i]) for i in range(4)]+[J], m)
        s = 1
        ball(.032, (iw/2-.075, .02, H*.46), knob, seg=16)
        cyl(.012, .05, (iw/2-.075, .05, H*.46), knob, axis='y', seg=10)
        rextr(rrect(.05, .16, .015, 3, iw/2-.075, H*.46), .008, .002, (0, .072, 0), knob, 'xz')
        if knocker:
            torus(.05, .008, (0, .055, H*.68), knob, axis='y', seg=20, seg2=8)
            ball(.018, (0, .062, H*.68+.05), knob, seg=12)
            box(w*.24, .01, .045, (0, .07, H*.5), knob, b=.003)
        box(w, .2, .03, (0, .05, 0), 'concrete#8f8b83', b=.004)
    return go


def pillows(rows, m, cols, seed_v=.14):
    """Face stones on a wall facing -Y as (x0, x1, z0, z1, depth); rough faces with sloped edges, in one mesh."""
    V, F, C = [], [], []
    T = tones(len(rows), *cols, v=seed_v)
    for (x0, x1, z0, z1, y), c in zip(rows, T):
        e = min(.035, (x1-x0)*.18, (z1-z0)*.2)
        r = S.rng.uniform(-.3, .3, (8, 3))*e
        O = np.array([(x0, .02, z0), (x1, .02, z0), (x1, .02, z1), (x0, .02, z1)])
        I = np.array([(x0+e, -y, z0+e), (x1-e, -y, z0+e), (x1-e, -y, z1-e), (x0+e, -y, z1-e)])+r[:4]*[1, .7, 1]
        M = O*[1, 0, 1]+[0, -y*.55, 0]+r[4:]*[.5, .3, .5]
        o = len(V)
        V += [*O, *M, *I]
        C += [c*.55]*4+[c*.9]*4+[c*1.05]*4
        for i in range(4):
            j = (i+1) % 4
            for g in (0, 4):
                F += [(o+g+i, o+g+j, o+g+4+j), (o+g+i, o+g+4+j, o+g+4+i)]
        F += [(o+8, o+9, o+10), (o+8, o+10, o+11)]
    return emit(V, F, m, soft=89, tint=np.clip(C, 0, 1))


def lantern(x, y, z, m='paint#25272b', lit='glow#ffcf7a*.8', s=1.):
    """Wall lantern on a curled bracket."""
    with at(x, y, z, s=s):
        rbox(.09, .02, .2, (0, -.01, -.06), m, r=.008)
        tube([(0, -.01, .09), (0, -.08, .15), (0, -.16, .13), (0, -.16, .1)], .009, m, 8, 4)
        with at(0, -.16, -.12):
            lathe([(0, .2), (.075, .2), (.05, .235), (.015, .25), (0, .27)], m=m, seg=6, soft=15)
            lathe([(0, 0), (.04, 0), (.055, .02), (0, .02)], m=m, seg=6, soft=15)
            lathe([(.048, .02), (.066, .2)], m='glass#ffe2a8', seg=6, soft=15)
            ball(.028, (0, 0, .1), lit, s=(1, 1, 1.5), seg=10, rows=8)
            for i in ring(6, .057):
                rod((-.008, 0, .02), (.009, 0, .2), .004, m, seg=4)


# ---- planting and ground
def shrub(r, at_, s=(1, 1, .8), n=260, L=.11, flowers=0, tint=('#2f5226', '#82ab4a'), blooms=('#e06a8a', '#f0d04a', '#f6f1ea')):
    """Leafy bush: a dark core, a shell of leaves facing out, and optional flowers."""
    x, y, z = at_
    sx, sy, sz = (r*k for k in s)
    with at(x, y, z):
        blob(1, (0, 0, 0), 'leaf', (sx*.86, sy*.86, sz*.86), n=.12, freq=4, sub=2, tint=('#1d3218', '#34552a'))
        q = r*(sx*sy*sz)**(1/3)/r
        with at(0, 0, 0, s=(sx/q, sy/q, sz/q)):
            foliage([((0, 0, q*.12), None)], q*1.02, n, L, L*.6, tint=tint, flat=.95)
        P = S.rng.normal(size=(max(flowers, 1)*3, 3))
        P[:, 2] = np.abs(P[:, 2])+.1
        P[:, 1] -= .4
        P /= np.linalg.norm(P, axis=1)[:, None]
        n, c, N = len(P), P*[sx, sy, sz]*1.05, P*[1/sx, 1/sy, 1/sz]
        if flowers:
            i = S.rng.choice(n, flowers, replace=False)
            for c_ in blooms:
                q = i[S.rng.random(flowers) < .4]
                if len(q):
                    leaves(np.repeat(c[q]*1.04, 5, 0), np.repeat(N[q], 5, 0), L*.42, L*.36, (c_, c_), wide=.2)


def path(pts, w, m='concrete#a9a499', gap=.05):
    for i, (x, y, l) in enumerate(pts):
        rbox(w, l-gap, .06, (x, y, 0), m, r=.02, rot=(0, 0, rand(-1.5, 1.5)), seg=1)


def railing(a, b, h, m='white', gap=.13, r=.018, top=.05, square=True, base=.1):
    """Balustrade between two points."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b-a)
    n = max(1, int(L/gap))
    beam(a+[0, 0, h], b+[0, 0, h], top*1.5, top, m)
    beam(a+[0, 0, base], b+[0, 0, base], top, top*.8, m)
    for i in range(n):
        p = a+(b-a)*(i+.5)/n
        if square:
            box(r*1.6, r*1.6, h-base, (p[0], p[1], p[2]+base), m, b=0)
        else:
            H = h-base
            lathe([(r*1.3, 0), (r*1.3, H*.12), (r*.7, H*.16), (r*1.7, H*.36), (r*.8, H*.72), (r*1.3, H*.84), (r*1.3, H)], (p[0], p[1], p[2]+base), m, 9, soft=40)


def post(x, y, z, h, w=.13, m='white'):
    box(w, w, h, (x, y, z), m, b=.008)
    box(w+.06, w+.06, .16, (x, y, z), m, b=.008)
    box(w+.05, w+.05, .05, (x, y, z+h-.18), m, b=.006)
    box(w+.09, w+.09, .08, (x, y, z+h-.08), m, b=.008)


def porch(x0, x1, y, dep, z, h, m='white', deck='wood#a88e6c', roof=('concrete', ('#4f565f',)), gapx=0., gw=1.4, posts=5, wall_=.0, rise=.5, steps=3, gut='paint#e4e2da'):
    """Veranda in front of a wall at y: deck boards, posts, balustrade, brackets and a shingled lean-to roof."""
    w, xm = x1-x0, (x0+x1)/2
    n = int(dep/.145)
    for i in range(n):
        box(w, dep/n-.008, .035, (xm, y-dep*(i+.5)/n, z-.047), deck, b=.004, tint=None)
    box(w-.04, dep-.05, .12, (xm, y-dep/2, z-.16), m, b=0)
    k = int(w/.16)
    for i in range(k+1):  # lattice skirt
        x = x0+.05+(w-.1)*i/k
        if abs(x-gapx) > gw/2:
            box(.05, .02, z-.18, (x, y-dep+.05, 0), m, b=0)
    xs = [x for x in np.linspace(x0+.1, x1-.1, posts) if abs(x-gapx) > gw/2-.05]+[gapx-gw/2, gapx+gw/2]
    xs = sorted(xs)
    xs = [x for i, x in enumerate(xs) if i == 0 or x-xs[i-1] > .3]
    for x in xs:
        post(x, y-dep+.12, z, h, m=m)
        for s in sides():
            if x0+.3 < x+s*.3 < x1-.3+.3:
                rextr([(0, 0), (0, -.32), (s*.05, -.3), (s*.12, -.16), (s*.3, -.05), (s*.32, 0)][::s], .04, .006, (x+s*.06, y-dep+.12, z+h-.1), m)
    for a, b in zip(xs, xs[1:]):
        if not (a < gapx < b):
            railing((a+.06, y-dep+.12, z), (b-.06, y-dep+.12, z), .85, m)
    for x in (x0+.1, x1-.1):
        railing((x, y-dep+.2, z), (x, y-.05, z), .85, m)
    box(w, .1, .2, (xm, y-dep+.12, z+h), m, b=.006)
    e = .28
    slope([(x0-.15, y-dep-e, z+h+.16), (x1+.15, y-dep-e, z+h+.16), (x1+.15, y-.03, z+h+.2+rise), (x0-.15, y-.03, z+h+.2+rise)], roof[0], roof[1], t=.07)
    gutter((x0-.15, y-dep-e-.05, z+h+.14), x1+.15, m=gut)
    box(w, dep-.1, .03, (xm, y-dep/2, z+h+.05), m, b=0)
    for s in sides():
        extr([(y-dep+.07, z+h+.19), (y-.02, z+h+.19), (y-.02, z+h+.13+rise)], .05, (xm+s*(w/2-.03), 0, 0), m, 'yz', b=0)
    for i in range(steps):
        hh = z*(steps-i)/(steps+1)
        box(gw-.1, .3, .045, (gapx, y-dep-.15-.28*i, hh-.045), deck, b=.008)
        box(gw-.16, .03, hh-.045, (gapx, y-dep-.03-.28*i-.0, 0), m, b=0)
    for s in sides():
        ln = .28*steps
        extr([(y-dep, 0), (y-dep-ln-.02, 0), (y-dep-ln-.02, .06), (y-dep, z-.06)][::-1], .05, (gapx+s*(gw/2-.03), 0, 0), m, 'yz', b=0)


def plinth(w, d, h, m='stone', out=.05):
    box(w+out*2, d+out*2, h-.05, (0, 0, 0), m, b=.01)
    box(w+out*2+.06, d+out*2+.06, .05, (0, 0, h-.05), m, b=.012)


def lawn(w, d, at_=(0, 0), n=0):
    pass


def row(n, w, z, a, b, draw, skip=()):
    """Evenly spaced openings; skip leaves out positions."""
    return [(-w/2+w*(i+.5)/n, z, a, b, draw) for i in range(n) if i not in skip]


W4 = lambda *a, **k: win(*a, **k)


# ---- the houses
@asset('buildings', 'bungalow-suburban', HS, 'house suburb home porch')
def _():
    thrifty()
    w, d, h, z = 9, 7, 2.75, .45
    c = ('paint', ('#dfe6ea', '#d8e0e5'))
    plinth(w, d, z, 'brick#96604a', .03)
    A = win(bars=(1, 0), head='cap')
    for i, k in around(w, d, z):
        ops = [(-3.1, .75, 1.15, 1.35, A), (-1.75, .75, 1.15, 1.35, A), (0, .012, 1.0, 2.15, door_('paint#8a2f2a', glass=True, knob='gold')), (2.6, .7, 1.9, 1.4, win(bars=(2, 1), sash=False, head='cap'))] if i == 0 else \
            [(-1.7, .8, 1.0, 1.25, A), (1.7, .8, 1.0, 1.25, A)] if i != 2 else [(-3, .8, 1.1, 1.25, A), (0, .012, .95, 2.1, door_('paint#e8e4da', panels=(2, 2))), (3, .8, 1.1, 1.25, A)]
        wall(k, h, ops, None, gab=0 if i % 2 == 0 else 2.0*(k/d), clad=c, corner='white' if i % 2 == 0 else None)
    pitched(w, d, 2.15, z+h, .45, 'concrete', ('#4f565f', '#5a616a', '#474d55'))
    porch(-4.5, 4.5, -d/2, 1.8, z, 2.2, roof=('concrete', ('#4f565f', '#5a616a', '#474d55')), posts=5, rise=.3)
    chimney(2.7, .9, z+h+.6, z+h+3.0)
    # gable vents
    for s in sides():
        with at(s*w/2, 0, z+h+1.0, (0, 0, s*90)):
            extr(circ(.26, 20), .06, (0, -.03, 0), 'white', 'xz', holes=[circ(.2, 20)])
            for k in range(5):
                box(.36*math.cos((k-2)*.55), .03, .05, (0, -.03, -.16+k*.075), 'white', (35, 0, 0), b=0)
    for x, r in ((-4.0, .42), (-3.1, .36), (-2.2, .4), (2.0, .38), (2.9, .44), (3.9, .36)):
        shrub(r, (x, -5.75, r*.35), n=170, flowers=16)
    path([(rand(-.03, .03), -6.65-i*.55, .55) for i in range(3)], 1.1)
    with at(1.9, -7.7, 0):  # mailbox
        box(.09, .09, 1.05, (0, 0, 0), 'white', b=.008)
        extr([(-.1, 0), (.1, 0), (.1, .12), (.07, .19), (0, .22), (-.07, .19), (-.1, .12)], .42, (0, 0, 1.05), 'paint#8a2f2a', 'xz', b=.008)
        box(.012, .05, .16, (.11, .05, 1.14), 'gloss#e3b52c', b=.002)
    with at(-.95, -5.6, z):
        cup(.17, .26, .02, m='terracotta', r2=.21)
        shrub(.24, (0, 0, .36), n=70, flowers=10)
    lantern(.78, -d/2-.03, z+1.75)


@asset('buildings', 'townhouse-brick', HS, 'house terrace city home')
def _():
    thrifty()
    w, d, h, z = 5.5, 7, 3.0, .6
    plinth(w, d, z, 'concrete#b8b1a2', .05)
    A = win(bars=(1, 0), head='lintel', sill='concrete#cfc8b8', case=False)
    for f in range(3):
        for i, k in around(w, d, z+h*f):
            xs = (-1.75, 0, 1.75)
            if i == 0:
                ops = [(x, .7, .95, 1.6 if f < 2 else 1.4, A) for x in xs]
                if f == 0:
                    ops = [(-1.75, .012, 1.05, 2.5, door_('paint#1f3a34', transom=.4, knocker=True)), (0, .7, .95, 1.6, A), (1.75, .7, .95, 1.6, A)]
            else:
                ops = [(x, .8, .85, 1.35, win(bars=(1, 0), head=None, sill='concrete#cfc8b8', case=False)) for x in ((-1.6, 1.6) if i == 2 else (0,) if f else ())]
            wall(k, h, ops, 'brick')
        if f:
            box(w+.1, d+.1, .13, (0, 0, z+h*f-.065), 'concrete#cfc8b8', b=.012)
    T = z+3*h
    # bracketed cornice
    box(w+.14, d+.14, .22, (0, 0, T-.02), 'concrete#cfc8b8', b=.01)
    for i, k in around(w+.14, d+.14, T+.02):
        if i != 2:
            n = int(k/.42)
            for j in range(n+1):
                rextr([(0, .02), (-.05, 0), (-.08, .1), (-.26, .17), (-.28, .3), (0, .3)][::-1], .1, .01, (-k/2+.07+(k-.14)*j/n, 0, -.12), 'concrete#d8d2c4', 'yz', seg=2)
    box(w+.75, d+.75, .1, (0, 0, T+.2), 'concrete#d8d2c4', b=.02)
    box(w+.87, d+.87, .07, (0, 0, T+.3), 'concrete#d8d2c4', b=.02)
    # mansard with dormers
    z1, hh = T+.36, 2.0
    a, b = (w/2+.2, d/2+.2), (w/2-.45, d/2-.45)
    q = lambda s: [np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)])*s, ][0]
    P, R = q(1)*a, q(1)*b
    sl = ('#4a5260', '#535c6a', '#404755')
    for i in range(4):
        j = (i+1) % 4
        slope([(*P[i], z1), (*P[j], z1), (*R[j], z1+hh), (*R[i], z1+hh)], 'concrete', sl, cw=.24, ch=.2, lift=.022)
        caps((*P[i], z1), (*R[i], z1+hh), .07, 'paint', ('#8b9198',), .8, up=.01)
    box(b[0]*2+.12, b[1]*2+.12, .1, (0, 0, z1+hh-.03), 'paint#7f858b', b=.015)
    box(b[0]*2-.1, b[1]*2-.1, .03, (0, 0, z1+hh+.06), 'concrete#6b6f74', b=0)
    for x in (-1.45, 1.45) if False else (-1.35, 1.35):
        with at(x, -d/2-.08, z1+.2):
            wall(1.15, 1.35, [(0, .14, .75, 1.05, win(bars=(1, 0), sill='same', trim=.07, curtain=None))], 'white', gab=0, t=.12)
            for s in sides():
                box(.05, 1.1, 1.35, (s*.53, .665, 0), 'paint#7f858b', b=0)
            extr(np.vstack([arc(.66, 0, 180, 12), arc(.56, 180, 0, 12)])*[1, .5], .95, (0, .34, 1.35), 'paint#8b9198', 'xz', b=.01)
            extr(arc(.565, 0, 180, 12)*[1, .5], .1, (0, .06, 1.35), 'white', 'xz', b=0)
    for x, y in ((w/2-.6, -1.2), (w/2-.6, 1.6)):
        chimney(x, y, z1+1.4, z1+hh+1.05, .6, .95, pots=1)
    # stoop with iron rails, area railings and planters
    for i in range(4):
        rbox(1.7, .3*(4-i), z*(1+i)/4-z*i/4, (-1.75, -d/2-.3*(4-i)/2-.05, z*i/4), 'concrete#a8a294', r=.02, seg=1)
    for s in sides():
        x = -1.75+s*.78
        y0, y1 = -d/2-.12, -d/2-1.15
        tube([(x, y0, z+.9), (x, y0-.2, z+.9), (x, y1, .98), (x, y1-.08, .9)], .02, 'paint#25272b', 10, 3)
        for i in range(6):
            t = i/5
            y = y0+(y1-y0)*t
            zz = z*max(0, 1-(max(0, t-.08))*1.05)
            rod((x, y, zz*.98), (x, y, z+.9+(0 if t < .19 else (.98-z-.9)*(t-.19)/.81)), .012, 'paint#25272b', seg=8)
        ball(.04, (x, y1-.08, .95), 'paint#25272b', seg=12)
    for i in range(20):
        x = -.72+i*.18
        rod((x, -d/2-.95, .1), (x, -d/2-.95, 1.05), .012, 'paint#25272b', seg=6)
        lathe([(0, 0), (.022, .02), (.012, .05), (0, .12)], (x, -d/2-.95, 1.04), 'paint#25272b', 6)
    for zz in (.22, .95):
        box(3.5, .03, .03, (.99, -d/2-.95, zz), 'paint#25272b', b=0)
    box(3.6, .22, .12, (.99, -d/2-.95, 0), 'concrete#b8b1a2', b=.01)
    for x in (.0, 1.75):
        with at(x, -d/2, z+.7):
            box(1.1, .2, .16, (0, -.2, -.22), 'terracotta', b=.01)
            shrub(.55, (0, -.2, .0), (1, .3, .32), 110, .09, flowers=20)
    lantern(-.95, -d/2, z+1.8)
    text('24', .13, (-2.45, -d/2-.012, z+1.7), 'gold', t=.02)
    gutter((-w/2-.4, -d/2-.44, T+.32), w/2+.4, .05, 'paint#25272b', down=[(w/2-.12, .36)])


@asset('buildings', 'villa-mediterranean', HS, 'house coast home')
def _():
    thrifty()
    w, d, h, z = 11, 8, 3.0, .35
    m, tr = 'plaster#f0dcb8', 'plaster#faf3e4'
    plinth(w, d, z, 'stone#c9b48e', .06)
    sh = 'paint#3f7a86'
    A = win('paint#4a6b72', bars=(1, 1), sash=False, shutters=sh, head=None, case=False, sill=tr, curtain='paint#f2ead8')
    tl = ('#b8613a', '#c9744a', '#a5532f', '#c4693f')
    for f in range(2):
        for i, k in around(w, d, z+f*h):
            if i == 0:
                ops = [(-3.5, .012, 1.6, 2.4, door_('wood#3f5a6b', frame=tr, panels=(2, 3), glass=True))] if f == 0 else [(-3.5, .1, 1.5, 2.25, win('paint#4a6b72', bars=(1, 3), sash=False, head=None, case=False, sill=None, curtain='paint#f2ead8'))]
                ops += [(x, .85, 1.0, 1.45, A) for x in (-.4, 1.9, 4.2)]
            else:
                ops = [(x, .85, 1.0, 1.4, A) for x in ((-3.6, 0, 3.6) if i == 2 else (-2, 2))]
            wall(k, h, ops, m)
    box(w+.05, d+.05, .1, (0, 0, z+h-.05), tr, b=.02)
    T = z+2*h
    hipped(w, d, 1.9, T+.16, .5, 'plaster', tl, trim=tr, gut='paint#7d5a3c', cw=.27, ch=.38, lift=.03, barrel=True)
    # corner quoins
    for sx in sides():
        for i in range(15):
            box(.42 if i % 2 else .3, .035, .32, (sx*(w/2-(.21 if i % 2 else .15)+.03), -d/2-.012, z+.12+i*.385), tr, b=0)
    # arched loggia and balcony
    with at(-3.5, -d/2-1.0, 0):
        box(3.6, 1.95, .3, (0, 0, 0), 'stone#c9b48e', b=.02)
        box(3.36, 1.8, .06, (0, 0, .29), 'terracotta', b=.01)
        for s in sides():
            lathe([(.2, 0), (.2, .08), (.17, .12), (.19, .17), (.145, .22), (.14, .9), (.125, 1.85), (.15, 1.9), (.13, 1.94), (.2, 2.04), (.2, 2.1), (0, 2.1)], (s*1.45, -.72, .34), tr, 20, soft=35)
            box(.4, .4, .12, (s*1.45, -.72, .33), tr, b=.015)
        q = arc(1.25, 180, 0, 18)*[1, .42]
        extr(np.vstack([[(-1.7, 0), (-1.25, 0)], q[1:-1], [(1.25, 0), (1.7, 0), (1.7, .72), (-1.7, .72)]]), .34, (0, -.72, 2.44), m, 'xz', b=.01)
        for s in sides():
            extr([(-.72, 2.44), (.85, 2.44), (.85, 3.16), (-.72, 3.16)], .3, (s*1.52, 0, 0), m, 'yz', b=0)
        box(3.7, 2.0, .16, (0, -.03, 3.14), tr, b=.03)
        railing((-1.7, -.9, 3.3), (1.7, -.9, 3.3), .9, tr, .22, .045, .08, False, .06)
        for s in sides():
            railing((s*1.7, -.82, 3.3), (s*1.7, .85, 3.3), .9, tr, .22, .045, .08, False, .06)
            box(.22, .22, 1.05, (s*1.7, -.9, 3.3), tr, b=.015)
            ball(.12, (s*1.7, -.9, 4.44), tr, seg=16)
            with at(s*1.32, -.5, 3.3):
                cup(.15, .3, .02, m='terracotta', r2=.2)
                shrub(.26, (0, 0, .4), n=80, flowers=22, blooms=('#c43a7a', '#e06aa8'))
        lantern(1.0, .93, 1.9)
    # bougainvillea climbing the wall
    tube([(5.2, -d/2-.1, 0), (5.1, -d/2-.08, 1.2), (5.25, -d/2-.07, 2.4), (4.7, -d/2-.07, 3.2)], [.05, .035, .02], 'wood#6b5440', 8, 4)
    P = np.array([(np.interp(t, [0, .3, .6, 1], [5.1, 5.15, 4.9, 3.2])+rand(-.45, .45), -d/2-rand(.05, .22), np.interp(t, [0, .3, .6, 1], [.7, 2, 3.05, 3.3])+rand(-.3, .3)) for t in S.rng.random(620)])
    k = S.rng.random(len(P)) < .55
    N = np.array([0, -1, .35])+S.rng.normal(0, .5, P.shape)
    leaves(P[k], N[k], .13, .1, ('#3f6a2e', '#7da050'))
    leaves(P[~k]+[0, -.03, 0], N[~k], .1, .1, ('#b02a6e', '#e85aa6'), wide=.3)
    for x, r in ((.7, .4), (3.1, .45), (-6.0, .4)):
        with at(x, -d/2-.75, 0):
            lathe([(0, 0), (.2, 0), (.2, .04), (.17, .06), (.32, .34), (.36, .5), (.34, .56), (.3, .54), (.27, .5), (0, .48)], m='terracotta', seg=24, soft=30)
            shrub(r, (0, 0, .72), n=180, flowers=0, tint=('#3b5a34', '#93a870'))
    path([(-3.5, -6.6-i*.62, .62) for i in range(3)], 1.8, 'stone#cdb890')


@asset('buildings', 'farmhouse-white', HS, 'house country rural home')
def _():
    thrifty()
    w, d, h, z = 10, 7, 2.8, .5
    c = ('paint', ('#eeeae0', '#e8e4d8'))
    plinth(w, d, z, 'stone#948e84', .04)
    A = win(bars=(1, 1), shutters='paint#2f4f3f', head='cap')
    B = win(bars=(1, 1), head='cap')
    for f in range(2):
        for i, k in around(w, d, z+h*f):
            if i == 0:
                ops = row(5, w, .75, .9, 1.45, A, (2,) if not f else ())
                if not f:
                    ops.append((0, .012, 1.05, 2.2, door_('paint#2f4f3f', transom=0, glass=True)))
            else:
                ops = row(4 if i == 2 else 2, k, .75, .9, 1.4, B)
            wall(k, h, ops, None, gab=0 if not f or i % 2 == 0 else 3.0*k/d, clad=c, corner='white' if i % 2 == 0 else None)
        if f:
            for s in sides():
                box(w+.02, .05, .16, (0, s*(d/2+.028), z+h-.08), 'white', b=.004)
    T = z+2*h
    rd = ('#7a3f35', '#86493d', '#6d372e')
    pitched(w, d, 3.05, T, .45, 'concrete', rd)
    for s in sides():
        with at(s*w/2, 0, T+.75, (0, 0, s*90)):
            win(bars=(1, 1), head='cap', curtain=None)(.8, 1.0) if False else None
            box(.84, .04, 1.04, (0, -.05, -.02), 'white', b=.004)
            for k in range(9):
                box(.72, .03, .09, (0, -.075, .05+k*.105), 'white', (30, 0, 0), b=0)
    porch(-5, 5, -d/2, 2.0, z, 2.15, roof=('concrete', rd), posts=6, rise=.32, gw=1.6)
    chimney(-3.5, .8, T+1.2, T+4.0)
    chimney(3.9, -.4, T+2.0, T+3.9, .6, .5, pots=1)
    # rocking chair-side details: porch swing, wood pile and barrel
    with at(-3.2, -d/2-.75, z):
        box(1.3, .42, .04, (0, 0, .42), 'wood#8a6a48', b=.006)
        for k in range(8):
            box(.05, .02, .45, (-.56+k*.16, .22, .46), 'wood#8a6a48', (-8, 0, 0), b=0)
        box(1.3, .03, .06, (0, .29, .88), 'wood#8a6a48', b=.006)
        for s in sides():
            box(.05, .42, .04, (s*.62, 0, .66), 'wood#8a6a48', b=.005)
            box(.045, .045, .24, (s*.62, -.18, .44), 'wood#8a6a48', b=0)
            rod((s*.62, .0, .68), (s*.62, 0, 2.18), .01, 'wood#cdb890', seg=6)
    for i in range(3):
        for j in range(7-i):
            cyl(.085, .5, (2.6+j*.175+i*.0875, -d/2-.35, z+.085+i*.15), 'bark', axis='y', seg=9)
    for x, r in ((-4.4, .46), (-3.3, .5), (-2.1, .44), (2.1, .48), (3.2, .5), (4.3, .44)):
        shrub(r, (x, -d/2-2.75, r*.4), n=170, flowers=18, blooms=('#f6f1ea', '#7a8ad0', '#e6a0c0'))
    path([(rand(-.05, .05), -7.0-i*.6, .6) for i in range(3)], 1.2, 'stone#a39c8f')
    lantern(.82, -d/2-.03, z+1.75)
    with at(5.7, -1.5, 0):  # rain barrel
        lathe([(.24, 0), (.3, .3), (.31, .45), (.3, .6), (.25, .9), (.22, .9), (.22, .84), (0, .84)], m='wood#7a5a3a', seg=20, soft=40)
        for q in (.12, .42, .75):
            pipe(.31-abs(q-.45)*.13, .24, .04, (0, 0, q), 'paint#35373b', 22)


@asset('buildings', 'house-garage-family', HS, 'house suburb home')
def _():
    thrifty()
    w, d, h, z = 12, 8, 3.0, .3
    m = 'brick#b98a68'
    rf = ('#5a4a42', '#64534a', '#4f4039')
    plinth(w, d, z, 'concrete#a39c90', .02)
    A = win(bars=(1, 1), head='arch', case=False, sill='concrete#d8d2c4')

    def garage(gw, gh):
        box(.12, .1, gh+.12, (-gw/2-.055, -.03, 0), 'white', b=.006)
        box(.12, .1, gh+.12, (gw/2+.055, -.03, 0), 'white', b=.006)
        box(gw, .1, .13, (0, -.03, gh-.01), 'white', b=.006)
        n, k = 4, 6
        for i in range(n):
            hh = gh/n
            box(gw, .05, hh-.012, (0, .1, i*hh), 'paint#e6e2d8', b=.006)
            for j in range(k):
                x = -gw/2+gw*(j+.5)/k
                if i == 3:
                    box(gw/k-.12, .02, hh-.18, (x, .07, i*hh+.09), 'gloss#24303a', b=0)
                    box(.02, .03, hh-.18, (x, .066, i*hh+.09), 'white', b=0)
                    extr([(-gw/k/2+.05, .07), (gw/k/2-.05, .07), (gw/k/2-.05, hh-.07), (-gw/k/2+.05, hh-.07)], .02, (x, .068, i*hh), 'white', b=0, holes=[[(-gw/k/2+.075, .095), (gw/k/2-.075, .095), (gw/k/2-.075, hh-.095), (-gw/k/2+.075, hh-.095)]])
                else:
                    rbox(gw/k-.12, .03, hh-.17, (x, .072, i*hh+.085), 'paint#e6e2d8', r=.012, seg=1)
        rbox(.22, .03, .03, (0, .045, .32), 'black', r=.008)
        quads([((-gw/2, .2, 0), (gw/2, .2, 0), (gw/2, .2, gh), (-gw/2, .2, gh))], ROOM)
    for i, k in around(w, d, z):
        if i == 0:
            ops = [(-4.3, .8, 1.5, 1.4, win(bars=(2, 1), sash=False, head='arch', case=False, sill='concrete#d8d2c4')), (-2.4, .8, .95, 1.4, A), (-.6, .012, 1.1, 2.2, door_('paint#2f4a5e', glass=True)), (3.55, .012, 4.3, 2.3, garage)]
        else:
            ops = row(4 if i == 2 else 2, k, .8, 1.1, 1.35, A)
        wall(k, h, ops, m, gab=0 if i % 2 == 0 else 2.6*k/d)
    T = z+h
    pitched(w, d, 2.7, T, .45, 'concrete', rf)
    # front cross gable over the garage
    gx, gw, gd, gh = 3.55, 5.0, .9, 1.9
    with at(gx, -d/2-gd/2-.02, 0):
        pass
    with at(gx, -d/2-.03, T-.05):
        extr([(-gw/2, 0), (gw/2, 0), (0, gh)], .12, (0, .02, 0), 'paint#efe9dc', 'xz', b=0)
        boards(gw, 0, [(0, .55, .7, .7)], 'paint', ('#efe9dc', '#e6e0d2'), gab=gh)
        with at(0, 0, .55):
            box(.74, .04, .74, (0, -.05, -.02), 'white', b=.004)
            box(.58, .02, .58, (0, -.067, .06), 'gloss#24303a', b=0)
            for s in (0, 90):
                box(.03, .03, .58, (0, -.075, .35), 'white', (0, s, 0), c=True, b=0)
        L = 3.4
        for s in sides():
            e, r = np.array([s*(gw/2+.35), 0, -.35*gh/(gw/2)]), np.array([0, 0, gh])
            y0, y1 = -.4, L
            q = [(e[0], y0, e[2]), (e[0], .5, e[2]), (0, y1-.6, gh), (0, y0, gh)] if s > 0 else [(e[0], .5, e[2]), (e[0], y0, e[2]), (0, y0, gh), (0, y1-.6, gh)]
            slope(np.array(q)+[0, 0, .1], 'concrete', rf)
            beam((s*(gw/2+.36), y0-.02, e[2]), (0, y0-.02, gh+.02), .2, .035, 'white', (0, -1, 0))
        caps((0, y0-.02, gh+.1), (0, L-.8, gh+.1), .12, 'concrete', rf, up=.05)
    # portico
    for s in sides():
        post(-.6+s*.85, -d/2-1.25, z-.15, 2.55, .16)
    box(2.3, 1.6, .16, (-.6, -d/2-.8, 0), 'brick#a87a5a', b=.01)
    box(2.2, .16, .2, (-.6, -d/2-1.25, z+2.4), 'white', b=.008)
    with at(-.6, -d/2, z+2.6):
        for s in sides():
            q = [(s*1.35, -1.55, -.05), (s*1.35, .1, -.05), (0, .1, .75), (0, -1.55, .75)]
            slope(q if s > 0 else [q[1], q[0], q[3], q[2]], 'concrete', rf, t=.07)
            beam((s*1.36, -1.57, -.1), (0, -1.57, .7), .14, .03, 'white', (0, -1, 0))
        extr([(-1.1, 0), (1.1, 0), (0, .66)], .06, (0, -1.3, 0), 'paint#efe9dc', b=0)
        caps((0, -1.58, .75), (0, .1, .75), .1, 'concrete', rf, up=.04)
    chimney(-4, 1.2, T+1.2, T+3.7, .9, .6, 'brick#b98a68')
    box(4.9, 4.0, .05, (3.55, -d/2-2.05, 0), 'concrete#b5b0a6', b=.01)
    for y in (-d/2-1.4, -d/2-2.75):
        box(4.88, .025, .05, (3.55, y, .003), 'concrete#7f7a72', b=0)
    path([(-.6, -d/2-1.95-i*.6, .6) for i in range(4)], 1.1)
    for x, r in ((-5.4, .5), (-4.4, .42), (-3.4, .45), (-2.4, .4)):
        shrub(r, (x, -d/2-.65, r*.4), n=170, flowers=14)
    for x in (1.1, 6.05):
        lantern(x if x < 3 else 5.88, -d/2, z+1.85, s=1.1)
    with at(-1.3, -d/2-1.0, .16):
        cup(.16, .3, .02, m='ceramic#3a4f5e', r2=.2)
        shrub(.24, (0, 0, .4), n=70, tint=('#2f5a34', '#6fa050'))


@asset('buildings', 'cottage-stone-thatched', HS, 'house village storybook home')
def _():
    thrifty()
    w, d, h, z = 7, 5, 2.5, .2
    oak = 'wood#6b4a2e'
    st = ('#b3a78f', '#a2967f', '#c2b69d', '#948a78', '#b8a27e')
    plinth(w, d, z, 'stone#8f8777', .08)
    A = win('wood#efe8d6', bars=(1, 2), sash=False, head=None, case=False, sill='stone#a2967f', lit='glow#ffcf7a*.45', curtain='paint#d8c8a0', box_='wood#6b4a2e')
    B = win('wood#efe8d6', bars=(1, 2), sash=False, head=None, case=False, sill='stone#a2967f', lit='glow#ffcf7a*.45', curtain='paint#d8c8a0')
    for i, k in around(w, d, z):
        ops = [(-2.3, .75, .9, 1.05, A), (0, .012, 1.0, 2.0, door_('wood#4f6b4a', frame=oak, planks_=True, knob='paint#35373b')), (2.3, .75, .9, 1.05, A)] if i == 0 else [(x, .75, .8, .95, B) for x in ((-2, 2) if i == 2 else (0,))]
        g = 0 if i % 2 == 0 else 2.75*k/d
        wall(k, h, ops, 'stone#a89c86', gab=g, t=.3)
        for x, zz, a, b, _ in ops:
            if zz > .1:
                box(a+.4, .14, .18, (x, -.02, zz+b-.012), oak, b=.02)
        # face stones, tightly packed in rough courses
        zz, st_ = .02, []
        while zz < h+g-.2:
            hh = rand(.16, .26)
            half = k/2 if zz+hh < h else (k/2)*max(0, 1-(zz+hh-h)/max(g, 1e-6))
            x = -half
            while x < half-.06:
                l = min(rand(.24, .56), half-x)
                xm = x+l/2
                if not any(abs(xm-ox) < oa/2+l/2+(.2 if ob_ < 1.5 and zz+hh > oz+ob_ and zz < oz+ob_+.17 else .015) and zz+hh > oz-.05 and zz < oz+ob_+(.17 if oz > .1 else .22) for ox, oz, oa, ob_, _ in ops):
                    st_.append((x+.009, x+l-.009, zz, zz+hh-.018, rand(.03, .06)))
                x += l
            zz += hh
        pillows(st_, 'stone', st)
    # thatch: thick rounded slopes with a scalloped ridge
    T, rh, ov, th = z+h, 2.75, .55, .3
    s_, c0 = 'straw', ('#a58a52', '#94794a', '#b39a62')
    W = w/2+.45
    N = 26
    for s in sides():
        L = math.hypot(d/2, rh)
        u = np.array([0, s*d/2, -rh])/L
        n = np.array([0, s*rh, d/2])/L
        rows = []
        prof = [(-.0, .0), (.0, th), *[q for i in range(10) for q in ((.04+i*.09, th+.045), (.046+i*.09, th))], (.94, th*.96), (1.0, th*.74), (1.015, th*.4), (.985, .02), (.9, -.02), (0, -.02)]
        for i in range(N+1):
            x = -W+2*W*i/N
            e = 1-.0*abs(i/N*2-1)**6
            k = 1+.02*math.sin(i*1.9)+.015*math.sin(i*4.1)
            o = -.05*(abs(i/N*2-1) > .97)
            lift = .28*math.exp(-((x-0)/.75)**2) if s < 0 else 0  # eyebrow over the door
            rows.append([np.array([x, 0, T+rh])+u*(L+ov)*a*k+n*(b+(o if b > .1 else 0)+lift*max(0, a-.45)/.55*(1 if b > -.5 else 0)) for a, b in prof])
        r_ = [np.array(r) for r in rows]
        loft(r_ if s > 0 else [r[::-1] for r in r_], s_+c0[0], soft=60, grain='y')
        # combed straw lying in layers down the slope
        Q, C = [], []
        for i in range(330):  # ragged straw ends hanging over each course
            c_ = i % 10
            x, a, ww = rand(-W+.04, W-.04), -.02+c_*.09+rand(-.012, .012), rand(.012, .035)
            lift = .28*math.exp(-(x/.75)**2) if s < 0 else 0
            f = lambda o, a_, b_: np.array([x+o, 0, T+rh])+u*(L+ov)*a_+n*(th+.027+b_+lift*max(0, a_-.45)/.55)
            l, k = rand(.065, .095), rand(-.012, .012)
            q = [f(-ww*s, a, .002), f(ww*s, a, .002), f(ww*s+k, a+l, .024), f(-ww*s+k, a+l, .024)]
            Q.append(q[::-1])
            C.append(lin(pick('#a58a52', '#ab9057', '#9f844d'))*rand(1.0, 1.12))
        quads(Q, s_, np.array(C)/detail.mean('fur'), 60, grain='y')
        # ragged eave fringe
        li = []
        for i in range(170):
            x = rand(-W, W)
            lift = .28*math.exp(-(x/.75)**2) if s < 0 else 0
            q = np.array([x, 0, T+rh])+u*(L+ov)*rand(.985, 1.005)+n*(rand(.02, th*.7)+lift)
            li.append([q, q+u*.06+[0, 0, -.02], q+u*.13+[0, 0, -.05]])
        strands(li, .05, s_, ('#8f7644', '#c2a868'))
        # ridge skirt with points and hazel rods
        k = 9
        pts = []
        for i in range(k):
            a, b = -W+2*W*i/k, -W+2*W*(i+1)/k
            pts += [(a, .62), ((a+b)/2, .9)]
        pts += [(W, .62), (W, .0), (-W, .0)]
        P = [np.array([x, 0, T+rh])+u*v+n*(th+.075) for x, v in pts]
        V = np.vstack([P, [p-n*.06 for p in P]])
        import mapbox_earcut as earcut
        p2 = np.array(pts)
        t = np.asarray(earcut.triangulate_float64(p2, np.array([len(p2)], np.uint32)), int).reshape(-1, 3)
        q = np.cross(V[t[:, 1]]-V[t[:, 0]], V[t[:, 2]]-V[t[:, 0]]) @ n < 0
        t[q] = t[q][:, ::-1]
        m_ = len(P)
        F = [tuple(x) for x in t]+[f for i in range(m_) for f in (((i, (i+1) % m_, m_+(i+1) % m_), (i, m_+(i+1) % m_, m_+i)))]
        pp = emit(V, F, 'straw#8f7644', soft=30, grain='y')
        for v in (.18, .42):
            tube([np.array([x, 0, T+rh])+u*v+n*(th+.087) for x in np.linspace(-W, W, 12)], .013, 'wood#5a4028', 5, 0)
        for i in range(k*2):
            a, b = -W+W*i/k, -W+W*(i+1)/k
            va, vb = (.18, .42) if i % 2 else (.42, .18)
            rod(np.array([a, 0, T+rh])+u*va+n*(th+.089), np.array([b, 0, T+rh])+u*vb+n*(th+.089), .009, 'wood#5a4028', seg=4)
    tube([(x, 0, T+rh+.33+.02*math.sin(x*5)) for x in np.linspace(-W-.02, W+.02, 16)], .17, 'straw#8f7644', 10, 0)
    # stone chimney
    with at(2.3, .5, 0):
        box(.85, .7, 1.75, (0, 0, T+1.7), 'stone#968c7a', b=.02)
        for i in range(8):
            for j, (px, py, r) in enumerate(((0, -.35, 0), (.425, 0, 90), (0, .35, 180), (-.425, 0, -90))):
                with at(px, py, T+1.95+i*.18, (0, 0, r)):
                    ww = .85 if j % 2 == 0 else .7
                    c = rand(-.12, .12)
                    pillows([(-ww/2-.02, c-.008, 0, .165, .04), (c+.008, ww/2+.02, 0, .165, .045)], 'stone', st)
        rbox(1.05, .9, .1, (0, 0, T+3.45), 'stone#8f8777', r=.03)
        lathe([(.14, 0), (.115, .05), (.1, .32), (.125, .36), (.1, .38), (.08, .3), (.08, .05)], (0, 0, T+3.54), 'stone#b9643f', 16)
    # flowers, climbing rose, path, lamp
    for x, r in ((-3.3, .36), (-2.5, .32), (-1.5, .34), (1.3, .33), (2.4, .32), (3.3, .38)):
        shrub(r, (x, -d/2-.5, r*.4), n=140, L=.09, flowers=17)
    P = np.array([(np.interp(t, [0, .45, 1], [-.95, -.85, .95])+rand(-.16, .16), -d/2-rand(.08, .25), np.interp(t, [0, .45, .7, 1], [.2, 2.2, 2.5, 2.25])+rand(-.14, .14)) for t in S.rng.random(420)])
    N = np.array([0, -1, .3])+S.rng.normal(0, .5, P.shape)
    leaves(P, N, .09, .06, ('#35582a', '#7fa84a'))
    leaves(np.repeat(P[:38]+[0, -.05, 0], 5, 0), np.repeat(N[:38], 5, 0), .05, .045, ('#e0607e', '#f4a8b8'), wide=.2)
    for i in range(7):
        rock(rand(.4, .6), rand(.32, .42), .07, (rand(-.14, .14)+(i % 2-.5)*.3, -d/2-.35-i*.32, 0), 'stone'+pick(*st), sub=2)
    lantern(1.2 if False else -.72, -d/2-.12, z+1.6)


@asset('buildings', 'manor-georgian', HS, 'house mansion estate home')
def _():
    thrifty()
    w, d, h, z = 15, 9, 3.0, .7
    m, lm = 'brick#a8644a', 'concrete#d6cfbf'
    plinth(w, d, z, 'stone#a8a194', .08)
    hs = (3.2, 3.0, 2.5)
    A = lambda f: win(bars=((2, 1), (2, 1), (2, 0))[f], head='lintel', curtain='paint#d8d2c4', case=False, sill=lm, trim=.06)
    zz = z
    for f, h in enumerate(hs):
        for i, k in around(w, d, zz):
            if i % 2 == 0:
                ops = row(7, w, .75, 1.0, (1.85, 1.7, 1.2)[f], A(f), (3,) if f == 0 else ())
                if f == 0:
                    ops.append((0, .012, 1.3, 2.75, door_('paint#22303a', transom=.45, knocker=True)))
            else:
                ops = row(2, k, .75, 1.0, (1.85, 1.7, 1.2)[f], A(f))
            wall(k, h, ops, m)
        zz += h
        if f < 2:
            box(w+.1, d+.1, .16, (0, 0, zz-.08), lm, b=.015)
    T = zz
    for sx in sides():
        for sy in sides():
            for i in range(21):
                a, b = (.5, .34) if i % 2 else (.34, .5)
                box(a, b, .37, (sx*(w/2-a/2+.035), sy*(d/2-b/2+.035), z+.02+i*.41), lm, b=0)
    # dentil cornice, parapet
    box(w+.2, d+.2, .16, (0, 0, T-.05), lm, b=.012)
    for i, k in around(w+.2, d+.2, T+.11):
        n = int(k/.42)
        for j in range(n):
            box(.13, .14, .1, (-k/2+k*(j+.5)/n, -.06, 0), lm, b=0)
    box(w+.62, d+.62, .1, (0, 0, T+.21), lm, b=.02)
    box(w+.76, d+.76, .08, (0, 0, T+.31), lm, b=.025)
    sl = ('#4a4f58', '#545a64', '#41454e')
    hipped(w, d, 2.6, T+.42, .22, 'concrete', sl, trim=lm, gut=None, cw=.32, ch=.28, lift=.025, ridge=('#7f858b',))
    for x in (-5.2, 5.2):
        chimney(x, .0, T+1.7, T+4.3, 1.3, .75, m, pots=4)
    # dormers
    for x in (-3.6, 0, 3.6):
        with at(x, -d/2+.95, T+.95):
            wall(1.1, 1.2, [(0, .1, .7, .95, win(bars=(1, 1), sash=True, trim=.06, sill='same', curtain=None))], 'white', gab=.42, t=.14)
            for s in sides():
                box(.06, 1.4, 1.2, (s*.5, .835, 0), 'paint#d8d4c8', b=0)
            for s in sides():
                q = [(s*.72, -.12, 1.08), (s*.72, 1.7, 1.08), (0, 1.7, 1.66), (0, -.12, 1.66)]
                slope(q if s > 0 else [q[1], q[0], q[3], q[2]], 'concrete', sl, t=.05, ch=.2, cw=.24, lift=.02)
            caps((0, -.14, 1.66), (0, 1.7, 1.66), .06, 'paint', ('#7f858b',), 1., up=.03)
    # portico
    with at(0, -d/2, 0):
        for i in range(4):
            box(5.4-i*.0, 2.5-.32*i, z/4, (0, -(2.5-.32*i)/2-.01, z*i/4+.004), 'stone#b5ae9f', b=.012)
        for x in (-1.95, -1.05, 1.05, 1.95):
            H = 5.3
            lathe([(.3, 0), (.3, .1), (.25, .13), (.27, .19), (.225, .25)], (x, -1.05, z), 'paint#efebe0', 24, sm=0)
            lathe([(.215, .25), (.215, H*.35), (.18, H-.35)], (x, -1.05, z), 'paint#efebe0', 40, soft=25, flute=(12, .035))
            lathe([(.18, H-.35), (.21, H-.32), (.19, H-.28), (.29, H-.16), (0, H-.16)], (x, -1.05, z), 'paint#efebe0', 24)
            box(.62, .62, .16, (x, -1.05, z+H-.16), 'paint#efebe0', b=.012)
            for s in sides():
                with at(x+s*.24, -1.36, z+H-.22):
                    scroll((0, 0), .11, .022, 'paint#efebe0', s=s, y=0)
        for x in (-1.95, 1.95):
            box(.4, .1, 5.3, (x, -.04, z), 'paint#efebe0', b=.01)
        E = z+5.3
        box(4.7, 1.5, .38, (0, -.75, E), 'paint#efebe0', b=.012)
        for j in range(20):
            box(.12, .1, .09, (-2.28+j*.24, -1.55, E+.3), 'paint#efebe0', b=0)
        box(5.1, 1.75, .1, (0, -.87, E+.38), 'paint#efebe0', b=.02)
        extr([(-2.4, 0), (2.4, 0), (0, 1.05)], .1, (0, -1.3, E+.48), 'paint#efebe0', b=0)
        for s in sides():
            beam((s*2.6, -1.5, E+.5), (0, -1.5, E+1.62), .16, .42, 'paint#efebe0', (0, -1, 0))
            q = [(s*2.68, -1.8, E+.52), (s*2.68, 0, E+.52), (0, 0, E+1.68), (0, -1.8, E+1.68)]
            slope(q if s > 0 else [q[1], q[0], q[3], q[2]], 'concrete', sl, t=.06, lift=.022)
        lathe([(.24, 0), (.24, .03), (.18, .05), (.18, .02), (0, .02)], (0, -1.36, E+.93), 'paint#efebe0', 28, rot=(90, 0, 0))
        for s in sides():
            tube([(s*2.3, -.4, z+.85), (s*2.3, -1.3, z+.85), (s*2.3, -2.35, .95)], .025, 'paint#25272b', 10, 0)
            for i in range(9):
                y = -.4-i*.24
                rod((s*2.3, y, z if y > -1.5 else z*.35), (s*2.3, y, z+.85 if y > -1.3 else z+.85-(-y-1.3)*.571), .013, 'paint#25272b', seg=6)
            lantern(s*.98, -.02, z+2.0, s=1.4)
    for i in range(4):
        for s in sides():
            shrub(.55, (s*(3.3+i*1.15), -d/2-.75, .3), (1.02, .75, .8), 135, .1, tint=('#23401f', '#5f8a3c'))
    for s in sides():  # clipped cones in stone urns
        with at(s*3.1, -d/2-2.3, 0):
            box(.6, .6, .35, m='stone#b5ae9f', b=.02)
            lathe([(.16, 0), (.12, .06), (.12, .1), (.3, .32), (.36, .46), (.33, .5), (.28, .47), (0, .45)], (0, 0, .35), 'stone#b5ae9f', 24, soft=30)
            P = np.array([((1-t)*.42*math.cos(a), (1-t)*.42*math.sin(a), .85+1.5*t) for t, a in zip(1-np.sqrt(S.rng.random(330)), S.rng.uniform(0, TAU, 330))])
            lathe([(0, 0), (.37, .02), (.0, 1.45)], (0, 0, .83), 'leaf#24401f', 14)
            leaves(P, P*[1, 1, 0]+[0, 0, .12], .1, .06, ('#2a4a22', '#6b9643'))
    path([(0, -d/2-2.85-i*.7, .7) for i in range(3)], 3.0, 'stone#bdb6a6')


@asset('buildings', 'haunted-house', HS+' survival-horror', 'house horror mansion halloween')
def _():
    thrifty()
    w, d, h, z = 8, 7, 3.2, .5
    c = ('wood', ('#5a5864', '#4f4d59', '#666370', '#54505a'))
    tr = 'wood#3a3744'
    lit = 'glow#e8c04a*.7'
    plinth(w, d, z, 'stone#4f4c52', .06)
    A = win(tr, bars=(1, 0), head='cap', lit=lit, curtain='paint#2a2730')
    D = win(tr, bars=(1, 0), head='cap', curtain='paint#2a2730', broken=True)
    for f in range(2):
        for i, k in around(w, d, z+f*h):
            if i == 0:
                ops = [(-.6 if not f else -.3, .012, 1.1, 2.3, door_('wood#2c2320', tr, panels=(2, 3)))] if not f else [(-.2, .8, .9, 1.65, D)]
                ops += [(1.5 if f else 1.3, .8, .9, 1.65, A), (3.0, .8, .9, 1.65, D if not f else A)]
            else:
                ops = [(x, .8, .9, 1.6, (A, D)[(j+f+i) % 2]) for j, x in enumerate((-1.8, 1.8))]
            wall(k, h, ops, None, clad=c, corner=tr if i % 2 == 0 else None)
        if f:
            box(w+.12, d+.12, .18, (0, 0, z+h-.09), tr, b=.01)
    T = z+2*h
    box(w+.3, d+.3, .2, (0, 0, T-.03), tr, b=.01)
    for i, k in around(w+.3, d+.3, T-.05):
        n = int(k/.85)
        for j in range(n+1):
            rextr([(0, .02), (-.05, 0), (-.08, .12), (-.24, .2), (-.26, .3), (0, .3)][::-1], .09, .008, (-k/2+.06+(k-.12)*j/n, 0, -.12), tr, 'yz', seg=1)
    box(w+.85, d+.85, .1, (0, 0, T+.16), tr, b=.015)
    sl = ('#2f2c38', '#393545', '#26232e', '#403c4a')
    # bell-curved mansard with iron cresting
    lv = [(w/2+.36, d/2+.36, T+.26), (w/2-.05, d/2-.05, T+.85), (w/2-.45, d/2-.45, T+2.7)]
    q = np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)])
    for (a0, b0, z0), (a1, b1, z1) in zip(lv, lv[1:]):
        P, R = q*[a0, b0], q*[a1, b1]
        for i in range(4):
            j = (i+1) % 4
            slope([(*P[i], z0), (*P[j], z0), (*R[j], z1), (*R[i], z1)], 'concrete', sl, cw=.24, ch=.21, lift=.04, wild=.035, v=.3, t=.06)
            caps((*P[i], z0), (*R[i], z1), .07, 'concrete', ('#2a2730',), .5, up=.02)
    a, b, zt = lv[2]
    box(2*a+.16, 2*b+.16, .12, (0, 0, zt-.04), tr, b=.015)
    for i, k in around(2*a, 2*b, zt+.08):
        n = int(k/.3)
        for j in range(n+1):
            x = -k/2+k*j/n
            rod((x, 0, 0), (x+rand(-.03, .03), rand(-.02, .02), rand(.36, .46)), .014, 'paint#25272b', .003, 5)
        box(k, .02, .02, (0, 0, .2), 'paint#25272b', b=0)
    for x in (.3, 2.3):
        with at(x, -d/2-.12, T+.5):
            wall(1.05, 1.35, [(0, .15, .65, 1.05, win(tr, bars=(1, 0), sill='same', trim=.06, lit=lit if x > 1 else None, curtain=None))], tr, gab=.75, t=.14)
            for s in sides():
                box(.06, 1.0, 1.3, (s*.46, .635, 0), tr, b=0)
            for s in sides():
                p = [(s*.75, -.16, 1.18), (s*.75, 1.0, 1.18), (0, 1.0, 2.2), (0, -.16, 2.2)]
                slope(p if s > 0 else [p[1], p[0], p[3], p[2]], 'concrete', sl, t=.05, ch=.2, cw=.22, lift=.03, wild=.02, v=.3)
            rod((0, -.14, 2.2), (0, -.14, 2.75), .02, 'paint#25272b', .004, 6)
    # corner tower
    with at(-3.4, -2.9, 0):
        tw = 2.4
        box(tw+.16, tw+.16, z, m='stone#4f4c52', b=.02)
        H = 9.3
        for i, k in around(tw, tw, z):
            k = tw if i % 2 == 0 else tw-.44
            ops = [(0, 1.0, .9, 1.7, A), (0, 4.1, .9, 1.7, D), (0, 7.0, .9, 1.7, A)] if i in (0, 3) else [(0, 7.0, .9, 1.7, A)]
            wall(k, H, ops, None, clad=c, corner=tr if i % 2 == 0 else None)
        for q_ in (3.4, 6.35):
            box(tw+.16, tw+.16, .16, (0, 0, z+q_-.08), tr, b=.01)
        Z = z+H
        box(tw+.3, tw+.3, .16, (0, 0, Z), tr, b=.01)
        box(tw+.7, tw+.7, .1, (0, 0, Z+.16), tr, b=.015)
        P = np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)])
        lv = [(1.62, Z+.26), (1.05, Z+.85), (.55, Z+2.4), (.03, Z+4.4)]
        for (r0, z0), (r1, z1) in zip(lv, lv[1:]):
            for i in range(4):
                j = (i+1) % 4
                slope([(*P[i]*r0, z0), (*P[j]*r0, z0), (*P[j]*r1, z1), (*P[i]*r1, z1)], 'concrete', sl, cw=.24, ch=.21, lift=.035, wild=.03, v=.3, t=.05)
                caps((*P[i]*r0, z0), (*P[i]*r1, z1), .06, 'concrete', ('#2a2730',), .5, up=.02)
        lathe([(.07, 0), (.03, .12), (.08, .22), (.03, .32), (.015, .5), (.012, 1.5), (0, 1.5)], (0, 0, Z+4.33), 'paint#25272b', 12)
        with at(0, 0, Z+5.35, (0, 0, 25)):
            box(1.1, .015, .02, (0, 0, .0), 'paint#25272b', b=0)
            extr([(.4, -.07), (.62, .01), (.4, .09)], .012, m='paint#25272b', b=0)
            extr(spline([(-.55, -.02), (-.4, .04), (-.3, .2), (-.42, .3), (-.3, .3), (-.18, .16), (-.05, .1), (.1, .2), (.12, .34), (.2, .22), (.16, .05), (0, 0), (-.3, -.02)], 3, True), .012, (0, 0, .02), 'paint#25272b', b=0)
    # sagging porch, crooked chimney, bare vines, boards and gravestones
    with at(1.45, 0, 0):
        porch(-2.5, 2.5, -d/2, 1.7, z, 2.45, tr, 'wood#5c5550', ('concrete', sl), gapx=-2.05+.0, gw=1.3, posts=4, rise=.4, gut='paint#25272b')
    with at(0, 0, 0, (0, 1.5, 0)):
        chimney(2.4, 1.4, T+1.6, T+4.4, .8, .7, 'brick#6b4a48', 1, 'stone#4f4c52')
    for k in range(5):
        x, zz = 3.75+rand(-.3, .1), 0.
        pts = [(x, -d/2-.08, 0)]
        for _ in range(9):
            x = min(3.9, x+rand(-.42, .28))
            zz += rand(.35, .75)
            pts.append((x, -d/2-rand(.05, .1), zz))
        tube(pts, [.035, .02, .005], 'wood#4a3f3a', 6, 2)
    for x, y, r, k in ((3.4, -6.0, 6, 1), (4.5, -5.6, -9, .85), (-5.2, -4.6, 5, .9)):
        with at(x, y, 0, (rand(-6, 2), r, rand(-12, 12)), k):
            out = np.vstack([[(-.3, 0), (.3, 0)], arc(.3, 0, 180, 10, 0, .62)])
            rextr(out, .14, .025, m='stone#76747a')
            text('RIP', .13, (0, -.07, .55), 'stone#3f3d42', t=.02)
            blob(.34, (0, 0, .0), 'soil', (1.3, .7, .3), sub=2)
    for i in range(5):
        rock(rand(.5, .7), rand(.35, .5), .07, (-.8+rand(-.15, .15)+.2, -d/2-2.9-i*.5, 0), 'stone#5c5960', sub=2)
    lantern(.55, -d/2-.02, z+1.8, lit='glow#ffb04a*.9', s=1.2)


@asset('buildings', 'modernist-house', HS, 'house villa contemporary glass home')
def _():
    thrifty()
    wp, wd, bk = 'plaster#f2f0ea', 'wood#8a5f3a', 'plastic#1d1f22'
    gl = 'glass#7d959c'
    box(14, 9, .3, m='concrete#b3afa6', b=.02)
    # lower wing: solid garage block and open glass living room
    for i, k in around(6, 7, .3, -3, .5):
        ops = [(1.8, .012, 1.15, 2.4, slab_door), (-1.2, 1.35, 2.6, .95, win(bk, bars=(0, 0), sash=False, case=False, sill=None, curtain=None))] if i == 0 else [(0, 1.2, 2.2, 1.1, win(bk, bars=(0, 0), sash=False, case=False, sill=None))] if i in (2, 3) else []
        wall(k, 3.0, ops, wp)
        if i in (0, 3):  # split-face stone on the two walls seen from the street
            st_, zz = [], .02
            while zz < 2.9:
                hh = min(rand(.1, .17), 2.96-zz)
                cut = sorted((o[0]-o[2]/2-.07, o[0]+o[2]/2+.07) for o in ops if zz+hh > o[1]-.07 and zz < o[1]+o[3]+.07)
                for x, e in zip([-k/2]+[c_[1] for c_ in cut], [c_[0] for c_ in cut]+[k/2]):
                    while x < e-.01:
                        l = rand(.35, .8)
                        l = e-x if e-x-l < .2 else l
                        st_.append((x+.005, x+l-.005, zz, zz+hh-.01, rand(.025, .06)))
                        x += l
                zz += hh
            pillows(st_, 'stone', ('#a9a49a', '#97928a', '#b8b1a4', '#8b877f', '#aba091'))
    box(6.4, 5.4, .03, (3.1, .15, .3), 'wood#b08a5c', b=0)  # timber floor
    box(6.4, .2, 3.0, (3.1, 2.9, .3), wp, b=0)
    glazing((.1, -2.5), (6.2, -2.5), .3, 3.0, 5, gl, bk)
    glazing((6.2, -2.5), (6.2, 2.8), .3, 3.0, 4, gl, bk)
    # furnished: sofa, rug, table, lamp, art, fireplace
    box(3.2, 2.2, .02, (3.2, -.3, .335), 'plaster#cbbfa6', b=.004)
    with at(3.2, .75, .33):
        rbox(2.3, .85, .28, (0, 0, .12), 'plaster#5b6a72', r=.08)
        rbox(2.3, .25, .5, (0, .34, .3), 'plaster#5b6a72', r=.08)
        for s in sides():
            rbox(.22, .85, .45, (s*1.12, 0, .12), 'plaster#5b6a72', r=.07)
            rbox(.42, .16, .4, (s*.7, .16, .42), 'plaster#d9a441', r=.07, rot=(-14, 0, s*8))
    rbox(1.2, .6, .06, (3.2, -.55, .66), 'wood#5a3a25', r=.02)
    for x in sides():
        for y in sides():
            rod((3.2+x*.5, -.55+y*.22, .34), (3.2+x*.45, -.55+y*.2, .68), .018, bk, seg=8)
    tube([(5.3, .9, .34), (5.3, .9, 1.9), (5.1, .75, 2.15), (4.8, .6, 2.05)], .018, bk, 10, 4)
    lathe([(.17, 0), (.05, .18), (0, .18)], (4.8, .6, 1.88), 'gold', 20)
    ball(.06, (4.8, .6, 1.88), 'glow#ffe0a0', seg=12)
    box(1.5, .05, 1.0, (3.2, 2.78, 1.6), 'gloss#c4553a', b=.004)
    box(.9, .012, .5, (3.35, 2.75, 1.8), 'gloss#e8c86a', b=0)
    # slabs
    box(13.2, 8.2, .32, (0, .3, 3.3), 'plaster#f6f4ee', b=.015)
    box(13.22, 8.22, .04, (0, .3, 3.44), 'silver#6b7076', b=0)
    # upper volume: vertical cedar battens and a full-width window
    for i, k in around(8.5, 6, 3.62, 1.6, 1.0):
        if i == 0:
            wall(k, 2.8, [(-.0, .3, 7.4, 2.2, lambda a, b: glazed(a, b, 6, gl, bk))], 'wood#5c3c22')
            ops = [(0, .3, 7.4, 2.2)]
        else:
            ops = [(0, 1.0, 1.6, 1.1)]
            wall(k, 2.8, [(*ops[0], win(bk, bars=(0, 0), sash=False, case=False, sill=None))], 'wood#5c3c22')
        n = int(k/.1)
        Q, C = [], []
        for j in range(n):
            x = -k/2+k*(j+.5)/n
            sp = [(0, 2.8)]
            for ox, oz, oa, ob_ in ops:
                if abs(x-ox) < oa/2+.04:
                    sp = [(0, oz-.02), (oz+ob_+.02, 2.8)]
            for z0, z1 in sp:
                a, b, y = x-.034, x+.034, -.045
                Q += [((a, y, z0), (b, y, z0), (b, y, z1), (a, y, z1)), ((a, 0, z0), (a, y, z0), (a, y, z1), (a, 0, z1)), ((b, y, z0), (b, 0, z0), (b, 0, z1), (b, y, z1))]
                C += [j]*3
        T = tones(n, '#8a5f3a', '#9a6c44', '#7d5533', v=.1)
        quads(Q, 'wood', T[np.array(C)], grain='z')
    box(9.5, 7.2, .26, (1.6, .75, 6.42), 'plaster#f6f4ee', b=.015)
    box(9.1, 6.8, .05, (1.6, .75, 6.66), 'concrete#8f8c86', b=0)
    for x in (-.8, .6, 2.0):  # solar panels
        with at(x, 1.2, 6.85, (18, 0, 0)):
            box(1.3, 2.0, .04, (0, 0, 0), 'silver#a9aeb4', b=.004)
            box(1.24, 1.94, .04, (0, 0, .005), 'gloss#14243f', b=0)
            for k in range(1, 4):
                box(1.24, .012, .038, (0, -.97+k*.485, .01), 'silver#a9aeb4', b=0)
        for s in sides():
            rod((x+s*.5, 2.0, 6.7), (x+s*.5, 2.0, 7.1), .02, 'silver#a9aeb4', seg=6)
    # roof terrace with glass balustrade, decking and loungers
    n = 24
    for i in range(n):
        box(3.75/n-.012, 5.2, .04, (-6.45+3.75*(i+.5)/n, -.9, 3.62), 'wood#a8845a', b=.004)
    for a, b in (((-6.5, -3.6), (-2.75, -3.6)), ((-6.5, -3.6), (-6.5, 1.7))):
        a, b = np.array(a), np.array(b)
        L = np.linalg.norm(b-a)
        k = round(L/1.25)
        for i in range(k):
            p, q = a+(b-a)*(i+.02)/k, a+(b-a)*(i+.98)/k
            quads([((*p, 3.72), (*q, 3.72), (*q, 4.62), (*p, 4.62))], gl)
        for i in range(k+1):
            p = a+(b-a)*i/k
            box(.045, .045, 1.02, (*p, 3.62), 'silver#a9aeb4', b=.004)
        beam((*a, 4.66), (*b, 4.66), .06, .035, 'silver#a9aeb4')
    for x in (-5.6, -4.3):
        with at(x, -1.6, 3.66):
            rbox(.65, 1.3, .08, (0, -.2, .26), 'plaster#efe9dc', r=.03)
            rbox(.65, .75, .08, (0, .72, .43), 'plaster#efe9dc', r=.03, rot=(38, 0, 0), c=True)
            box(.6, 1.9, .05, (0, .05, .2), 'wood#8a6a48', b=.006)
            for s in sides():
                for y in (-.75, .85):
                    box(.05, .05, .2, (s*.26, y, 0), 'wood#8a6a48', b=0)
    # pool with coping, steps, deck
    with at(4.6, -5.9, 0):
        extr([(-2.4, -1.4), (2.4, -1.4), (2.4, 1.4), (-2.4, 1.4)], .16, m='concrete#d8d4ca', plane='xy', b=.015, holes=[[(-2.05, -1.05), (2.05, -1.05), (2.05, 1.05), (-2.05, 1.05)]])
        quads([((-2.1, -1.1, .02), (2.1, -1.1, .02), (2.1, 1.1, .02), (-2.1, 1.1, .02))], 'gloss#2f8fa8')
        sheet(lambda u, v: (-2.06+4.12*u, -1.06+2.12*v, .115+.006*math.sin(u*31+v*9)+.005*math.sin(v*23-u*11)), 30, 16, 'liquid#3fa8c8', 0)
        for s in sides():
            tube([(1.5+s*.2, 1.25, .16), (1.5+s*.2, 1.22, .62), (1.5+s*.2, .95, .68), (1.5+s*.2, .9, .1)], .02, 'chrome', 10, 5)
    for i in range(4):
        box(1.7, .55, .1, (-1.2, -4.85-i*.72, .0), 'concrete#c2beb4', b=.012)
    box(1.7, .5, .15, (-1.2, -3.75+.95-.45, 0), 'concrete#c2beb4', b=0) if False else None
    # planting
    for x in (-5.6, -4.6, -3.6):
        shrub(.42, (x, -4.0, .3), (1.1, .8, .9), 170, .13, tint=('#2f4f34', '#8fb070'))
    for x, y in ((-6.3, -4.4), (-2.7, -4.3)):
        tuft(46, .95, .022, .12, at_=(x, y, 0), tint=('#5a6b34', '#d2c07a'))
    box(4.4, .12, .32, (-4.4, -4.75, 0), 'silver#6b4a36', b=.008)


def slab_door(w, h):
    box(w, .08, h, (0, .08, 0), 'walnut', b=.004)
    quads([((-w/2, .3, 0), (w/2, .3, 0), (w/2, .3, h), (-w/2, .3, h))], ROOM)
    for i in range(1, 7):
        box(w-.04, .006, .012, (0, .038, h*i/7), 'silver#a9aeb4', b=0)
    rod((w/2-.12, .0, .5), (w/2-.12, .0, 1.9), .018, 'silver#c9ccd0', seg=12)
    for z in (.6, 1.8):
        rod((w/2-.12, 0, z), (w/2-.12, .05, z), .01, 'silver#c9ccd0', seg=8)
    for s in sides():
        box(.06, .14, h+.05, (s*(w/2+.02), .04, 0), 'plastic#1d1f22', b=0)
    box(w+.1, .14, .06, (0, .04, h), 'plastic#1d1f22', b=0)


def glazed(w, h, n, gl, bk):
    """Fixed window wall inside an opening, with a dim room and pale curtains."""
    for z in (0, h-.07):
        box(w, .14, .07, (0, .08, z), bk, b=0)
    for i in range(n+1):
        box(.06, .13, h-.14, (-w/2+.03+(w-.06)*i/n, .08, .07), bk, b=0)
    quads([((-w/2, .08, .05), (w/2, .08, .05), (w/2, .08, h-.05), (-w/2, .08, h-.05))], gl)
    quads([((-w/2, 2.4, 0), (w/2, 2.4, 0), (w/2, 2.4, h), (-w/2, 2.4, h))], 'paint#b8ab96')
    quads([((-w/2, .2, 0), (w/2, .2, 0), (w/2, 2.4, 0), (-w/2, 2.4, 0)), ((-w/2, 2.4, h), (w/2, 2.4, h), (w/2, .2, h), (-w/2, .2, h))], 'wood#8a6a48')
    quads([((-w/2, .2, 0), (-w/2, 2.4, 0), (-w/2, 2.4, h), (-w/2, .2, h)), ((w/2, 2.4, 0), (w/2, .2, 0), (w/2, .2, h), (w/2, 2.4, h))], 'paint#b8ab96')
    for x0, x1 in ((-w/2+.05, -w/2+1.3), (w/2-1.3, w/2-.05)):
        sheet(lambda u, v: (x0+(x1-x0)*u, .35+.05*math.sin(u*38), .02+(h-.06)*v), 36, 1, 'paint#ece7dc', .004, soft=80)
    rbox(1.9, 1.6, .35, (.6, 1.5, .1), 'plaster#d8d2c6', r=.1)
    rbox(1.9, .12, .9, (.6, 2.28, .1), 'wood#5a3a25', r=.03)
    for s in sides():
        rbox(.7, .42, .16, (.6+s*.45, 1.95, .43), 'paint#f2efe8', r=.07)


def glazing(a, b, z, h, n, gl, bk):
    """Full-height glass wall between two plan points."""
    a, b = np.array(a, float), np.array(b, float)
    for i in range(n):
        p, q = a+(b-a)*i/n, a+(b-a)*(i+1)/n
        quads([((*p, z+.05), (*q, z+.05), (*q, z+h-.05), (*p, z+h-.05))], gl)
    for i in range(n+1):
        p = a+(b-a)*i/n
        if i or a[1] == b[1]:
            box(.07, .07, h, (*p, z), bk, b=0)
    for k in (.0, h-.08):
        beam((*a, z+k+.04), (*b, z+k+.04), .064, .08, bk)


@asset('buildings', 'log-cabin-forest', HS+' survival-crafting', 'house woods rustic')
def _():
    thrifty()
    w, d, z = 6.4, 5, .4
    fs = ('#7d776c', '#8f887b', '#6c675f', '#9a8f7c')
    for i, k in around(w+.1, d+.1):  # fieldstone footing
        k += .44 if i % 2 else 0
        st_, zz = [], 0
        box(k-.02, .1, .39, (0, .03, .006), 'stone#5c574f', b=0)
        for hh in (.15, .13, .14):
            x = -k/2-.06
            while x < k/2:
                l = min(rand(.2, .46), k/2+.06-x)
                st_.append((x+.006, x+l-.006, zz, zz+hh-.01, rand(.05, .11)))
                x += l
            zz += hh
        pillows(st_, 'stone', fs, .2)
    R, st = .135, .24
    N = 11
    lg = ('#8a5f3a', '#7d5533', '#976b44', '#84593a')

    def log(x0, x1, y, zz, ax, r=R):
        """One log along x (or y) with a slightly wandering, tapering round and pale sawn ends."""
        n = max(2, int((x1-x0)/1.1))
        t = np.linspace(x0, x1, n+1)
        a = rand(0, 9)
        c = lin(pick(*lg))*rand(.88, 1.1)
        f = lambda q, o: (q, y+o, zz+.004*math.sin(q*5+a)) if ax == 'x' else (y+o, q, zz+.004*math.sin(q*5+a))
        tube([f(q, .006*math.sin(q*3+a)) for q in t], [r*(1+.03*math.sin(q*2.3+a)) for q in t], 'wood', 9, 0).mat = 'wood'+pick(*lg)
        for q, s in ((x0, -1), (x1, 1)):
            rt = (0, s*90, 0) if ax == 'x' else (-s*90, 0, 0)
            with at(*f(q, .006*math.sin(q*3+a)), rot=rt):
                lathe([(r*.94, -.002), (r*.9, .008), (0, .01)], m='wood#cda674', seg=9)
    ops_f = [(-1.95, .95, .95, .95), (0, -.1, 1.0, 2.05), (1.95, .95, .95, .95)]
    ops_s = [(0, .95, .95, .95)]
    for k in range(N):
        zz = z+.1+k*st
        for s in sides():
            for ax, half, off, zq, ops in (('x', w/2+.3, s*d/2, zz, ops_f if s < 0 else ops_s), ('y', d/2+.3, s*w/2, zz+st/2, ops_s if s > 0 else [])):
                half = half-.32 if ax == 'y' and k > N-3 else half
                half += .012*(-1)**k  # neighbouring sawn ends never share a plane
                iv = [(-half, half)]
                for ox, oz, oa, ob_ in ops:
                    if z+oz-.1 < zq < z+oz+ob_+.1:
                        iv = [q for l, r in iv for q in ((l, min(r, ox-oa/2)), (max(l, ox+oa/2), r)) if q[1]-q[0] > .05]
                for l, r in iv:
                    log(l, r, off, zq, ax)
    H = z+N*st+.12
    # chinking behind the logs, with the openings cut
    for i, k in around(w-.06, d-.06, z-.1):
        ops = [(x*(1 if i == 0 else 1), max(.012, oz+.1), oa, ob_-(.1 if oz < 0 else 0)) for x, oz, oa, ob_ in (ops_f if i == 0 else ops_s if i in (1, 2) else [])]
        draw = {0: None}
        A = win('wood#5a3a22', bars=(1, 1), sash=False, case=True, trim=.1, lit='glow#ffcf7a*.5', curtain='paint#9a3a30', sill='same')
        wall(k, N*st+.2, [(*o, door_('wood#5a3a22', 'wood#5a3a22', planks_=True, knob='paint#35373b') if o[1] < .1 else shifted(A, -.11)) for o in ops], 'stone#b5a88e', t=.14)
    # purlins, rafters, shake roof with moss
    rh, ov = 2.3, .65
    for y, zz in ((0, H+rh-.22), (-d/4, H+rh/2-.24), (d/4, H+rh/2-.24), (-d/2, H-.17), (d/2, H-.17)):
        log(-w/2-.5, w/2+.5, y, zz-.05, 'x', .11)
    for s in sides():
        with at(s*(w/2-.02), 0, H-.1, (0, 0, s*90)):
            k = d/2
            n = 9
            for i in range(n):
                zz = .1+i*st
                hw = k*(1-(zz+.12)/rh)
                if hw > .2:
                    log(-hw, hw, 0, zz, 'x', .125)
    sk = ('#5a4a3a', '#6b5845', '#4d4034', '#75634f')
    pitched(w, d, rh, H, ov, 'wood', sk, trim='wood#5a3f28', gut=None, down=False, cw=.2, ch=.3, lift=.045, wild=.05, v=.25)
    for i in range(4):  # moss cushions
        y = -rand(.5, 2.7)
        moss(rand(.16, .34), (rand(-3.4, 3.4), y, H+rh*(1+y/(d/2))+.1), (1.4, 1, .16))
    # fieldstone chimney
    with at(-w/2-.55, .6, 0):
        box(.74, 1.08, 2.4, m='stone#5c574f', b=0)
        box(.42, .62, 4.3, (0, 0, 2.3), 'stone#5c574f', b=0)
        zz = 0
        while zz < 6.55:
            hh = rand(.17, .25)
            g = 1 if zz < 2.2 else max(.62, 1-(zz-2.2)*.5)
            for i, k in around(.82*g, 1.16*g, zz):
                k += .44
                n = max(2, round(k/rand(.32, .5)))
                c = np.linspace(-k/2-.03, k/2+.03, n+1)
                c[1:-1] += S.rng.uniform(-.05, .05, n-1)
                pillows([(a_+.006, b_-.006, 0, hh-.012, rand(.05, .1)) for a_, b_ in zip(c, c[1:])], 'stone', fs, .2)
            zz += hh
        rbox(.85, 1.05, .1, (0, 0, 6.6), 'stone#6c675f', r=.03)
        cyl(.13, .35, (0, 0, 6.68), 'paint#35373b', seg=16)
    # porch step, wood pile, axe in a stump, lantern, antlers
    for i, (l, hh) in enumerate(((1.9, .34), (1.6, .17))):
        box(l, .42, .08, (0, -d/2-.45-.4*i, hh-.08), 'wood#7d5c3c', b=.012)
        for s in sides():
            box(.14, .36, hh-.08, (s*l*.38, -d/2-.45-.4*i, 0), 'wood#5a3f28', b=.01)
    for i in range(6):
        for j in range(9):
            r = rand(.075, .1)
            with at(w/2+.55+rand(-.03, .03), -1.6+j*.2+(i % 2)*.1, .12+i*.165):
                cyl(r, .55, m='wood#4f3d2e', axis='x', seg=9, b=0)
                cyl(r*.86, .565, m='wood#cda674', axis='x', seg=9, b=0)
    for y in (-1.78, .18):
        rod((w/2+.55, y, 0), (w/2+.55, y+.0, 1.25), .035, 'wood#5a3f28', seg=8)
    with at(2.6, -d/2-1.7, 0):
        lathe([(.36, 0), (.29, .08), (.26, .3), (.265, .46), (.25, .48)], m='wood#4f3d2e', seg=20, soft=50)
        lathe([(.252, .475), (.24, .49), (0, .492)], m='wood#cda674', seg=20)
        for k in (.08, .14, .2):
            torus(k, .003, (0, 0, .492), 'wood#a07848', seg=18, seg2=4)
        with at(.02, 0, .56, (0, 34, 20)):
            extr([(-.02, -.11), (.02, -.13), (.05, .04), (.03, .07), (-.03, .07), (-.05, .04)], .03, m='paint#35373b', b=.006)
            tube([(0, 0, .04), (.0, 0, .3), (.02, 0, .72)], [.016, .018, .021], 'wood#a8845a', 8, 4)
    lantern(.75, -d/2-.16, z+1.75, s=1.15)
    with at(0, -d/2-.17, z+2.12):
        for s in sides():
            b_ = spline([(0, 0, 0), (s*.2, -.08, .06), (s*.38, -.1, .24), (s*.4, -.06, .46)], 5)
            tube(b_, [.026, .018, .004], 'paint#d8ccb0', 8, 0)
            for i, l in ((6, .14), (11, .16)):
                rod(b_[i], b_[i]+[-s*.02, -.05, l], .014, 'paint#d8ccb0', .002, 6)
        rextr(roundpoly([(-.1, -.14), (.1, -.14), (.12, .06), (-.12, .06)], .03), .04, .01, (0, .05, 0), 'wood#5a3a22')
    for x, r in ((-2.9, .38), (-1.6, .32)):
        shrub(r, (x, -d/2-.75, r*.35), n=150, tint=('#2c4a26', '#6f9440'))
    for i in range(5):
        rock(rand(.5, .7), rand(.35, .45), .07, (rand(-.15, .15), -d/2-1.5-i*.45, 0), 'stone#857f73', sub=2)


def shifted(draw, y):
    def go(w, h):
        with at(0, y, 0):
            draw(w, h)
    return go
