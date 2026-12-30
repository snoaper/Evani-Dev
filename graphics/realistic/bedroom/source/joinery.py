"""Cabinet parts and made-up beds shared by the bedroom models."""
from kit import *

def W(name, kind, *a, **k):
    return lambda: use(sf.wood(name, kind, *a, **k))


OAK, WALNUT, PINE = W('oak', 'oak', .5), W('walnut', 'walnut', .42), W('pine', 'pine', .55)
MAHOGANY, CHERRY = W('mahogany', 'mahogany', .26), W('cherry', 'cherry', .3)
BLACK, ASH, BEECH, TEAK = W('ebonised-oak', 'black', .45), W('ash', 'ash', .5), W('beech', 'beech', .45), W('teak', 'teak', .45)
INSIDE = W('drawer-birch', 'birch', .6)
PAINT = lambda c='#e6e2d8', n='painted-wood': use(sf.painted(n, c))
BRASS = lambda: use(sf.metal('aged-brass', '#c49a55', .27, .032))
NICKEL = lambda: use(sf.metal('brushed-nickel', '#c3c0ba', .28, .03))
IRON = lambda: use(sf.metal('black-iron', '#211f1e', .5, .07, metallic=0.))
LINEN = lambda n, c: use(sf.cloth(n, c, n=128, size=.128, slub=.24))
COTTON = lambda n='white-cotton', c='#ebe8e1': use(sf.cloth(n, c, n=100, size=.05, slub=.12, rough=.82))
SATEEN = lambda n, c: use(sf.cloth(n, c, 'satin', n=125, size=.05, slub=.10, rough=.48))
VELVET = lambda n, c: use(sf.velvet(n, c))
MIRROR = lambda: use(sf.plain('mirror', '#eef0f0', 0., 1.))
KNIT = lambda name, c, **k: use(sf.knit(name, c, **k))
WAFFLE = lambda n, c: use(sf.waffle(n, c))
FLEECE = lambda name, c, **k: use(sf.fleece(name, c, **k))
CLOTH = lambda name, c, **k: use(sf.cloth(name, c, **k))
LEATHER = lambda name, c, **k: use(sf.leather(name, c, **k))
PLAIN = lambda name, c, *a, **k: use(sf.plain(name, c, *a, **k))
METAL = lambda name, c, *a, **k: use(sf.metal(name, c, *a, **k))


# ---------------------------------------------------------------- handles

def knob(x, y, z, mat, r=.015):
    """Turned knob standing out towards -Y."""
    lathe(rounded([(r*.75, 0), (r*.72, .002), (r*.42, .005), (r*.40, .011), (r*.85, .017), (r, .022), (r*.86, .027), (r*.45, .0295), (0, .030)], 3),
          (x, y, z), mat, (90, 0, 0), seg=28, name='knob')


def bar(x, y, z, w, mat, r=.0045, out=.028, vertical=False):
    """Slim bar pull on two posts."""
    d = (0, 0, 1) if vertical else (1, 0, 0)
    c = Vector((x, y-out, z))
    e = Vector(d)
    tube([c-e*w/2, c+e*w/2], r, mat, smooth=False, seg=16)
    for s in (-1, 1):
        p = c+e*s*(w/2-.018)
        tube([p, p+Vector((0, out, 0))], r*.85, mat, smooth=False, seg=12)


def cup(x, y, z, mat, w=.085):
    """Half-round bin pull."""
    vs, fs, n, k = [], [], 18, 8
    for i in range(n+1):
        a = math.pi*i/n
        for j in range(k+1):
            t = math.pi/2*j/k
            vs.append((-w/2*math.cos(a)*(math.cos(t)*.25+.75 if j < k else .75), -.026*math.sin(a)**.5*math.sin(t), .028*math.sin(a)**.7*(1-(1-math.cos(t))*.45)))
    for i in range(n):
        for j in range(k):
            q = i*(k+1)+j
            fs.append((q, q+1, q+k+2, q+k+1))
    me = bpy.data.meshes.new('cup')
    me.from_pydata(vs, [], fs)
    o = link(me, 'cup', mat)
    m = o.modifiers.new('t', 'SOLIDIFY')
    m.thickness = .002
    apply(o)
    boxmap(o)
    o.location = (x, y, z-.01)
    board((w*1.12, .002, .036), (x, y-.001, z+.004), mat, .0008)


