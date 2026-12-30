"""Shared sub-assemblies for the genre kits, built on forge."""
from forge import *  # noqa: F401,F403
from forge import S


def blade(pts, t, m='steel', at_=(0, 0, 0), rot=(0, 0, 0), curve=0.):
    """Diamond-section blade from (half width, z) stations, bending toward +X by curve times height squared."""
    H = pts[-1][1]
    R = []
    for w, z in pts:
        w = max(w, 1e-4)
        o, k = curve*(z/H)**2, t/2*min(1, w/pts[0][0]*1.3)
        R.append([(o-w, 0, z), (o, -k, z), (o+w, 0, z), (o, k, z)])
    return loft(R, m, at_, rot, soft=12)


def grip(r, h, at_=(0, 0, 0), m='leather', turns=9, rot=(0, 0, 0)):
    pr = [(0, 0)]
    for i in range(turns):
        pr += [(r*.88, h*i/turns), (r*(1.06+.08*math.sin(math.pi*i/turns)), h*(i+.5)/turns)]
    return lathe(pr+[(r*.88, h), (0, h)], at_, m, 12, rot)


def wheel(r, w, at_=(0, 0, 0), rim='steel', spokes=5, tyre='tyre', hub=.6, lugs=0, side=1):
    """Road wheel turning about X. hub is the rim radius over the tyre radius; side faces the spokes out."""
    x, y, z = at_
    R = r*hub
    with at(x, y, z):
        lathe([(R, -w*.42), (r*.9, -w*.5), (r*.98, -w*.38), (r, -w*.2), (r, -w*.06), (r*.975, -w*.05), (r*.975, w*.05), (r, w*.06),
               (r, w*.2), (r*.98, w*.38), (r*.9, w*.5), (R, w*.42), (R*.96, 0), (R, -w*.42)], m=tyre, seg=28, axis='x')
        for i in ring(lugs, r, axis='x'):
            for s in sides():
                box(w*.42, r*.17, r*.09, (s*w*.24, s*r*.06, 0), tyre, (0, 0, s*18), c=True, b=0)
        lathe([(R*.9, -w*.4), (R*1.0, -w*.44), (R*1.0, w*.44), (R*.9, w*.4), (R*.84, 0), (R*.9, -w*.4)], m=rim, seg=24, axis='x')
        cyl(R*.24, w*.5, (side*w*.12, 0, 0), rim, axis='x', seg=16)
        for i in ring(spokes, 0, axis='x'):
            box(w*.14, R*.2, R*.8, (side*w*.24, 0, R*.1), rim, taper=(1, .7))
        if not spokes:
            cyl(R*.93, w*.2, (side*w*.16, 0, 0), rim, axis='x', seg=28)
            for i in ring(6, R*.45, axis='x'):
                ball(R*.07, (side*w*.27, 0, 0), 'darksteel', seg=8, rows=5)


def cartwheel(r, w, at_=(0, 0, 0), m='oak', spokes=8, tyre='iron'):
    x, y, z = at_
    with at(x, y, z):
        pipe(r*.95, r*.78, w, m=m, axis='x', seg=32)
        pipe(r, r*.945, w*.9, m=tyre, axis='x', seg=32)
        cyl(r*.17, w*2, m=m, axis='x', seg=14, b=w*.2)
        cyl(r*.09, w*2.3, m=tyre, axis='x', seg=10)
        for i in ring(spokes, 0, axis='x'):
            tube([(0, 0, r*.1), (0, 0, r*.82)], [r*.05, r*.04], m, 8, 0)


def legs(w, d, h, t, m='oak', taper=.75, z=0, splay=0):
    for x in sides():
        for y in sides():
            box(t*taper, t*taper, h, (x*(w/2-t/2+splay), y*(d/2-t/2+splay), z), m, taper=1/taper,
                rot=(math.degrees(math.atan(y*splay/h)), -math.degrees(math.atan(x*splay/h)), 0))


def planks(w, d, t, n, at_=(0, 0, 0), m='oak', gap=.006, along='x', wob=.0):
    """Boards side by side filling w by d, top face at z + t."""
    x, y, z = at_
    span = d if along == 'x' else w
    p = span/n
    for i in range(n):
        o = -span/2+p*(i+.5)
        tt = t*(1-rand(0, wob))
        if along == 'x':
            box(w*(1-rand(0, wob)), p-gap, tt, (x, y+o, z), m, grain='x')
        else:
            box(p-gap, d*(1-rand(0, wob)), tt, (x+o, y, z), m, grain='y')


def studs(pts, r, m='iron', rot=(0, 0, 0)):
    for p in pts:
        ball(r, p, m, rot=rot, seg=8, rows=6, lo=-5)


def rope(pts, r, m='rope', sm=5, closed=False, twist=True):
    return tube(pts, r, m, 7, sm, closed)


