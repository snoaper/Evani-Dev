"""Dressing tables, benches, mirrors, lamps, loose bedding and baskets."""
from joinery import *
from storage import shirt

MODELS = {}


def model(id, title, *tags, seed=1):
    def reg(f):
        MODELS[id] = (f, title, ['bedroom', *tags], seed)
        return f
    return reg


def oval(a, b, n=72):
    return [(a*math.cos(2*math.pi*i/n), b*math.sin(2*math.pi*i/n)) for i in range(n)]


def cabriole(x, y, h, mat, sx, sy):
    """Curved leg with a pad foot, knee turned outwards along the diagonal."""
    n, k = 22, 14
    vs, fs, uv = [], [], []
    for i in range(n+1):
        t = i/n
        r = .019+.020*step_(t, .45, .92)-.004*step_(t, .05, .2)+.012*(1-step_(t, .0, .06))
        o = .028*math.sin((t-.18)*math.pi*1.15)*(.3+t)+.012*(1-step_(t, 0, .10))
        for j in range(k):
            a = 2*math.pi*j/k
            c = (abs(math.cos(a))**.8*math.copysign(1, math.cos(a)), abs(math.sin(a))**.8*math.copysign(1, math.sin(a)))
            vs.append((x+sx*o+r*c[0], y+sy*o+r*c[1], h*t))
            uv.append((t*h/mat['tu'], j/k*.3))
    for i in range(n):
        for j in range(k):
            fs.append((i*k+j, i*k+(j+1) % k, (i+1)*k+(j+1) % k, (i+1)*k+j))
    fs += [tuple(range(k))[::-1], tuple(n*k+j for j in range(k))]
    o = real.obj('cabriole', vs, fs, mat, uv)
    o.data.set_sharp_from_angle(angle=math.radians(50))
    return o


def step_(t, a, b):
    t = min(1, max(0, (t-a)/(b-a)))
    return t*t*(3-2*t)


@model('vanity-table-mirror', 'Painted dressing table with oval mirror', 'vanity', 'dressing-table', 'mirror', 'painted', 'french')
def vanity():
    m, b = PAINT('#e4dccd', 'cream-painted-wood'), BRASS()
    W_, D, H = 1.12, .46, .76
    # bow-fronted top
    top = [(-W_/2-.02, D/2+.01), (W_/2+.02, D/2+.01), (W_/2+.02, -D/2+.02)]
    top += [(x, -D/2-.022-.03*math.cos(math.pi*x/W_)) for x in ((W_/2+.0)*(1-2*i/30) for i in range(31))]+[(-W_/2-.02, -D/2+.02)]
    prism([(a, c) for a, c in top], .024, (0, 0, H-.012), m, (-90, 0, 0), bevel=.007, seg=3, grain=0, angle=25)
    board((W_-.06, .016, .13), (0, D/2-.03, H-.09), m, .001)
    for s in (-1, 1):
        board((.016, D-.08, .13), (s*(W_/2-.03), 0, H-.09), m, .001, grain=1)
        for y in (-1, 1):
            board((.05, .05, .16), (s*(W_/2-.035), y*(D/2-.035), H-.105), m, .004, grain=2)
            cabriole(s*(W_/2-.035), y*(D/2-.035), H-.18, m, s*.7, y*.7)
        board((.016, D-.08, .13), (s*.19, 0, H-.09), m, .001, grain=1)
    for z, h in ((H-.031, .014), (H-.15, .014)):
        board((W_-.11, .02, h), (0, -D/2+.028, z), m, .001)
    apron = [(-W_/2+.06, H-.143), (-W_/2+.06, H-.185)]+[(-W_/2+.06+(W_-.12)*t, H-.185+.022*math.sin(math.pi*t*3)**2+.008*math.sin(math.pi*t)) for t in (i/36 for i in range(1, 36))]+[(W_/2-.06, H-.185), (W_/2-.06, H-.143)]
    prism(apron, .016, (0, -D/2+.026, 0), m, bevel=.002, grain=0)
    for x in (-.19, .19):
        board((.020, .02, .118), (x, -D/2+.024, H-.09), m, .001, grain=2)
    k = 1
    for x, w in ((-.36, .316), (0, .356), (.36, .316)):
        drawer(f'drawer-{k}', x, -D/2+.012, H-.090, w, .096, D-.08, 'lip', m, lambda x, y, z: bail(x, y, z+.012, b, .065))
        k += 1
    # mirror on scrolled uprights
    for s in (-1, 1):
        lathe(rounded([(.018, 0), (.026, .006), (.018, .018), (.012, .05), (.017, .10), (.011, .18), (.015, .26), (.010, .31), (.017, .33), (.010, .35), (0, .356)], 3), (s*.275, D/2-.09, H), m, seg=24)
        board((.045, .16, .022), (s*.275, D/2-.10, H+.011), m, .006, grain=1)
        lathe([(0, 0), (.011, 0), (.011, .006), (.006, .010), (.006, .03)], (s*.29, D/2-.09, H+.27), b, (0, -90*s, 0), seg=20)
    board((.53, .022, .035), (0, D/2-.09, H+.035), m, .005)
    with part('mirror', (0, D/2-.09, H+.27)):
        a, c = .235, .30
        z = H+.36
        path = [(x, D/2-.105, z+q) for x, q in oval(a, c)]
        sweep(path, [(0, -.006), (0, .010), (-.006, .016), (-.014, .018), (-.022, .014), (-.028, .006), (-.034, .008), (-.038, .004), (-.038, -.006)], m, closed=True, up=(0, -1, 0))
        prism(oval(a+.004, c+.004), .004, (0, D/2-.106, z), MIRROR(), bevel=0)
        prism(oval(a+.03, c+.03), .006, (0, D/2-.097, z), m, bevel=.002)