def bail(x, y, z, mat, w=.075):
    """Swan-neck drop handle on two roses."""
    for s in (-1, 1):
        lathe([(.013, 0), (.013, .0015), (.009, .003), (.0045, .004), (.0045, .013), (.0055, .016), (.003, .0185), (0, .019)], (x+s*w/2, y, z), mat, (90, 0, 0), seg=20)
    h = w/2
    tube([(x-h, y-.013, z), (x-h*1.05, y-.016, z-.012), (x-h*.72, y-.018, z-.026), (x-h*.3, y-.018, z-.024), (x, y-.018, z-.027), (x+h*.3, y-.018, z-.024), (x+h*.72, y-.018, z-.026), (x+h*1.05, y-.016, z-.012), (x+h, y-.013, z)], .0027, mat, seg=12)


def keyhole(x, y, z, mat):
    pts = [(.006*math.cos(a), .009*math.sin(a)) for a in (2*math.pi*i/24 for i in range(24))]
    prism(pts, .0016, (x, y-.0008, z), mat, bevel=.0004)
    prism([(-.0012, -.004), (.0012, -.004), (.0008, .0005), (-.0008, .0005)], .0006, (x, y-.0018, z), PLAIN('keyhole-dark', '#0c0a09', .9), bevel=0)


# ---------------------------------------------------------------- fronts, drawers, doors

def frustum(w, h, inset, rise, loc, mat, grain=0):
    """Raised field with sloped margins, facing -Y."""
    a, b = w/2, h/2
    c, d = a-inset, b-inset
    step = .002
    vs = [(-a, 0, -b), (a, 0, -b), (a, 0, b), (-a, 0, b), (-c, -rise+step, -d), (c, -rise+step, -d), (c, -rise+step, d), (-c, -rise+step, d),
          (-c, -rise, -d), (c, -rise, -d), (c, -rise, d), (-c, -rise, d)]
    fs = [(8, 9, 10, 11)]
    for o in (0, 4):
        fs += [(o+i, o+(i+1) % 4, o+4+(i+1) % 4, o+4+i) for i in range(4)]
    me = bpy.data.meshes.new('field')
    me.from_pydata(vs, [], fs)
    o = link(me, 'field', mat, smooth=False)
    boxmap(o, grain)
    o.location = loc
    return o


OGEE = [(0, 0), (0, .009), (.003, .009), (.005, .0075), (.0065, .005), (.009, .0032), (.012, .0025), (.012, 0)]


def rect(x, z, w, h, y):
    return [(x-w/2, y, z-h/2), (x+w/2, y, z-h/2), (x+w/2, y, z+h/2), (x-w/2, y, z+h/2)]


def front(x, y, z, w, h, style, mat, t=.02, field=None, stile=.055, grain=None):
    """Drawer or door face whose outer surface sits at y. Styles: flat, lip, shaker, raised, or a material-filled frame."""
    if style in ('flat', 'lip'):
        board((w, t, h), (x, y+t/2, z), mat, .0025 if style == 'flat' else .006, grain=0 if grain is None else grain)
        if style == 'lip':
            sweep(rect(x, z, w-.016, h-.016, y), [(0, 0), (0, .0025), (.0035, .0025), (.005, 0)], mat, closed=True, up=(0, -1, 0))
        return
    s = min(stile, h*.3, w*.3)
    for k in (-1, 1):
        board((s, t, h), (x+k*(w/2-s/2), y+t/2, z), mat, .0018, grain=2)
        board((w-2*s, t, s), (x, y+t/2, z+k*(h/2-s/2)), mat, .0018, grain=0)
    iw, ih = w-2*s, h-2*s
    g = 0 if w > h*1.6 else 2
    if style == 'raised':
        sweep(rect(x, z, iw, ih, y+.012), OGEE, mat, closed=True, up=(0, -1, 0))
        board((iw+.004, .006, ih+.004), (x, y+.016, z), mat, .0005, grain=g)
        frustum(iw-.03, ih-.03, min(.032, ih*.2), .009, (x, y+.013, z), mat, g)
    else:
        board((iw+.004, .006, ih+.004), (x, y+t*.62, z), field or mat, .0005, grain=g)