def chain(a, b, link=.05, r=.008, m='iron', sag=0.):
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(2, int(np.linalg.norm(b-a)/(link*.72)))
    for i in range(n):
        t = (i+.5)/n
        p = a+(b-a)*t-np.array([0, 0, sag*4*t*(1-t)])
        q = a+(b-a)*(t+.01)-np.array([0, 0, sag*4*(t+.01)*(.99-t)])
        d = (q-p)/np.linalg.norm(q-p)
        u = np.cross(d, (0, 1, 0)) if i % 2 else np.array([0, 1., 0])
        u -= d*(u @ d)
        u /= np.linalg.norm(u)
        k = np.arange(10)*TAU/10
        tube(p+np.cos(k)[:, None]*d*link*.5+np.sin(k)[:, None]*u*link*.3, r, m, 5, 0, True)


def branches(h, r, levels=2, n=5, lean=.05, spread=50, m='bark', at_=(0, 0, 0), start=.4, ratio=.55, gnarl=.06, up=.3):
    """Grow a trunk and limbs. Returns tip positions and directions."""
    tips = []

    def grow(p, d, L, rad, lv):
        pts = [np.asarray(p, float)]
        k = 6 if lv == 0 else 4
        for i in range(k):
            d = d+S.rng.normal(0, gnarl*(1+lv), 3)+np.array([0, 0, up*.12*lv])
            d /= np.linalg.norm(d)
            pts.append(pts[-1]+d*L/k)
        rr = [rad*1.35, rad]+[rad*(1-.68*(i+1)/k) for i in range(1, k)] if lv == 0 else [rad*(1-.7*i/k) for i in range(k+1)]
        tube(pts, rr, m, (12, 7, 5)[min(lv, 2)], 3 if lv == 0 else 2)
        if lv == levels:
            tips.append((pts[-1], d))
            return
        q = np.array(pts)
        for i in range(n if lv == 0 else max(2, n-2)):
            f = start+(1-start)*(i+.8)/(n if lv == 0 else max(2, n-2)) if lv == 0 else .45+.55*(i+1)/max(2, n-2)
            f = min(f, 1)
            c = np.array([np.interp(f*k, range(k+1), q[:, j]) for j in range(3)])
            a = i*2.4+rand(-.4, .4)+lv
            s = math.radians(spread*(1.15-.5*f if lv == 0 else 1))
            u = np.cross(d, (.3, .8, .1))
            u /= np.linalg.norm(u)
            v = np.cross(d, u)
            nd = d*math.cos(s)+(u*math.cos(a)+v*math.sin(a))*math.sin(s)
            grow(c, nd, L*ratio*(1.25-.6*f if lv == 0 else rand(.8, 1.1)), rad*(1-.68*f)*.62, lv+1)
        tips.append((pts[-1], d))
    with at(*at_):
        grow((0, 0, 0), np.array([lean, 0, 1.]), h, r, 0)
    return tips


def cards(C, U, N, L, W, m, tint, bend=.25, at_=(0, 0, 0), smooth=None):
    """Curved cut-out pictures: each grows from C along U, faces N, is L long and W wide. smooth overrides the shading normals."""
    C, U, N = (np.asarray(a, float) for a in (C, U, N))
    n = len(C)
    U = U/np.linalg.norm(U, axis=1)[:, None]
    N = N-(N*U).sum(1)[:, None]*U
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    R = np.cross(U, N)
    L, W = np.broadcast_to(L, n)[:, None], np.broadcast_to(W, n)[:, None]
    V, T, Q = [], [], []
    for v in (0, .5, 1):
        for u in (-.5, 0, .5):
            V.append(C+U*L*v*(1-.12*bend*v)+R*W*u-N*L*bend*v*v-N*W*.18*abs(u)*2)
            T.append(np.tile([u+.5, 1-v], (n, 1)))
            Q.append(N+U*bend*v+R*u*.5)
    k = np.arange(n)[:, None]*9
    F = np.vstack([k+np.array([i, i+1, i+4])+0 for i in (0, 1, 3, 4)]+[k+np.array([i, i+4, i+3]) for i in (0, 1, 3, 4)])
    st = lambda a: np.stack(a, 1).reshape(n*9, -1)
    nrm = st(Q) if smooth is None else np.repeat(np.asarray(smooth, float), 9, 0)*.75+st(Q)*.25
    return emit(st(V), F, m, at_, tint=np.repeat(tint, 9, 0), uv=st(T), nrm=nrm)