@model('vanity-stool-velvet', 'Round velvet stool with brass base', 'stool', 'vanity', 'velvet', 'seat')
def stool():
    m, b = VELVET('blush-velvet', '#b5857a'), BRASS()
    R, H = .20, .46
    n = 26
    for i in range(n):
        a = 2*math.pi*i/n
        r = R-.02
        w = math.pi*r/n*1.10
        prof = [(0, .0), (w*.6, .004), (w*.95, .02), (w, .05), (w, .25), (w*.95, .285), (w*.6, .305), (0, .31)]
        lathe(rounded(prof, 3), (r*math.cos(a), r*math.sin(a), .045), m, seg=12, name='channel')
    lathe(rounded([(0, .10), (R-.01, .10), (R+.004, .115), (R+.008, .15), (R-.006, .185), (R-.05, .200), (.05, .206), (0, .207)], 4), (0, 0, H-.205), m, seg=64)
    t = tube([((R-.004)*math.cos(a), (R-.004)*math.sin(a), H-.106) for a in (2*math.pi*i/48 for i in range(48))], .0045, m, closed=True, seg=10)
    lathe([(0, 0), (R-.018, 0), (R-.012, .004), (R-.012, .036), (R-.018, .040), (R-.03, .046), (0, .046)], (0, 0, 0), b, seg=72)


@model('bench-tufted-linen', 'Tufted end-of-bed bench', 'bench', 'tufted', 'linen', 'seat')
def bench():
    m, w = LINEN('flax-linen', '#b7a88f'), OAK()
    W_, D, H = 1.30, .44, .48
    cushion((W_, D, .12), (0, 0, H-.06), m, r=.035, step=.014, crown=.016, lump=.002, tuft=(8, 3, .040), piping=m)
    cushion((W_-.012, D-.012, .06), (0, 0, H-.142), m, r=.010, step=.05, lump=.001)
    for s in (-1, 1):
        for y in (-1, 1):
            turned(s*(W_/2-.07), y*(D/2-.06), 0, H-.17, .034, w, 'leg', 30)
            for k in range(1):
                lathe([(.006, 0), (.005, .002), (0, .003)], (s*(W_/2-.07), y*(D/2-.06), H-.172), BRASS(), seg=10)
    for q in range(56):
        x = -W_/2+.012+q*(W_-.024)/55
        for y in (-1, 1):
            lathe([(.0052, 0), (.0045, .002), (.0025, .0034), (0, .0038)], (x, y*(D/2-.0055), H-.162), BRASS(), (90 if y < 0 else -90, 0, 0), seg=8)


@model('storage-ottoman-velvet', 'Velvet storage ottoman with lifting lid', 'ottoman', 'storage', 'velvet', 'seat')
def ottoman():
    m, b = VELVET('ink-velvet', '#2c3850'), BRASS()
    W_, D, H = .92, .46, .45
    t = .035
    for y in (-1, 1):
        cushion((W_, t, H-.15), (0, y*(D/2-t/2), .055+(H-.15)/2), m, r=.012, step=.03, lump=.0012)
    for x in (-1, 1):
        cushion((t, D-.02, H-.15), (x*(W_/2-t/2), 0, .055+(H-.15)/2), m, r=.012, step=.03, lump=.0012)
    board((W_-.05, D-.05, .012), (0, 0, .07), INSIDE(), .001)
    for x in (-1, 1):
        for y in (-1, 1):
            lathe([(.013, 0), (.015, .003), (.020, .058), (0, .058)], (x*(W_/2-.055), y*(D/2-.055), 0), b, seg=24)
    with part('lid', (0, D/2-.01, H-.093)):
        cushion((W_+.006, D+.006, .092), (0, 0, H-.045), m, r=.03, step=.013, crown=.014, lump=.0015, tuft=(6, 3, .024), piping=m)
        board((W_-.09, D-.09, .012), (0, 0, H-.096), INSIDE(), .002)