def drawer(name, x, y, z, w, h, depth, style, mat, pull, t=.02, wood=None, stile=.045):
    """Sliding drawer with a dovetail-thick birch box; its origin is the middle of the front face."""
    ins = wood or INSIDE()
    with part(name, (x, y, z)):
        front(x, y, z, w, h, style, mat, t, stile=stile)
        bw, bh, bd = w-.03, h-.045, depth-t-.02
        yb = y+t+bd/2
        for s in (-1, 1):
            board((.012, bd, bh), (x+s*(bw/2-.006), yb, z-.008), ins, .001)
        board((bw-.024, .012, bh), (x, y+t+bd-.006, z-.008), ins, .001)
        board((bw-.02, bd-.01, .006), (x, yb, z-.008-bh/2+.012), ins, .0005, grain=0)
        pull(x, y, z)


def door(name, x, y, z, w, h, style, mat, side, pull, t=.022, field=None, rails=(), stile=.07):
    """Hinged door, origin on the hinge edge. `side` is -1 for hinges on the left."""
    with part(name, (x+side*w/2, y+t/2, z)):
        if rails:
            zs = [z-h/2]+[z-h/2+h*r for r in rails]+[z+h/2]
            s = stile
            for k in (-1, 1):
                board((s, t, h), (x+k*(w/2-s/2), y+t/2, z), mat, .0018, grain=2)
            for i, q in enumerate(zs):
                c = q+(s/2 if i == 0 else -s/2 if i == len(zs)-1 else 0)
                board((w-2*s, t, s), (x, y+t/2, c), mat, .0018, grain=0)
            for i, (a, b) in enumerate(zip(zs, zs[1:])):
                a += s if i == 0 else s/2
                b -= s if i == len(zs)-2 else s/2
                iw, ih = w-2*s, b-a
                if style == 'raised':
                    sweep(rect(x, (a+b)/2, iw, ih, y+.012), OGEE, mat, closed=True, up=(0, -1, 0))
                    board((iw+.004, .006, ih+.004), (x, y+.016, (a+b)/2), mat, .0005, grain=2)
                    frustum(iw-.03, ih-.03, .034, .009, (x, y+.013, (a+b)/2), mat, 2)
                else:
                    board((iw+.004, .006, ih+.004), (x, y+t*.62, (a+b)/2), field or mat, .0005, grain=2)
        else:
            front(x, y, z, w, h, style, mat, t, field, stile, 2)
        pull(x-side*(w/2-stile/2), y, z)


def carcass(w, d, z0, z1, mat, t=.02, back=None, top=True, y=0):
    """Open-fronted box between z0 and z1."""
    h = z1-z0
    for s in (-1, 1):
        board((t, d, h), (s*(w/2-t/2), y, z0+h/2), mat, .002, grain=2)
    board((w-2*t, d-.004, t), (0, y, z0+t/2), mat, .001, grain=0)
    if top:
        board((w-2*t, d-.004, t), (0, y, z1-t/2), mat, .001, grain=0)
    board((w-2*t, .008, h-2*t if top else h-t), (0, y+d/2-.012, z0+(h/2 if top else (h+t)/2)), back or mat, .0005, grain=2)


def taper(x, y, z, h, a, b, mat, splay=(0, 0), round_=False):
    """Leg from the floor up to z, `a` wide at the top and `b` at the foot, leaning out by `splay` metres."""
    if round_:
        o = lathe([(b*.42, 0), (b/2, .003), (b/2+(a-b)*.15, h*.3), (a/2, h)], (0, 0, 0), mat, seg=28, name='leg')
        me = o.data
    else:
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        for v in bm.verts:
            k = a if v.co.z > 0 else b
            v.co = (v.co.x*k, v.co.y*k, h if v.co.z > 0 else 0)
        me = bpy.data.meshes.new('leg')
        bm.to_mesh(me)
        o = link(me, 'leg', mat)
        finish(o, .004)
        boxmap(o, 2)
        me = o.data
    for v in me.vertices:
        k = 1-v.co.z/h
        v.co.x += splay[0]*k
        v.co.y += splay[1]*k
    o.location = (x, y, z-h)
    return o


CROWN = [(0, 0), (.004, 0), (.004, .010), (.010, .014), (.014, .022), (.020, .034), (.030, .044), (.044, .050), (.044, .056), (.050, .058), (.050, .070), (0, .070)]
BASE = [(0, 0), (.018, 0), (.018, .07), (.014, .076), (.008, .080), (.006, .088), (.0, .092)]