def foliage(tips, size, count, L, w, m='leaf', at_=(0, 0, 0), tint=None, flat=.8, fold=.3, droop=.4, quad=False):
    """Fill lumps around the tips with leafy twigs facing outward. count, L and w speak of single leaves."""
    lo, hi = (lin(c) for c in (tint or ('#3f7a2e', '#8cc152')))
    P = np.array([p for p, _ in tips], float)
    thin = w/L < .34
    k = min(max(L*(2.5 if not thin else 2.2), size*.36), size*1.1)
    n = max(5, round(min(max(count*.7, 14), 11*(size/k)**2)*(1.7 if thin else 1)))
    o = S.rng.normal(size=(len(P)*n, 3))
    o /= np.linalg.norm(o, axis=1)[:, None]
    deep = S.rng.uniform(0, 1, len(o))**.6
    c = np.repeat(P, n, 0)+o*(size*(.18+.62*deep))[:, None]*[1, 1, flat]
    # twigs reach outward and lift a little; shading follows the whole crown, not the single card
    u = o*.8+S.rng.normal(0, .42, o.shape)+[0, 0, .15-.25*droop]
    mid = P.mean(0)
    out = c-mid
    out = out/np.maximum(np.linalg.norm(out, axis=1), 1e-9)[:, None]*(.7 if len(P) > 1 else 0)+o*.6+[0, 0, .35]
    nor = out+S.rng.normal(0, .24, o.shape)
    t = np.clip(.42+.36*o[:, 2]+.25*(deep-.5)+S.rng.uniform(-.2, .2, len(o)), 0, 1)
    col = (lo+(hi-lo)*t[:, None])*(.55+.45*deep)[:, None]*S.rng.uniform(.88, 1.1, (len(o), 1))
    s = k*S.rng.uniform(.8, 1.2, len(o))
    kind = ('needles' if thin else 'spray')+(m[m.index('#'):] if '#' in m else '#ffffff')
    return cards(c, u, nor, s, s*.95, kind, np.clip(col, 0, 1), droop*.7, at_, out)


def tuft(n, h, w, spread, m='leaf', at_=(0, 0, 0), lean=.5, tint=('#3c6b2a', '#9ac25a'), seg=3, r0=0.):
    """Grass-like blades from one root."""
    V, F, C = [], [], []
    a_, b_ = lin(tint[0]), lin(tint[1])
    for i in range(n):
        a = rand(0, TAU)
        d = np.array([math.cos(a), math.sin(a), 0])
        s = np.array([-d[1], d[0], 0])
        o = d*(r0+rand(0, spread))
        H, le = h*rand(.6, 1.1), lean*rand(.3, 1.2)
        k = len(V)
        for j in range(seg+1):
            t = j/seg
            c = o+d*H*le*t*t+np.array([0, 0, H*t*(1-.25*le*t)])
            ww = w*(1-t**1.6)*.5+w*.03
            V += [c-s*ww, c+s*ww]
            C += [a_+(b_-a_)*t]*2
            if j:
                q = k+2*j
                F += [(q-2, q-1, q+1), (q-2, q+1, q)]
    return emit(V, F, m, at_, soft=60, tint=np.array(C))


def stones(n, R, size, m='stone', at_=(0, 0, 0), flat=.7):
    """A ring of field stones."""
    with at(*at_):
        for i in ring(n, R):
            k = rand(.8, 1.2)
            rock(size*k, size*1.15, size*flat*k, (rand(-.1, .1)*size, 0, 0), m, (0, 0, rand(0, 90)), sub=2)


def flame(h, r, at_=(0, 0, 0), n=5):
    """Fire: crossed, curling flame pictures round a common root."""
    k = max(3, min(n+1, 7))
    C, U, N, L = [], [], [], []
    for i in range(k):
        a = i*math.pi/3+rand(-.2, .2)
        e = 0 if i < 3 else 1
        d = np.array([math.cos(i*2.4), math.sin(i*2.4), 0])
        C.append(d*r*.55*e-[0, 0, h*.03])
        U.append([d[0]*.13*e+rand(-.05, .05), d[1]*.13*e+rand(-.05, .05), 1])
        N.append([math.cos(a), math.sin(a), 0])
        L.append(h*(rand(1.0, 1.12) if i == 0 else rand(.82, 1.0) if not e else rand(.5, .72)))
    L = np.array(L)
    return cards(C, U, N, L, np.maximum(L*.62, r*2.3), 'fire', np.ones((k, 3)), .08, at_)


def rail(pts, r, posts, h, m='steel'):
    """Handrail following pts at height h with straight posts."""
    P = np.asarray(pts, float)
    tube(P+[0, 0, h], r, m, 8, 0)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    for t in np.linspace(0, s[-1], posts):
        q = [np.interp(t, s, P[:, i]) for i in range(3)]
        rod(q, (q[0], q[1], q[2]+h), r*.8, m, seg=8)


def window(w, h, at_=(0, 0, 0), rot=(0, 0, 0), frame='white', pane='glass#27323b', bars=(1, 1), t=.06, sill=True, lit=None):
    """Framed window on a wall facing -Y. at_ is the middle of its base on the wall surface."""
    with at(*at_, rot=rot):
        f = min(w, h)*.09
        for s in sides():
            box(f, t, h, (s*(w/2-f/2), 0, 0), frame)
        for z in (0, h-f):
            box(w-2*f+.002, t*.96, f, (0, 0, z), frame)
        box(w-f, t*.3, h-f, (0, t*.1, f/2), lit or 'gloss#2c3e4a')
        for i in range(bars[0]):
            box(f*.5, t*.7, h-2*f, (-w/2+w*(i+1)/(bars[0]+1), 0, f), frame)
        for i in range(bars[1]):
            box(w-2*f, t*.6, f*.5, (0, 0, h*(i+1)/(bars[1]+1)-f*.25), frame)
        if sill:
            box(w+f*2, t*2, f*.8, (0, -t*.4, -f*.8), frame)