@model('cheval-mirror-mahogany', 'Mahogany cheval mirror', 'mirror', 'standing', 'mahogany', 'antique')
def cheval():
    m, b = MAHOGANY(), BRASS()
    W_, H = .60, 1.68
    zc = .96
    for s in (-1, 1):
        x = s*(W_/2+.055)
        turned(x, 0, .20, 1.10, .024, m, 'bed', 32)
        lathe(rounded([(.012, 0), (.021, .006), (.012, .014), (.018, .030), (.012, .048), (0, .054)], 3), (x, 0, 1.30), m, seg=28)
        board((.05, .05, .12), (x, 0, .17), m, .004, grain=2)
        # scrolled feet
        for y in (-1, 1):
            foot = [(0, .20), (.05, .185), (.10, .14), (.16, .07), (.215, .035), (.245, .040), (.262, .028), (.258, .006), (.235, 0), (.19, .004), (.13, .035), (.07, .085), (0, .11)]
            P = rounded([(a, c) for a, c in foot], 3)
            prism([(p, q) for p, q in P][::-1], .030, (x, 0, 0), m, (0, 0, 90 if y > 0 else -90), bevel=.005, seg=2, grain=0)
        lathe([(0, 0), (.013, 0), (.013, .008), (.007, .013), (.007, .022), (.014, .026), (.014, .034), (0, .038)], (x+s*.022, 0, zc), b, (0, 90*s, 0), seg=24)
        tube([(s*(W_/2-.01), 0, zc), (x, 0, zc)], .006, b, smooth=False)
    tube([(-W_/2-.055, 0, .20), (W_/2+.055, 0, .20)], .012, m, smooth=False, seg=18)
    with part('mirror', (0, 0, zc)):
        before = set(bpy.context.scene.objects)
        w, z0, z1 = W_/2-.02, .32, 1.42
        pts = [(-w, z0), (w, z0), (w, z1)]+[(w*math.cos(a), z1+.16*math.sin(a)) for a in (math.pi*i/28 for i in range(1, 28))]+[(-w, z1)]
        sweep([(x, 0, z) for x, z in pts], [(-.006, -.012), (-.006, .008), (0, .014), (.008, .016), (.016, .012), (.024, .012), (.030, .006), (.034, .006), (.034, -.012)], m, closed=True, up=(0, -1, 0))
        prism([(x*.97, z0+.02+(z-z0)*.975) for x, z in pts], .004, (0, -.001, 0), MIRROR(), bevel=.0008)
        prism([(x*.98, z0+.012+(z-z0)*.985) for x, z in pts], .008, (0, .009, 0), m, bevel=.001, grain=1)
        bpy.context.view_layer.update()
        R = Matrix.Translation((0, 0, zc)) @ Matrix.Rotation(math.radians(6), 4, 'X') @ Matrix.Translation((0, 0, -zc))
        for o in set(bpy.context.scene.objects)-before:
            o.matrix_world = R @ o.matrix_world


@model('floor-mirror-arched-brass', 'Arched brass floor mirror', 'mirror', 'leaning', 'brass', 'modern')
def arched():
    b = BRASS()
    w, z1 = .38, 1.32
    pts = [(-w, .0), (w, .0), (w, z1)]+[(w*math.cos(a), z1+w*math.sin(a)) for a in (math.pi*i/40 for i in range(1, 40))]+[(-w, z1)]
    R = (-7, 0, 0)
    objs = [sweep([(x, 0, z) for x, z in pts], [(0, -.018), (0, .014), (.0015, .016), (.0085, .016), (.010, .014), (.010, -.018)], b, closed=True, up=(0, -1, 0))]
    objs.append(prism([(x*.978, .009+z*.988) for x, z in pts], .005, (0, -.006, 0), MIRROR(), bevel=.0012))
    objs.append(prism([(x*.98, .008+z*.99) for x, z in pts], .009, (0, .008, 0), PLAIN('backing-board', '#4a4038', .85), bevel=.001))
    bpy.context.view_layer.update()
    M = Matrix.Rotation(math.radians(-7), 4, 'X')
    for o in objs:
        o.matrix_world = M @ o.matrix_world
    for s in (-1, 1):
        board((.05, .034, .006), (s*.25, 0, -.001), PLAIN('rubber', '#1a1a1a', .9), .002)