def three_sides(w, d, z, y=0):
    """Path round the right, front and left of a cabinet."""
    return [(w/2, y+d/2, z), (w/2, y-d/2, z), (-w/2, y-d/2, z), (-w/2, y+d/2, z)]


def ring(w, d, z, y=0):
    return [(w/2, y+d/2, z), (w/2, y-d/2, z), (-w/2, y-d/2, z), (-w/2, y+d/2, z)]


def scaled(section, k, kz=None):
    return [(a*k, b*(kz or k)) for a, b in section]


def turned(x, y, z0, h, r, mat, form='bed', seg=36):
    """Classic turned post, from z0 upwards."""
    forms = {
        'bed': [(.8, 0), (.95, .015), (.95, .03), (.7, .04), (.62, .05), (.9, .065), (1, .09), (.95, .12), (.7, .15), (.58, .17), (.75, .18), (.75, .19), (.55, .2), (.62, .3), (.72, .45), (.74, .6), (.66, .8), (.5, .93), (.62, .94), (.62, .95), (.45, .96), (.4, .98), (.4, 1)],
        'leg': [(.45, 0), (.62, .03), (.66, .08), (.5, .14), (.42, .18), (.55, .22), (.75, .5), (.92, .78), (.95, .86), (.7, .9), (.62, .92), (.95, .94), (1, .97), (.95, 1)],
        'spindle': [(.55, 0), (.6, .1), (.9, .3), (1, .42), (.7, .47), (.95, .5), (.7, .53), (1, .58), (.9, .7), (.6, .9), (.55, 1)],
        'bun': [(.5, 0), (.8, .06), (1, .35), (.97, .55), (.7, .78), (.55, .82), (.55, .88), (.8, .9), (.8, 1)]}
    return lathe(rounded([(a*r, b*h) for a, b in forms[form]], 3), (x, y, z0), mat, seg=seg, name='turned')


# ---------------------------------------------------------------- bedding

def fitted(w, l, zb, h, mat, seed=0, y=0):
    """Mattress in a fitted sheet, with the small gathers a real one has at its corners."""
    o = cushion((w, l, h), (0, y, zb+h/2), mat, r=.06, step=.035, crown=.012, lump=.002, name='mattress', seed=seed)
    for v in o.data.vertices:
        x, yy, z = v.co
        cx, cy = abs(x)/(w/2), abs(yy)/(l/2)
        k = max(0, cx*cy-.72)/.28*(1-max(0, z)/(h/2)*.6)
        if k > 0 and z < h*.45:
            n = v.normal
            v.co += n*.006*k*math.sin((x-yy)*160+z*20+seed)
    return solid(o)


def pillows(kind, w, l, ztop, mat, solids, y=0, euro=None, tilt=26):
    """Sleeping pillows at the head (+Y). kind: 1 single, 2 pair, 4 two stacks. `euro` adds square shams behind."""
    head = y+l/2
    out = []
    if euro:
        n = 3 if w > 1.7 else 2 if w > 1.2 else 1
        for i in range(n):
            x = (i-(n-1)/2)*min(.64, w/n)
            p = pillow(.62, .62, (x, head-.16, ztop+.32), (68, 0, RND.uniform(-3, 3)), euro, solids+out, .9, welt=.0032)
            out.append(p)
        head -= .20
    xs = [0] if kind == 1 else [-w/4, w/4]
    for lay in range(2 if kind == 4 else 1):
        for x in xs:
            pw = min(.74, w/len(xs)*.96)
            out.append(pillow(pw, .48, (x+RND.uniform(-.015, .015), head-.33-lay*.06, ztop+.10+lay*.16), (tilt-lay*4, 0, RND.uniform(-4, 4)), mat, solids+out, RND.uniform(.9, 1.05)))
    return out


def scatter(items, ztop, y, solids):
    """Cushions leaning on the pillows: (x, width, height, material)."""
    out = []
    for x, a, b, m in items:
        out.append(pillow(a, b, (x, y, ztop+b*.5+.07), (58+RND.uniform(-5, 5), 0, RND.uniform(-9, 9)), m, solids+out, .95, welt=.0028))
    return out