def door(w, h, at_=(0, 0, 0), rot=(0, 0, 0), m='walnut', frame='oak', knob='brass', panels=2, t=.08):
    with at(*at_, rot=rot):
        f = w*.1
        for s in sides():
            box(f, t*1.3, h+f, (s*(w/2+f/2), 0, 0), frame)
        box(w+2*f+.04, t*1.6, f, (0, 0, h+f*.2), frame)
        box(w, t*.6, h, (0, 0, 0), m)
        for i in range(panels):
            H = (h-.12*h)/panels
            box(w*.7, t*.3, H*.8, (0, -t*.32, .06*h+H*i+H*.1), m, b=t*.12)
        ball(w*.045, (w*.38, -t*.55, h*.46), knob, seg=10, rows=8)


def gable(w, d, h, at_=(0, 0, 0), m='tile', wall=None, over=.15, t=.08, rot=(0, 0, 0)):
    """Pitched roof with its ridge along X over a w by d plan, with optional triangular end walls."""
    with at(*at_, rot=rot):
        L, a = math.hypot(d/2, h), math.degrees(math.atan2(h, d/2))
        k = over/math.cos(math.radians(a))
        for s in sides():
            with at(0, 0, h, (0, 0, 0 if s < 0 else 180)):
                with at(rot=(a, 0, 0)):
                    box(w+2*over, L+k, t, (0, -(L+k)/2, 0), m, b=t*.15)
        box(w+2*over+.02, t*1.8, t*1.1, (0, 0, h+t*.55), m)
        if wall:
            extr([(-d/2, 0), (d/2, 0), (0, h)], w, (0, 0, 0), wall, 'yz', b=0)


def hip(w, d, h, at_=(0, 0, 0), m='tile', over=.15, ridge=None):
    """Hipped or pyramid roof as four slopes and an underside."""
    W, D = w/2+over, d/2+over
    r = max(W-D, 0) if ridge is None else ridge/2
    x, y, z = at_
    P = [(-W, -D, 0), (W, -D, 0), (W, D, 0), (-W, D, 0), (-r, 0, h), (r, 0, h)]
    with at(x, y, z):
        for ids in ((0, 1, 5, 4), (2, 3, 4, 5), (1, 2, 5), (3, 0, 4)):
            q = np.array([P[i] for i in ids], float)
            u = q[1]-q[0]
            u /= np.linalg.norm(u)
            n = np.cross(q[1]-q[0], q[2]-q[0])
            n /= np.linalg.norm(n)
            A = np.c_[u, np.cross(n, u), n]
            M = np.eye(4)
            M[:3, :3], M[:3, 3] = A, q[0]
            S.stack.append(S.stack[-1] @ M)
            loc = (q-q[0]) @ A
            emit(loc, [(0, 1, 2), (0, 2, 3)] if len(ids) == 4 and r > 1e-6 else [(0, 1, 2)], m, grain='x')
            S.stack.pop()
        box(2*W, 2*D, .06, (0, 0, -.058), 'oak')


def merlons(w, d, z, n, size, m='stone', t=None):
    """Battlements round a rectangular parapet."""
    t = t or size*.6
    for s in sides():
        for i in range(n):
            x = -w/2+size/2+(w-size)*i/(n-1)
            box(size, t, size, (x, s*(d/2-t/2), z), m)
        k = max(2, round(n*d/w))
        for i in range(1, k-1):
            y = -d/2+size/2+(d-size)*i/(k-1)
            box(t, size, size, (s*(w/2-t/2), y, z), m)


def eyeball(p, look, r, iris='#6a4a1c', pupil=.45, size=.62, white='#efe8dc', slit=1., lid=None, open_=.62, seg=26):
    """A real eye at p looking along look: white, ringed iris with fibres, pupil and a clear bulge with a highlight.

    size is the iris radius over r, pupil a share of the iris, slit under 1 narrows the pupil sideways. lid is a material:
    two eyelids then close the eye down to open_ (0 shut, 1 wide).
    """
    n = np.asarray(look, float)/np.linalg.norm(look)
    az, el = math.degrees(math.atan2(n[1], n[0])), math.degrees(math.asin(np.clip(n[2], -1, 1)))
    with at(*p, rot=(0, -el, az)):
        k = math.asin(min(size, .98))
        th = [0, k*pupil*.55, k*pupil*.98, k*pupil*1.04, k*.62, k*.84, k*.97, k*1.10, k*1.5 if k < .9 else 1.35, 1.75, 2.4, math.pi]
        i_, w_ = lin(iris), lin(white)
        dark = np.array([.004, .003, .003])
        C = [dark, dark, dark, i_*.45, np.minimum(i_*1.15, 1), np.minimum(i_*1.5+.02, 1), i_*.35, w_*.62, w_, w_*[1, .90, .86], w_*[.9, .6, .55], w_*[.8, .4, .4]]
        a = np.arange(seg)*TAU/seg
        V, T = [], []
        for j, t in enumerate(th):
            s = slit if j in (1, 2, 3) else 1
            bulge = 1+.055*max(0, 1-(t/k)**2) if t < k else 1
            V += [(math.cos(t)*r*bulge, math.sin(t)*r*math.cos(b)*s, math.sin(t)*r*math.sin(b)) for b in a]
            f = .82+.3*((np.arange(seg)*7 % 5)/4) if j in (4, 5) else np.ones(seg)
            T += list(C[j]*f[:, None])
        F = []
        for j in range(len(th)-1):
            for g in range(seg):
                u, v = j*seg+g, j*seg+(g+1) % seg
                F += [(u, u+seg, v+seg), (u, v+seg, v)]
        emit(V, F, 'gloss#ffffff', soft=80, tint=np.array(T))
        ball(r*.13, (r*.99, r*.24, r*.30), 'glow#ffffff', s=(.4, 1, 1), seg=8, rows=5)
        if lid:
            for up in (1, -1):
                lo = up*math.radians(62*open_*(1 if up > 0 else .85))
                sheet(lambda u, v: tuple(r*(1.10+.05*math.sin(v*math.pi))*np.array([math.cos(lo+(up*1.75-lo)*v)*math.sin(math.pi*(.04+.92*u)),
                                                                                  -math.cos(math.pi*(.04+.92*u)) if up > 0 else math.cos(math.pi*(.04+.92*u)),
                                                                                  math.sin(lo+(up*1.75-lo)*v)*math.sin(math.pi*(.04+.92*u))])), 14, 5, lid, r*.09, soft=75)