@model('bedside-lamp-ceramic', 'Ceramic bedside lamp with linen shade', 'lamp', 'light', 'ceramic', 'linen', 'bedside')
def lamp():
    c = use(sf.glaze('reactive-glaze', '#4f6f74', '#2a3436'))
    b, l = BRASS(), LINEN('shade-linen', '#e7dcc6')
    body = [(.052, 0), (.056, .004), (.058, .012), (.078, .045), (.094, .09), (.096, .125), (.084, .165), (.056, .20), (.034, .222), (.026, .238), (.027, .250), (.024, .254)]
    lathe(rounded(body, 5), (0, 0, .012), c, seg=72)
    lathe([(0, 0), (.060, 0), (.062, .002), (.062, .010), (.058, .013), (0, .013)], (0, 0, 0), b, seg=56)
    lathe([(.025, 0), (.025, .006), (.012, .010), (.009, .016), (.009, .05), (.017, .052), (.018, .056), (.018, .092), (.015, .094), (0, .094)], (0, 0, .264), b, seg=36)
    tube([(.018, 0, .335), (.028, 0, .335)], .0022, b, smooth=False)
    lathe([(0, 0), (.0055, 0), (.0055, .006), (0, .007)], (.028, 0, .335), b, (0, 90, 0), seg=14)
    lathe(rounded([(.013, 0), (.014, .015), (.022, .04), (.030, .065), (.028, .088), (.016, .104), (0, .108)], 4), (0, 0, .356), PLAIN('bulb', '#f4efe4', .35), seg=28)
    z0, z1, r0, r1 = .315, .545, .168, .128
    lathe([(r0, 0), (r1, z1-z0)], (0, 0, z0), l, seg=96, name='shade', caps=False)
    lathe([(r1-.0014, z1-z0), (r0-.0014, 0)], (0, 0, z0), PLAIN('shade-lining', '#f1ebdd', .8), seg=96, caps=False)
    for z, r in ((z0, r0), (z1, r1)):
        lathe([(r+.0006, -.0015), (r+.0018, 0), (r+.0018, .010), (r+.0006, .0115), (r-.003, .0115), (r-.003, -.0015), (r+.0006, -.0015)], (0, 0, z-(.0 if z < .4 else .010)), l, seg=96, caps=False)
    for k in range(3):
        a = 2*math.pi*k/3
        tube([(.010*math.cos(a), .010*math.sin(a), .480), (r1*.99*math.cos(a), r1*.99*math.sin(a), .535)], .0014, b, smooth=False, seg=8)
    lathe([(.004, 0), (.012, .002), (.012, .005), (.005, .008), (.008, .016), (.005, .024), (0, .026)], (0, 0, .478), b, seg=20)
    # harp and cable
    tube([(-.010, 0, .356), (-.036, 0, .385), (-.041, 0, .42), (-.028, 0, .465), (0, 0, .480), (.028, 0, .465), (.041, 0, .42), (.036, 0, .385), (.010, 0, .356)], .0015, b, seg=8)
    tube([(0, .055, .006), (.01, .10, .004), (-.03, .16, .003), (-.02, .23, .003), (.05, .27, .003), (.13, .26, .003)], .0028, CLOTH('braided-flex', '#8c7650', n=40, size=.02, rough=.7), seg=10)


@model('mattress-pocket-sprung', 'Tufted pocket-sprung mattress', 'mattress', 'bedding', 'ticking')
def mattress_only():
    top = CLOTH('mattress-damask', '#e8e4da', n=240, size=.24, slub=.1, damask=.86, rough=.6)
    side, tape = CLOTH('mattress-border', '#8f9297', n=100, size=.06, slub=.2, style='twill'), COTTON('tape', '#d8d2c4')
    W_, L, H = 1.35, 1.90, .27
    cushion((W_, L, H-.012), (0, 0, H/2), top, r=.040, step=.022, crown=.012, lump=.004, tuft=(6, 9, .034), piping=tape)
    for s in (-1, 1):
        board((W_-.09, .006, H-.10), (0, s*(L/2+.0005), H/2), side, .002, grain=0)
        board((.006, L-.09, H-.10), (s*(W_/2+.0005), 0, H/2), side, .002, grain=1)
        for y in (-.5, .5):
            # stitched-on handles
            tube([(s*(W_/2+.003), y-.12, H/2), (s*(W_/2+.012), y-.09, H/2), (s*(W_/2+.016), y, H/2-.004), (s*(W_/2+.012), y+.09, H/2), (s*(W_/2+.003), y+.12, H/2)], .008, tape, seg=10)
            for e in (-1, 1):
                board((.004, .045, .036), (s*(W_/2+.0045), y+e*.125, H/2), tape, .001, grain=1)
        for y in (-.75, -.25, .25, .75):
            lathe([(.011, 0), (.009, .0018), (.006, .001), (0, .0008)], (s*(W_/2+.0035), y, H/2), NICKEL(), (0, 90*s, 0), seg=20)


@model('pillow-stack-white', 'Two plump pillows, one on the other', 'pillow', 'bedding', 'cotton')
def pillow_stack():
    fl = board((1.4, 1.2, .05), (0, 0, -.025), PINE(), 0)
    c = COTTON()
    a = pillow(.74, .48, (0, 0, .12), (0, 0, 2), c, [fl], 1.0, step=.012)
    pillow(.74, .48, (.03, .015, .30), (3, 0, -7), c, [fl, a], 1.05, step=.012)
    bpy.data.objects.remove(fl)