def duvet(w, l, ztop, mat, rev, solids, side=.30, foot=.0, start=None, fold=.32, seed=0, thick=.055, pr=2.0, step=.023, y=0, mess=.03, skew=0, box=False):
    """Puffed quilt with its top edge folded back, dropped over the bed and left to settle."""
    y0 = y-l/2-foot
    a = (start if start is not None else l*.70)+foot
    r = .05

    def pose(u, v):
        k = mess*noise.noise(Vector((u*3.1, v*2.3, seed)))+mess*.5*noise.noise(Vector((u*8, v*6, seed+9)))
        x = u+skew*(v-a/2)*.12
        yy = v+skew*u*.08
        if v < a:
            return (x, y0+yy, ztop+.05+k), (0, 0, 1)
        s = v-a
        if s < math.pi*r:
            h = s/r
            return (x, y0+a+skew*u*.08+r*math.sin(h), ztop+.05+r-r*math.cos(h)+k), (0, -math.sin(h), math.cos(h))
        return (x, y0+a+skew*u*.08-(s-math.pi*r), ztop+.05+2*r+k), (0, 0, -1)
    o = sheet(w+2*side, a+fold, step, mat, pose, thick, 'duvet', rev)
    drape(o, solids, 1.7, bend=.02, pressure=4*pr, grow=.085, gap=.014,
          fill=lambda p, q: thick*(.35+.75*abs(math.sin(math.pi*p/.44)*math.sin(math.pi*q/.44))**.5) if box else thick*.8)
    tidy(o, a+math.pi*r, seed)
    return o


def tidy(o, crease, seed, depth=.0075):
    """Lift the turned-back flap clear of the quilt under it, then press in the soft creases slept-in cloth keeps."""
    from scipy.spatial import cKDTree
    me = o.data
    (nx, ny, _), (su, sv), back = CUT[o.name]
    n = (nx+1)*(ny+1)
    top = np.arange(n).reshape(ny+1, nx+1)
    low = np.array(back).reshape(ny+1, nx+1)

    def get(k):
        a = np.empty(len(me.vertices)*3)
        me.vertices.foreach_get(k, a)
        return a.reshape(-1, 3)
    x, q = get('co'), get('normal')
    row = np.arange(ny+1)*sv
    ridge = np.zeros((ny+1, nx+1))
    for j in range(ny+1):
        for i in range(nx+1):
            u, v = i*su, j*sv
            w = Vector((u*2.1, v*2.1, seed*3.1))
            k = noise.noise(w)*.22
            p = Vector((u*5.2+k*9, v*3.4-k*7, seed+.5))
            fade = max(0, min(1, .55+1.5*noise.noise(Vector((u*1.6, v*1.6, seed+7)))))
            ridge[j, i] = (max(0, 1-abs(noise.noise(p))*4.2)**2+.55*max(0, 1-abs(noise.noise(p*1.9+Vector((3, 1, 5))))*4.5)**2)*fade
    ridge[[0, -1]] = 0
    ridge[:, [0, -1]] = 0
    x[top.ravel()] += q[top.ravel()]*(depth*(ridge.ravel()-.25))[:, None]
    body = top[row < crease-.10].ravel()
    flap = row > crease-.02
    b, bn = x[body], q[body]
    # inner grid only: the rim is shared by both layers
    for ids, gap in ((top[flap].ravel(), .009),):
        d, i = cKDTree(b).query(x[ids], k=5)
        for k in range(5):
            on = d[:, k] < .06
            s = np.sum((x[ids]-b[i[:, k]])*bn[i[:, k]], 1)
            x[ids] += (bn[i[:, k]]*np.clip(gap-s, 0, .05)[:, None])*on[:, None]
    # even out the flap, then hang the lining a steady distance behind the cover
    for _ in range(3):
        g = x[top]
        s = g.copy()
        s[1:-1, 1:-1] = .5*g[1:-1, 1:-1]+.125*(g[:-2, 1:-1]+g[2:, 1:-1]+g[1:-1, :-2]+g[1:-1, 2:])
        x[top[flap].ravel()] = s[flap].reshape(-1, 3)
    me.vertices.foreach_set('co', x.ravel())
    me.update()
    g = x[top]
    du, dv = np.gradient(g, axis=1), np.gradient(g, axis=0)
    nn = np.cross(du, dv)
    for _ in range(2):
        nn[1:-1, 1:-1] = nn[1:-1, 1:-1]*.4+.15*(nn[:-2, 1:-1]+nn[2:, 1:-1]+nn[1:-1, :-2]+nn[1:-1, 2:])
    nn /= np.linalg.norm(nn, axis=2, keepdims=True)+1e-12
    vv, uu = np.mgrid[0:ny+1, 0:nx+1]
    rim = np.minimum(np.minimum(uu, nx-uu), np.minimum(vv, ny-vv))
    off = (.013*np.clip(rim/3, 0, 1)**1.5)[..., None]
    mask = np.zeros(top.shape, bool)
    mask[1:, 1:-1] = True
    mask[-1] = False
    x[low[mask]] = (g-nn*off)[mask]
    me.vertices.foreach_set('co', x.ravel())
    me.update()
    # the cover wraps round the seam, so the lining only starts a little way in
    where = {}
    for j in range(ny+1):
        for i in range(nx+1):
            where[int(low[j, i])] = rim[j, i] if row[j] < crease-.34 else 9
    front = {int(v) for v in top[1:-1, 1:-1].ravel()}
    cover = next(p.material_index for p in me.polygons if all(v in front for v in p.vertices))
    for p in me.polygons:
        if p.material_index != cover and min(where.get(v, 9) for v in p.vertices) < 2:
            p.material_index = cover