def eyes(x, y, z, r, m='gloss#15151a', white=None, look=(0, -1, 0), shine=True):
    for s in sides():
        if white:
            ball(r*1.5, (s*x, y+r*.5, z), white, seg=14, rows=10)
        ball(r, (s*x, y-(r*.25 if white else 0), z), m, seg=12, rows=8)
        if shine:
            ball(r*.3, (s*x+r*.35, y-r*(1.05 if white else .8), z+r*.45), 'glow#ffffff', seg=6, rows=4)


RPG = 'open-world-rpg loot-action-rpg dungeon-crawler'
SCI = 'space-exploration extraction-shooter arena-fps'
CITY = 'city-builder open-world-crime-sandbox driving-and-truck-sim'
WILD = 'survival-crafting open-world-adventure walking-sim'
FOOD = 'cooking-and-time-management farming-sim merge-puzzle'
HOME = 'life-sim escape-room-and-hidden-object'
WAR = 'military-fps tank-combat cover-shooter'
TOWN = 'base-building-rts city-builder tower-defense'


def car(c, L=4.4, W=1.78, cab=((-.75, .92), (-.05, 1.42), (.95, 1.43), (1.75, .98)), hood=.86, boot=.95, nose=.62, r=.33, wb=2.65,
        pane='gloss#1c2730', rim='steel', spokes=5, clear=.24, hub=.64, tw=.21, plate=True):
    """Car from a side profile: shell with wheel arches, glazed cabin, lights and separate wheels. cab lists
    (y, z) at the windscreen foot, windscreen top, rear glass top and rear glass foot."""
    c = c if '#' in c[1:] else 'paint'+c
    f, b = -L/2, L/2
    ax = (-wb/2-.02, wb/2-.02)
    low = [(f+.06, clear), (f, nose-.16), (f+.05, nose), (f+.35, hood-.07), (cab[0][0]-.1, hood+.03),
           (cab[3][0], boot), (b-.12, boot-.04), (b, boot-.25), (b-.02, clear+.12), (b-.12, clear)]
    carve(lambda: extr(low, W, (0, 0, 0), c, 'yz', b=.07),
          *[lambda y=y: cyl(r*1.17, W*2, (0, y, r), axis='x', seg=32) for y in ax])
    box(W-.5, L*.9, .3, (0, 0, clear+.02), 'black')
    (y0, z0), (y1, z1), (y2, z2), (y3, z3) = cab
    ti = W*.5-.09
    t = ti-.17
    hull([(-ti, y0, z0-.06), (ti, y0, z0-.06), (ti, y3, z3-.06), (-ti, y3, z3-.06), (-t, y1, z1), (t, y1, z1), (t, y2, z2), (-t, y2, z2)], pane)
    beam((0, y1-.03, z1+.003), (0, y2+.03, z2+.003), 2*t+.024, .05, c)
    ym = (y1+y2)/2
    for s in sides():
        beam((s*(ti-.01), y0+.02, z0-.05), (s*t, y1, z1), .06, .07, c)
        beam((s*(ti-.01), y3-.02, z3-.05), (s*t, y2, z2), .06, .07, c)
        beam((s*ti, ym, z0-.05), (s*(t+.005), ym, z1), .05, .08, 'black')
        box(.14, .1, .11, (s*(W/2+.03), y0+.42, z0), c, b=.03)
        for y in (ym-.2, y2+.1):
            box(.016, .16, .03, (s*W/2, y, hood-.12), 'chrome')
        box(.03, L*.4, .06, (s*(W/2-.005), 0, clear+.04), 'black')
        box(.36, .07, .13, (s*(W/2-.27), f+.035, nose-.17), 'glow#f4f7ff', b=.03)
        box(.34, .06, .12, (s*(W/2-.24), b-.02, boot-.27), 'glow#d01f1f', b=.02)
        for i, y in enumerate(ax):
            with node(f"wheel_{'fr'[i]}{'l' if s > 0 else 'r'}", s*(W/2-.12), y, r):
                wheel(r, tw, rim=rim, spokes=spokes, side=s, hub=hub)
    box(W*.52, .06, .13, (0, f+.02, nose-.19), 'black')
    for i in range(3):
        box(W*.5, .02, .012, (0, f-.015, nose-.175+i*.036), 'chrome')
    box(W*.94, .16, .16, (0, f+.05, clear-.01), 'black', b=.05)
    box(W*.94, .16, .16, (0, b-.06, clear-.01), 'black', b=.05)
    if plate:
        box(.42, .02, .1, (0, f-.045, clear+.04), 'white')
        box(.42, .02, .1, (0, b+.01, clear+.24), 'white')
    cyl(.035, .15, (-.45, b, clear), 'steel', axis='y')