@model('cushion-set-mixed', 'Four scatter cushions', 'cushion', 'pillow', 'velvet', 'linen', 'knit')
def cushions():
    fl = board((2.6, 1.6, .05), (0, 0, -.025), PINE(), 0)
    wall = board((2.6, .05, .8), (0, .38, .4), PINE(), 0)
    S = [fl, wall]
    for w, l, x, y, r, m in ((.55, .55, -.42, .16, 4, VELVET('forest-velvet', '#274536')), (.55, .55, .22, .16, -5, LINEN('oat-linen', '#cdbfa6')),
                             (.45, .45, -.12, -.06, -3, KNIT('cream-knit', '#d9cdb6', size=.20)), (.55, .33, .42, -.10, 6, CLOTH('stripe-linen', '#ddd5c4', n=128, size=.128, stripes=('#46597a', 16)))):
        S.append(pillow(w, l, (x, y, l*.5+.03), (68, 0, r), m, S, 1.0, step=.015, secs=1.1, welt=.0030))
    for o in (fl, wall):
        bpy.data.objects.remove(o)


@model('folded-blankets-stack', 'Stack of folded blankets and a quilt', 'blanket', 'bedding', 'folded', 'wool')
def blankets():
    z = 0
    for i, (m, t, n) in enumerate(((CLOTH('quilt-check', '#d9d0bd', n=160, size=.13, slub=.15, checks=('#8a3f38', 20), quilt=(4, .008, 'square', 4)), .034, 3), (KNIT('oatmeal-knit', '#b7a78e'), .026, 4),
                                   (WAFFLE('waffle-blue', '#8d9fb1'), .016, 4), (FLEECE('cream-sherpa', '#e2d7c4'), .034, 3), (CLOTH('herringbone-wool', '#5b5d60', style='twill', n=80, size=.10, slub=.4), .018, 4))):
        folded(.52-.012*i+RND.uniform(-.01, .01), .40-.008*i, t, n, (RND.uniform(-.008, .008), RND.uniform(-.008, .008), z), m, seed=i*3, rot=RND.uniform(-3, 3), step=.016)
        z += t*n*.985


@model('laundry-hamper-wicker', 'Woven willow laundry hamper with liner', 'hamper', 'laundry', 'basket', 'wicker')
def hamper():
    m = use(sf.willow('willow', '#a87b4b'))
    H, a, b, n = .56, .21, .16, 44

    def at(t, z, out=0):
        k = .86+.14*z/H
        c, s = math.cos(t), math.sin(t)
        p = 2/2.8
        x, y = a*k*math.copysign(abs(c)**p, c), b*k*math.copysign(abs(s)**p, s)
        q = Vector((x/a**2, y/b**2, 0)).normalized()
        return (x+q.x*out, y+q.y*out, z)
    for i in range(n):
        t = 2*math.pi*(i+.5)/n
        tube([at(t, z) for z in (.01, H*.33, H*.66, H-.004)], .0032, m, seg=6, name='stake')
    rows = 38
    for r in range(rows):
        z = .020+(H-.05)*r/(rows-1)
        wob = RND.uniform(-.0008, .0008)
        pts = []
        for i in range(3*n):
            # in front of one stake, behind the next, bending smoothly between them
            t = 2*math.pi*(i+.5)/(3*n)
            c = math.cos(math.pi*((i-1)/3+r))
            pts.append(at(t, z+wob+.0006*math.sin(i*1.1+r), math.copysign(abs(c)**.8, c)*.0062))
        tube(pts, .0058+RND.uniform(-.0004, .0004), m, seg=6, closed=True, smooth=False, name='weaver')
    # plaited rims and base
    for z, r in ((H-.012, .0075), (.006, .0065)):
        for ph in range(3):
            tube([at(2*math.pi*i/132, z+.0065*math.sin(2*math.pi*i/132*22+ph*2.094), .0065*math.cos(2*math.pi*i/132*22+ph*2.094)) for i in range(132)], r*.62, m, seg=6, closed=True, smooth=False)
    prism([at(2*math.pi*i/60, .012, -.004)[:2] for i in range(60)], .008, (0, 0, .012), m, (-90, 0, 0), bevel=.001, grain=0)
    for s in (-1, 1):
        x = at(0 if s > 0 else math.pi, H*.64)[0]
        for ph in range(2):
            tube([(x+s*(.006+.028*math.sin(math.pi*k/14))+.003*math.sin(k*1.4+ph*math.pi), .062*math.cos(math.pi*k/14), H*.62+.040*math.sin(math.pi*k/14)+.003*math.cos(k*1.4+ph*math.pi)) for k in range(15)], .0042, m, seg=8)
    # cotton liner folded over the rim
    c = COTTON('liner-cotton', '#e6dfd0')
    vs, fs, uv = [], [], []
    N = 176
    prof = [(-.012, .05), (-.012, H*.5), (-.012, H-.03), (-.011, H-.004), (-.004, H+.007), (.006, H+.0085), (.0150, H-.001), (.0185, H-.016)]
    prof += [(.0195+.0010*k, H-.016-.0135*k) for k in range(1, 8)]
    for j, (o, z) in enumerate(prof):
        fall = max(0, j-6)/8
        for i in range(N+1):
            t = 2*math.pi*(i % N)/N
            if j < 3:
                f = -abs(.0025*math.sin(t*17+.7*math.sin(t*5))+.004*math.sin(t*7+1))
            else:
                w = math.sin(t*19+1.3*math.sin(t*4)+.5*fall*math.sin(t*6))
                f = fall**1.2*(.0052*(w*.5+.5)**1.6+.002*math.sin(t*7+2))
            p = at(t, z, o+f)
            vs.append((p[0], p[1], z+fall**2*(.004*math.sin(t*5)+.0015*math.sin(t*19))))
            uv.append((i/N*1.2/c['tu'], sum(math.hypot(prof[k+1][0]-prof[k][0], prof[k+1][1]-prof[k][1]) for k in range(j))/c['tv']))
    for j in range(len(prof)-1):
        for i in range(N):
            q = j*(N+1)+i
            fs.append((q+1, q, q+N+1, q+N+2) if True else 0)
    o = real.obj('liner', vs, fs, c, uv)
    s = o.modifiers.new('t', 'SOLIDIFY')
    s.thickness = .0012
    apply(o)
    o.data.shade_smooth()