def throw(w, ztop, y, width, mat, solids, side=.45, seed=0, fringe=True, hem=.005, angle=0, step=.024):
    """Woven blanket laid across the bed, with a knotted fringe."""
    L = w+2*side
    ca, sa = math.cos(math.radians(angle)), math.sin(math.radians(angle))

    def pose(u, v):
        v -= width/2
        k = .03*noise.noise(Vector((u*4, v*5, seed+3)))+.012*noise.noise(Vector((u*11, v*13, seed)))
        return (u*ca-v*sa, y+u*sa+v*ca, ztop+.10+k), (0, 0, 1)
    o = sheet(L, width, step, mat, pose, 0, 'throw')
    drape(o, solids, 1.6, bend=.15, grow=.02, gap=.008)
    ease(o, .24*step)
    nx, ny = round(L/step), round(width/step)
    ends = [[o.data.vertices[j*(nx+1)+i].co.copy() for j in range(ny+1)] for i in (0, 1, nx-1, nx)]
    thicken(o, hem)
    if fringe:
        for a, b in ((ends[0], ends[1]), (ends[3], ends[2])):
            tassels(a, b, mat)
    return solid(o)


def tassels(edge, inner, mat, length=.07):
    vs, fs, uv = [], [], []
    for i in range(0, len(edge)-1):
        for f in (0, .5):
            p = edge[i].lerp(edge[i+1], f)
            d = (p-inner[i].lerp(inner[i+1], f)).normalized()
            d = (d*.4+Vector((RND.uniform(-.12, .12), RND.uniform(-.12, .12), -1))).normalized()
            s = d.orthogonal().normalized()
            t = d.cross(s)
            b0 = len(vs)
            for k, (q, r) in enumerate(((0, .0016), (.12, .0032), (.2, .0018), (.6, .0032), (1, .0036))):
                c = p+d*length*q*RND.uniform(.94, 1)
                for a in range(5):
                    e = 2*math.pi*a/5
                    vs.append(c+(s*math.cos(e)+t*math.sin(e))*r)
                    uv.append((a/40, q*.25))
            for k in range(4):
                for a in range(5):
                    fs.append((b0+k*5+a, b0+k*5+(a+1) % 5, b0+k*5+5+(a+1) % 5, b0+k*5+5+a))
    o = real.obj('fringe', vs, fs, mat, uv)
    if PART[0]:
        o['part'] = PART[0]
    return o


def made(w, l, zb, h, sheet_mat, pillow_mat, cover, rev, frame, n=2, euro=None, seed=1, extras=(), blanket=None, side=.30, foot=.0, y=0, start=None, mess=.03, skew=0, fold=.32, pr=2.0):
    """A whole made bed on top of `frame` (its collision parts)."""
    m = fitted(w, l, zb, h, sheet_mat, seed, y)
    zt = zb+h+.012
    S = [m]+[f for f in frame if f]
    P = pillows(n, w, l, zt, pillow_mat, S, y, euro)
    C = scatter(extras, zt, y+l/2-(.84 if euro else .76), S+P) if extras else []
    d = duvet(w, l, zt, cover, rev, S+P+C, side, foot, start, fold, seed, y=y, mess=mess, skew=skew, pr=pr) if cover else None
    if blanket:
        mat, yy, width, kw = blanket
        throw(w, zt+.06, yy, width, mat, S+[d], seed=seed, **kw)
    if d:
        cull(d, [m])
    for p in P:
        cull(p, S, .06)
    return zt