def _colour(p):
    """Linear colour of every vertex of a part."""
    _, _, h = plain(p.mat)[0].partition('#')
    base = lin('#'+h[:6]) if h else lin(KINDS[spec_kind(p.mat)][0])
    return base*(p.tint if isinstance(p.tint, np.ndarray) else np.ones((len(p.V), 3)))


def fur(L, flow=(0, .3, -1), parts=None, n=None, w=.75, lift=.32, where=None, vary=.14, bend=.5, tip=1.12):
    """Cover the last part (or the given ones) with clumps of real hair, coloured by the skin below.

    L is the hair length, or a function of the points. flow is the direction it is combed: a vector or a function of the
    points, in world space. where keeps only some points, as a mask function. Each clump costs 4 triangles.
    """
    parts = [S.parts[-1]] if parts is None else list(parts)
    T = np.vstack([p.V[p.F] for p in parts])
    C = np.vstack([_colour(p)[p.F] for p in parts])
    N = np.vstack([corner_normals(p.V, p.F, 80).reshape(-1, 3, 3) for p in parts])
    a = np.linalg.norm(np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]), axis=1)/2
    k = float(L(T.mean(1)).mean()) if callable(L) else L
    n = n or int(min(2600, 1.5*a.sum()/(k*k*w)))
    i = S.rng.choice(len(a), n, p=a/a.sum())
    u, v = S.rng.random((2, n))
    u, v = np.where(u+v > 1, 1-u, u), np.where(u+v > 1, 1-v, v)
    b = np.c_[1-u-v, u, v][..., None]
    P, D, K = ((q[i]*b).sum(1) for q in (T, N, C))
    if where is not None:
        ok = np.asarray(where(P), bool)
        P, D, K = P[ok], D[ok], K[ok]
        n = len(P)
    if not n:
        return None
    D /= np.maximum(np.linalg.norm(D, axis=1), 1e-9)[:, None]
    f = np.broadcast_to(np.asarray(flow(P) if callable(flow) else flow, float), P.shape)+S.rng.normal(0, .16, P.shape)
    f = f-(f*D).sum(1)[:, None]*D
    f /= np.maximum(np.linalg.norm(f, axis=1), 1e-6)[:, None]
    U = f*(1-lift)+D*lift
    U /= np.linalg.norm(U, axis=1)[:, None]
    R = np.cross(U, D)
    R /= np.maximum(np.linalg.norm(R, axis=1), 1e-9)[:, None]
    l = (L(P) if callable(L) else np.full(n, L))*S.rng.uniform(.75, 1.2, n)
    M = S.stack[-1]
    V, X, Q, H = [], [], [], []
    tone = S.rng.uniform(1-vary, 1+vary, (n, 1))
    for t in (0, .5, 1):
        c = P-D*(l*.035)[:, None]+U*(l*t)[:, None]-D*(l*lift*bend*t*t)[:, None]
        for s in (-.5, .5):
            V.append(c+R*(l*w*s)[:, None])
            X.append(np.tile([s+.5, 1-t], (n, 1)))
            Q.append(D+f*.25*t+R*s*.35)
            H.append(np.clip(K*tone*(.80+(tip-.80)*t), 0, 1))
    st = lambda q: np.stack(q, 1).reshape(n*6, -1)
    F = np.vstack([np.arange(n)[:, None]*6+q for q in ((0, 1, 3), (0, 3, 2), (2, 3, 5), (2, 5, 4))])
    I = np.linalg.inv(M)
    return emit(np.c_[st(V), np.ones(n*6)] @ I.T[:, :3], F, 'furs', tint=st(H), uv=st(X), nrm=st(Q) @ M[:3, :3])