@model('valet-stand-walnut', 'Walnut valet stand with shirt', 'valet', 'clothes', 'walnut', 'stand')
def valet():
    m, b = WALNUT(), BRASS()
    H = 1.12
    for s in (-1, 1):
        board((.026, .34, .032), (s*.18, 0, .016+.004), m, .006, grain=1)
        tube([(s*.18, .04, .03), (s*.176, .055, .5), (s*.165, .06, H-.06)], .012, m, seg=18)
    for z, r in ((.14, .009), (.46, .009)):
        tube([(-.178, .046 if z < .3 else .054, z), (.178, .046 if z < .3 else .054, z)], r, m, smooth=False, seg=16)
    # shoe rest
    for y in (-.13, -.07):
        tube([(-.18, y, .055), (.18, y, .055)], .007, b, smooth=False, seg=14)
    # shoulder form and trouser bar
    form = [(-.225, H-.095), (-.21, H-.075), (-.12, H-.035), (-.04, H-.004), (0, H+.002), (.04, H-.004), (.12, H-.035), (.21, H-.075), (.225, H-.095), (.20, H-.092), (.11, H-.066), (0, H-.048), (-.11, H-.066), (-.20, H-.092)]
    prism(form[::-1], .038, (0, .05, 0), m, bevel=.011, seg=4, grain=0, angle=40)
    tube([(-.176, .02, H-.19), (.176, .02, H-.19)], .007, b, smooth=False, seg=14)
    for s in (-1, 1):
        tube([(s*.170, .058, H-.19), (s*.176, .02, H-.19)], .006, b, smooth=False)
    # tray
    board((.30, .12, .012), (0, -.078, .80), m, .003)
    for y in (-.135, -.021):
        board((.30, .006, .024), (0, y, .808), m, .002)
    for x in (-.155, .155):
        board((.010, .205, .024), (x, -.036, .808), m, .003, grain=1)
    # trousers folded over the bar
    t = CLOTH('charcoal-wool', '#3b3d42', style='twill', n=128, size=.10, slub=.2)

    # two legs pressed flat together, hems at the front, waistband behind
    def leg(r, short, name):
        def pose(u, v):
            s = v-.47
            wide = .74+.34*min(1, max(0, (v-.25)/.55))
            x = (u+.115)*wide-.105
            if abs(s) < math.pi*r/2:
                a = s/r
                return (x, .02+r*math.sin(a), H-.19+r*math.cos(a)), (0, math.sin(a), math.cos(a))
            k = 1 if s > 0 else -1
            d = abs(s)-math.pi*r/2
            soft = .0025*math.sin(u*26+d*7)*min(1, d*5)+.004*noise.noise(Vector((u*9, d*7, r*90)))*min(1, d*4)
            return (x, .02+k*(r+.0015+soft*(.4 if r < .015 else 1)), H-.19-d), (0, k, 0)
        o = sheet(.23, .94-short, .0125, t, pose, 0, name)
        thicken(o, .0042)
        # turn-up at the hem and band at the waist
        for v, tall in ((.021, .042), (.94-short-.019, .038)):
            c, _ = pose(0, v)
            k = -1 if v < .47 else 1
            w = .23*(.74 if k < 0 else 1.08)
            board((w+.003, .0075, tall), (.115*(.74 if k < 0 else 1.08)-.105, c[1]+k*.001, c[2]), t, .003, grain=2)
    leg(.0115, .014, 'inner')
    leg(.0185, 0, 'outer')