def slats(w, l, z, mat, y=0, n=13):
    for i in range(n):
        board((w, .07, .018), (RND.uniform(-.004, .004), y-l/2+.08+i*(l-.16)/(n-1), z-.009), mat, .002, grain=0)


def folded(w, d, t, layers, loc, mat, seed=0, rot=0, step=.018):
    """Blanket or towel folded over itself, folds to the front."""
    r = t/2
    run = d-2*r
    prof = []
    for k in range(layers):
        z = k*t
        fwd = k % 2 == 0
        n = max(3, round(run/step))
        ys = [-run/2+run*i/n for i in range(n+1)]
        ys = ys[::-1] if fwd else ys
        prof += [(q, z) for q in ys]
        if k < layers-1:
            s = -1 if fwd else 1
            prof += [(s*(run/2+r*math.sin(a)), z+r-r*math.cos(a)) for a in (math.pi*i/6 for i in range(1, 6))]
    arc = [0]
    for (a, b), (c, e) in zip(prof, prof[1:]):
        arc.append(arc[-1]+math.hypot(c-a, e-b))
    nx = round(w/step)
    vs, uv, fs = [], [], []
    for j, (q, z) in enumerate(prof):
        lay = min(layers-1, max(0, z/t))
        shift = .006*math.sin(lay*2.7+seed)
        for i in range(nx+1):
            x = w*(i/nx-.5)
            e = 1-(2*i/nx-1)**8
            sag = .0035*noise.noise(Vector((x*7, q*7, lay*1.7+seed)))
            vs.append((x*(1+.012*math.sin(lay*4+seed))+shift, q+.004*noise.noise(Vector((x*9, lay*2, seed))), z*(.86+.14*e)+sag*(1 if k else .3)))
            uv.append((x/mat['tu'], arc[j]/mat['tv']))
    for j in range(len(prof)-1):
        for i in range(nx):
            a = j*(nx+1)+i
            fs.append((a, a+1, a+nx+2, a+nx+1))
    o = real.obj('folded', vs, fs, mat, uv)
    if PART[0]:
        o['part'] = PART[0]
    m = o.modifiers.new('t', 'SOLIDIFY')
    m.thickness, m.offset = t*.82, 0
    b = o.modifiers.new('b', 'BEVEL')
    b.width, b.segments, b.limit_method = t*.2, 2, 'ANGLE'
    apply(o)
    o.data.shade_smooth()
    edges(o)
    return place(o, (loc[0], loc[1], loc[2]+t/2), (0, 0, rot))


def edges(o):
    """Give the cut edges of a thickened cloth their own flat mapping instead of one smeared thread."""
    me = o.data
    m = me.materials[0]
    lay = me.uv_layers.active.data
    for p in me.polygons:
        q = [lay[i].uv.copy() for i in p.loop_indices]
        a = abs(sum(q[i].x*q[i-1].y-q[i-1].x*q[i].y for i in range(len(q))))/2*m['tu']*m['tv']
        if a < p.area*.4:
            k = max(range(3), key=lambda i: abs(p.normal[i]))
            u, v = [(1, 2), (0, 2), (0, 1)][k]
            for i in p.loop_indices:
                c = me.vertices[me.loops[i].vertex_index].co
                lay[i].uv = (c[u]/m['tu'], c[v]/m['tv'])


def headboard_pad(w, h, t, loc, mat, style, piping=None, n=6):
    """Upholstered board standing in XZ; styles: tufted, channel, plain."""
    if style == 'channel':
        cw = w/n
        for i in range(n):
            cushion((cw+.002, h, t), (loc[0]-w/2+cw*(i+.5), loc[1], loc[2]), mat, r=min(t*.48, .04), step=.03, crown=t*.18, lump=.002, rot=(90, 0, 0), seed=i, name='channel')
        return
    cushion((w, h, t), loc, mat, r=t*.42, step=.013 if style == 'tufted' else .03, crown=.01, lump=.002, rot=(90, 0, 0), name='pad',
            tuft=(n, max(2, round(h/(w/n)*1.0)), t*.42) if style == 'tufted' else None, piping=piping)