def plumage(P, D, N, L, W, col, ends=None, lift=.12, curl=.1, m='feather', cup=.12, seg=3):
    """Feathers with barbs, a shaft and soft edges, one picture each: roots P, pointing along D, facing N.

    L, W, col and ends (linear colours at root and tip) are single values or one per feather. m is 'feather' or 'barred'.
    Lay them from the tail to the head so that each row covers the roots of the one before.
    """
    P, D, N = (np.atleast_2d(np.asarray(q, float)) for q in (P, D, N))
    n = max(len(P), len(D), len(N))
    P, D, N = (np.broadcast_to(q, (n, 3)) for q in (P, D, N))
    N = N/np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    D = D-N*(N*D).sum(1)[:, None]
    D = D/np.maximum(np.linalg.norm(D, axis=1), 1e-9)[:, None]
    L, W = (np.broadcast_to(np.asarray(q, float), n)[:, None] for q in (L, W))
    C = np.broadcast_to(np.asarray(col, float), (n, 3))
    E = C if ends is None else np.broadcast_to(np.asarray(ends, float), (n, 3))
    R = np.cross(D, N)
    V, X, Q, H = [], [], [], []
    tone = S.rng.uniform(.93, 1.06, (n, 1))
    for t in np.linspace(0, 1, seg+1):
        c = P+D*L*t+N*L*(lift*t-curl*t*t)
        for u in (-.5, 0, .5):
            V.append(c+R*W*u-N*W*cup*abs(u)*2*t)
            X.append(np.tile([u+.5, 1-t], (n, 1)))
            Q.append(N+R*u*.7+D*.2*t)
            H.append((C+(E-C)*np.clip((t-.45)/.5, 0, 1))*tone)
    k = 3*(seg+1)
    st = lambda q: np.stack(q, 1).reshape(n*k, -1)
    F = np.vstack([np.arange(n)[:, None]*k+[3*j+i+a for a in f] for j in range(seg) for i in (0, 1) for f in ((0, 1, 4), (0, 4, 3))])
    return emit(st(V), F, m, tint=np.clip(st(H), 0, 1), uv=st(X), nrm=st(Q))


def hair(guides, w, col=('#2a1a10', '#5a3a22'), centre=(0, 0, 0), sm=3, taper=.75, vary=.18):
    """Locks of hair, one ribbon per guide line from root to tip, shaded as one round head about centre.

    w is the width of a lock. Lay two or three layers of them over a plain cap of the same colour.
    """
    lo, hi = lin(col[0]), lin(col[1])
    V, F, X, Q, H = [], [], [], [], []
    for g in guides:
        P = spline(np.asarray(g, float), sm) if len(g) > 2 and sm else np.asarray(g, float)
        k = len(P)
        d = np.gradient(P, axis=0)
        d /= np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
        o = P-np.asarray(centre, float)
        o = o-(o*d).sum(1)[:, None]*d
        o /= np.maximum(np.linalg.norm(o, axis=1), 1e-9)[:, None]
        r = np.cross(d, o)
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        t = s/max(s[-1], 1e-9)
        W = w*(1-(1-taper)*t**2)*rand(.8, 1.15)
        c = (lo+(hi-lo)*rand())*rand(1-vary, 1+vary)
        j = len(V)*1
        for i in range(k):
            for e in (-.5, .5):
                V.append(P[i]+r[i]*W[i]*e-o[i]*W[i]*.10*(abs(e) > 0))
                X.append((e+.5, 1-t[i]))
                Q.append(o[i]+r[i]*e*.7)
                H.append(c*(.72+.42*t[i]))
            if i:
                q = j+2*i
                F += [(q-2, q-1, q+1), (q-2, q+1, q)]
    return emit(V, F, 'strands', tint=np.clip(H, 0, 1), uv=np.array(X), nrm=np.array(Q))