@model('jewellery-box-walnut', 'Walnut jewellery box, lid open', 'jewellery', 'box', 'walnut', 'velvet')
def jewel():
    m, b, v = WALNUT(), BRASS(), VELVET('claret-velvet', '#5d1f2b')
    W_, D, H = .28, .19, .115
    t = .009
    for s in (-1, 1):
        board((W_, t, H), (0, s*(D/2-t/2), H/2+.006), m, .0015, grain=0)
        board((t, D-2*t, H), (s*(W_/2-t/2), 0, H/2+.006), m, .001, grain=1)
        for y in (-1, 1):
            board((.03, .03, .008), (s*(W_/2-.02), y*(D/2-.02), .004), m, .002)
    board((W_-.01, D-.01, .006), (0, 0, .012), m, .001)
    top = H+.006
    # lined tray: ring rolls on the left, wells on the right
    board((W_-2*t, D-2*t, .003), (0, 0, top-.030), v, .0005)
    for k in range(6):
        cushion((.10, .0215, .024), (-W_/2+t+.052, -D/2+t+.0145+k*.0285, top-.018), v, r=.0098, step=.012, lump=.0006, seed=k)
    for x in (-.016, .056, .1295):
        board((.0035, D-2*t, .024), (x, 0, top-.018), v, .001, grain=1)
    board((.144, .0035, .024), (.057, .004, top-.018), v, .001)
    ring = [(.0085*math.cos(a), .0085*math.sin(a)) for a in (2*math.pi*i/32 for i in range(32))]
    for k, x in ((1, -.10), (3, -.075), (4, -.11)):
        y = -D/2+t+.0145+(k+.5)*.0285
        tube([(x, y+p, top-.012+q) for p, q in ring], .0011, b, closed=True, seg=10)
        lathe([(0, 0), (.0022, .0018), (.0030, .0032), (.0021, .0042), (0, .0044)], (x, y, top-.004), PLAIN(f'stone-{k}', ('#8fb7c9', '#a5333f', '#3f7f5c')[k//2], .05), seg=8, smooth_angle=5)
    # string of pearls in the front well
    P = [(.057+.026*math.cos(a)*(1+.18*math.sin(3*a)), -.045+.024*math.sin(a), top-.026) for a in (2*math.pi*i/34 for i in range(34))]
    for p in P:
        lathe(rounded([(0, 0), (.0020, .0009), (.00235, .00235), (.0020, .0038), (0, .0047)], 2), p, PLAIN('pearl', '#ece6dc', .18), seg=12)
    keyhole(0, -D/2, H*.72, b)
    with part('drawer', (0, -D/2, .034)):
        front(0, -D/2-.0035, .036, W_-.030, .040, 'flat', m, .004)
        knob(0, -D/2-.0035, .036, b, .006)
    with part('lid', (0, D/2, top)):
        before = set(bpy.context.scene.objects)
        z = top
        for s in (-1, 1):
            board((W_, t, .022), (0, s*(D/2-t/2), z+.0115), m, .0015, grain=0)
            board((t, D-2*t, .022), (s*(W_/2-t/2), 0, z+.0115), m, .001, grain=1)
        board((W_+.006, D+.006, .008), (0, 0, z+.026), m, .0025)
        board((W_-.05, D-.05, .003), (0, 0, z+.0195), MIRROR(), .0005)
        sweep([(-W_/2+.024, -D/2+.024, z+.0185), (W_/2-.024, -D/2+.024, z+.0185), (W_/2-.024, D/2-.024, z+.0185), (-W_/2+.024, D/2-.024, z+.0185)], [(0, 0), (0, -.003), (-.015, -.003), (-.015, 0)], v, closed=True)
        for x in (-.09, .09):
            board((.022, .001, .011), (x, D/2+.0007, z+.008), b, .0003)
            lathe([(.0018, 0), (.0018, .022)], (x-.011, D/2+.0015, z), b, (0, 90, 0), seg=10)
        bpy.context.view_layer.update()
        o0 = Vector((0, D/2, z))
        R = Matrix.Translation(o0) @ Matrix.Rotation(math.radians(-104), 4, 'X') @ Matrix.Translation(-o0)
        for o in set(bpy.context.scene.objects)-before:
            o.matrix_world = R @ o.matrix_world


@model('alarm-clock-twin-bell', 'Twin-bell alarm clock', 'clock', 'alarm', 'bedside', 'brass')
def clock():
    e, b, k = METAL('green-enamel', '#2f4f43', .24, .03, metallic=0.), BRASS(), PLAIN('clock-black', '#14130f', .4)
    R, z = .052, .072
    f = (90, 0, 0)
    lathe(rounded([(0, 0), (R*.86, 0), (R*.985, .006), (R, .016), (R, .034), (R*.98, .042)], 3), (0, .024, z), e, f, seg=144)
    lathe([(R*.90, .040), (R*.98, .040), (R*1.03, .043), (R*1.03, .048), (R*.985, .052), (R*.93, .051), (R*.90, .046)], (0, .024, z), b, f, seg=144, caps=False)
    dial = PLAIN('dial', '#efe8d6', .55)
    lathe([(0, .0425), (R*.93, .0425)], (0, .024, z), dial, f, seg=128, caps=False)
    y = .024-.0428
    for i in range(60):
        a = 2*math.pi*i/60
        big = i % 5 == 0
        l = .0045 if big else .0022
        r = R*.86-l/2
        board((.0012 if big else .0005, .0003, l), (r*math.sin(a), y, z+r*math.cos(a)), k, 0, (0, math.degrees(a), 0))
    # numerals drawn as strokes on a 2x4 grid
    G = {'0': [(0, 0), (2, 0), (2, 4), (0, 4), (0, 0)], '1': [(0, 3), (1, 4), (1, 0)], '2': [(0, 4), (2, 4), (2, 2), (0, 0), (2, 0)], '3': [(0, 4), (2, 4), (1, 2.3), (2, 1.6), (2, 0), (0, 0)],
         '4': [(1.5, 0), (1.5, 4), (0, 1.3), (2.2, 1.3)], '5': [(2, 4), (0, 4), (0, 2.3), (2, 2.3), (2, 0), (0, 0)], '6': [(2, 4), (0, 2), (0, 0), (2, 0), (2, 2), (0, 2)], '7': [(0, 4), (2, 4), (.7, 0)],
         '8': [(0, 0), (2, 0), (2, 4), (0, 4), (0, 0), (0, 2), (2, 2)], '9': [(0, 0), (2, 2), (2, 4), (0, 4), (0, 2), (2, 2)]}
    s = .00165
    for h in range(1, 13):
        a = 2*math.pi*h/12
        cx, cz = R*.655*math.sin(a), z+R*.655*math.cos(a)
        t = str(h)
        for j, ch in enumerate(t):
            ox = (j-(len(t)-1)/2)*3*s*.95-s
            tube([(cx+ox+p*s, y-.0002, cz+(q-2)*s) for p, q in G[ch]], .00042, k, seg=5, smooth=False)
    for deg, l, w, dy in ((305, .024, .0026, .0012), (50, .036, .0019, .0020), (180, .015, .0012, .0008)):
        a = math.radians(deg)
        prism([(-w/2, -.006), (w/2, -.006), (w*.62, l*.7), (0, l), (-w*.62, l*.7)], .0005, (0, y-dy, z), k, (0, deg, 0), bevel=0)
    lathe([(0, 0), (.0028, 0), (.0028, .003), (0, .0036)], (0, y, z), b, f, seg=20)
    lathe([(0, .0505), (R*.93, .0495)], (0, .024, z), PLAIN('clock-glass', '#ffffff', .02, glass=1.), f, seg=96, caps=False)
    for q in (-1, 1):
        # bells, posts, feet
        lathe(rounded([(0, .020), (.010, .0195), (.020, .015), (.0255, .006), (.0262, 0), (.0250, 0), (.019, .013), (.010, .0175), (0, .018)], 2), (q*.031, .004, z+R+.006), b, (0, q*24, 0), seg=88)
        tube([(q*.024, .004, z+R*.86), (q*.0385, .004, z+R+.026)], .0016, b, smooth=False, seg=10)
        lathe([(0, 0), (.003, .0008), (.003, .003), (0, .004)], (q*.0390, .004, z+R+.0255), b, (0, q*24, 0), seg=16)
        lathe(rounded([(.0025, 0), (.0045, .004), (.0035, .012), (.0045, .026), (.003, .030)], 2), (q*.044, .004, 0), b, (0, -q*26, 0), seg=18)
    tube([(0, .004, z+R-.002), (0, .004, z+R+.021)], .0011, b, smooth=False)
    lathe([(0, 0), (.0035, 0), (.0035, .013), (0, .013)], (-.0065, .004, z+R+.022), b, (0, 90, 0), seg=16)
    tube([(-.026, .004, z+R+.030), (-.022, .004, z+R+.044), (0, .004, z+R+.050), (.022, .004, z+R+.044), (.026, .004, z+R+.030)], .0018, b, seg=10)
    # back: two winding keys with wings, a setting knob, an on-off lever and four case screws
    for x in (-.018, .018):
        lathe([(.0045, 0), (.0045, .0012), (.0020, .0016), (.0020, .0085), (0, .0090)], (x, .024, z+.012), b, (-90, 0, 0), seg=24)
        wing = [(.0105*math.cos(q)*abs(math.cos(q))**.6, .0050*math.sin(q)*(.45+.55*abs(math.cos(q)))) for q in (2*math.pi*i/40 for i in range(40))]
        prism([(p, r) for p, r in wing], .0014, (x, .0315, z+.012), b, (0, 25 if x < 0 else -40, 0), bevel=.0004, seg=2)
    lathe(rounded([(.0050, 0), (.0050, .0010), (.0022, .0014), (.0022, .0050), (.0058, .0052), (.0062, .0062), (.0062, .0095), (.0055, .0105), (0, .0108)], 2), (0, .024, z-.022), b, (-90, 0, 0), seg=32)
    board((.0100, .0016, .0024), (0, .0250, z+.034), k, .0004)
    board((.0022, .0060, .0030), (.0025, .0270, z+.034), b, .0006)
    for q in (45, 135, 225, 315):
        w = math.radians(q)
        lathe([(.0021, 0), (.0019, .0006), (.0011, .0009), (0, .0010)], (R*.80*math.cos(w), .024, z+R*.80*math.sin(w)), NICKEL(), (-90, 0, 0), seg=16)