def moss(r, p, s=(1, 1, .22), tint=('#4a6426', '#9ab04a')):
    """A cushion of moss draped over whatever already stands below p, ragged at the rim."""
    M = S.stack[-1]
    under = np.vstack([q.V[q.F] for q in S.parts if q.uv is None] or [np.zeros((0, 3, 3))])
    o = (M @ [*p, 1])[:3]
    sc = float(np.linalg.norm(M[:3, 0]))
    n, m = 9, 34
    R = r*sc*np.array(s[:2])
    near = (under[..., :2].max(1) > o[:2]-R.max()*1.4).all(1) & (under[..., :2].min(1) < o[:2]+R.max()*1.4).all(1)
    under = under[near & (under[..., 2].max(1) > o[2]-R.max()*1.2)]
    yaw = math.atan2(M[1, 0], M[0, 0])
    ph = S.rng.uniform(0, TAU, 3)
    G, K = [], []
    for i in range(n+1):
        for j in range(m):
            a = j*TAU/m
            q = i/n*(1+.13*math.sin(3*a+ph[0])+.10*math.sin(5*a+ph[1])+.07*math.sin(9*a+ph[2]))
            x, y = R[0]*q*math.cos(a), R[1]*q*math.sin(a)
            G.append((o[0]+x*math.cos(yaw)-y*math.sin(yaw), o[1]+x*math.sin(yaw)+y*math.cos(yaw)))
            K.append(i/n)
    G, K = np.array(G), np.array(K)
    top = o[2]+max(R)*1.2
    z = np.full(len(G), -np.inf)
    a, b, c = under[:, 0], under[:, 1], under[:, 2]
    det = (b[:, 1]-c[:, 1])*(a[:, 0]-c[:, 0])+(c[:, 0]-b[:, 0])*(a[:, 1]-c[:, 1])
    ok = np.abs(det) > 1e-14
    a, b, c, det = a[ok], b[ok], c[ok], det[ok]
    for i, (x, y) in enumerate(G):
        u = ((b[:, 1]-c[:, 1])*(x-c[:, 0])+(c[:, 0]-b[:, 0])*(y-c[:, 1]))/det
        v = ((c[:, 1]-a[:, 1])*(x-c[:, 0])+(a[:, 0]-c[:, 0])*(y-c[:, 1]))/det
        hit = (u >= -1e-6) & (v >= -1e-6) & (u+v <= 1+1e-6)
        h = (u*a[:, 2]+v*b[:, 2]+(1-u-v)*c[:, 2])[hit]
        h = h[h < top]
        if len(h):
            z[i] = h.max()
    good = z > o[2]-max(R)*1.1
    if good.mean() < .3:  # nothing to lie on: a free cushion
        return blob(r, p, 'moss#ffffff', s, n=.14, freq=4, tint=tint)
    z = np.where(good, z, o[2]-max(R))
    fat = min(R)*min(max(s[2], .12), .4)*.55
    q = np.c_[G/max(min(R), 1e-6), K]
    lump = .72+.45*waves(q, 7, 11)+.25*waves(q, 15, 12)
    lift = fat*np.sqrt(np.clip(1-K**2.2, 0, 1))*np.clip(lump, .25, 1.6)-fat*.10*(K > .99)
    V = np.c_[G, z+lift]
    F = []
    for i in range(n):
        for j in range(m):
            k = [i*m+j, i*m+(j+1) % m, (i+1)*m+(j+1) % m, (i+1)*m+j]
            for f in ((k[0], k[3], k[2]), (k[0], k[2], k[1])):
                zz = z[list(f)]
                if good[list(f)].all() and np.ptp(zz) < max(R)*.45 and not (i == 0 and f[1] == k[2]):
                    F.append(f)
    if not F:
        return
    lo, hi = lin(tint[0]), lin(tint[1])
    t = np.clip(.25+.55*lump*(1-K**3)-.15*K, 0, 1)[:, None]
    I = np.linalg.inv(M)
    return emit(np.c_[V, np.ones(len(V))] @ I.T[:, :3], F, 'moss', soft=80, tint=lo+(hi-lo)*t)




def plume(pts, L, n, m='leaf', tint=('#3f7a35', '#a8bd58'), w=.045, sweep=.35, droop=.42, r=(.03, .006), stem='leaf#7a8f3a', ends=.18):
    """Feathered frond: leaflets of length L down both sides of a curved stem."""
    q = np.asarray(pts, float)
    tube(q, list(r), stem, 5, 0)
    V, F, C = [], [], []
    k = np.linspace(0, 1, len(q))
    lo, hi = lin(tint[0]), lin(tint[1])
    for j in range(1, n):
        t = j/n
        c = np.array([np.interp(t, k, q[:, i]) for i in range(3)])
        d = np.array([np.interp(min(t+.03, 1), k, q[:, i])-np.interp(t-.03, k, q[:, i]) for i in range(3)])
        d /= np.linalg.norm(d)
        side = np.cross(d, (0, 0, 1.))
        side /= max(np.linalg.norm(side), 1e-6)
        l = L*math.sin(math.pi*min(1, t*(1-ends)+ends))**.7
        for s in sides():
            v = len(V)
            g = S.rng.uniform(.9, 1.1)
            e = d*sweep+side*s*.85
            for u, hw in ((0, .45), (.30, 1.), (.68, .72), (1, 0)):
                b = c+e*l*u*g-np.array([0, 0, droop*l*u*u])+[0, 0, .10*l*u*(1-u)]
                V += [b-d*w*hw*.62, b+d*w*hw*.62] if hw else [b]
                C += [lo+(hi-lo)*min(1, .15+u*.85)*g]*(2 if hw else 1)
            F += [(v, v+1, v+3), (v, v+3, v+2), (v+2, v+3, v+5), (v+2, v+5, v+4), (v+4, v+5, v+6)]
    emit(V, F, m, soft=60, tint=np.clip(np.array(C), 0, 1))


def timber(w, d, h, z=0, m='plaster', t='walnut', nx=3, ny=2, brace=True):
    """Half-timbered storey."""
    box(w, d, h, (0, 0, z), m, b=.01)
    p = .14
    for s in sides():
        for i in range(nx+1):
            box(p, .06, h, (-w/2+p/2+(w-p)*i/nx, s*(d/2+.015), z), t)
        for i in range(ny+1):
            box(.06, p, h, (s*(w/2+.015), -d/2+p/2+(d-p)*i/ny, z), t)
        for k in (z, z+h-p):
            box(w+.06, .07, p, (0, s*(d/2+.016), k), t)
            box(.07, d+.06, p, (s*(w/2+.016), 0, k), t)
        for i in (0, nx-1) if brace else ():
            x0, x1 = -w/2+w*i/nx+.1, -w/2+w*(i+1)/nx-.1
            if i:
                x0, x1 = x1, x0
            beam((x0, s*(d/2+.012), z+.1), (x1, s*(d/2+.012), z+h-.1), .1, .04, t, (0, 1, 0))
