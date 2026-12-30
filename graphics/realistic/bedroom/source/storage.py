"""Dressers, wardrobes, chests and nightstands. Every door and drawer opens."""
from joinery import *

MODELS = {}


def model(id, title, *tags, seed=1):
    def reg(f):
        MODELS[id] = (f, title, ['bedroom', 'storage', *tags], seed)
        return f
    return reg


def grid(w, y, zs, cols, depth, style, mat, pull, gap=.003, wood=None, x0=0, first=1, t=.02):
    """Rows of drawers between the heights in `zs`; `cols` is the count per row."""
    k = first
    for i, n in enumerate(cols):
        z0, z1 = zs[i], zs[i+1]
        cw = w/n
        for c in range(n):
            drawer(f'drawer-{k}', x0-w/2+cw*(c+.5), y, (z0+z1)/2, cw-2*gap, z1-z0-2*gap, depth, style, mat, pull, t, wood)
            k += 1


@model('dresser-midcentury-walnut', 'Mid-century walnut dresser', 'dresser', 'walnut', 'midcentury', 'drawers')
def dresser_mid():
    m, b = WALNUT(), BRASS()
    W_, D, z0, H = 1.52, .46, .20, .78
    carcass(W_, D, z0, H, m, .022)
    board((W_, .018, .022), (0, -D/2+.009, H-.011), m, .003)
    for x in (-W_/6, W_/6):
        board((.018, D-.012, H-z0-.044), (x, .001, (H+z0)/2), m, .001, grain=2)
    w3 = (W_-.044-.036)/3
    k = 1
    for c in (-1, 0, 1):
        zs = [z0+.022+i*(H-z0-.044)/3 for i in range(4)]
        for i in range(3):
            def pull(x, y, z):
                # scooped timber lip with a brass inlay
                board((w3*.42, .010, .016), (x, y-.004, z+(zs[1]-zs[0])/2-.012), m, .005, grain=0)
                board((w3*.42, .002, .003), (x, y-.0092, z+(zs[1]-zs[0])/2-.012), b, .0006)
            drawer(f'drawer-{k}', c*(w3+.018), -D/2+.004, (zs[i]+zs[i+1])/2, w3-.005, zs[1]-zs[0]-.005, D-.02, 'flat', m, pull)
            k += 1
    for x in (-1, 1):
        for y in (-1, 1):
            taper(x*(W_/2-.13), y*(D/2-.08), z0-.02, z0-.02, .036, .020, m, (x*.05, y*.02), True)
            lathe([(.0102, 0), (.0118, .002), (.0135, .028), (.0115, .028)], (x*(W_/2-.13+.05), y*(D/2-.08+.02), 0), b, seg=24)
        board((.045, D-.12, .022), (x*(W_/2-.13), 0, z0-.011), m, .005, grain=1)
    board((W_-.3, .045, .022), (0, 0, z0-.011), m, .005)


@model('chest-drawers-oak-tall', 'Tall oak chest of five drawers', 'chest', 'oak', 'drawers', 'tallboy')
def chest_oak():
    m, b = OAK(), IRON()
    W_, D, H = .86, .46, 1.18
    carcass(W_, D, .10, H-.03, m, .022, top=False)
    board((W_+.05, D+.035, .028), (0, -.006, H-.014), m, .007)
    sweep(three_sides(W_, D, H-.046), [(0, 0), (.004, 0), (.006, .008), (.013, .012), (.015, .018), (0, .018)], m)
    sweep(three_sides(W_, D, 0), scaled(BASE, 1, 1.3), m)
    zs = [.125, .36, .575, .775, .955, 1.12]
    for z in zs[1:-1]:
        board((W_-.044, .02, .016), (0, -D/2+.012, z), m, .001)
    board((W_-.044, .022, .034), (0, -D/2+.012, 1.133), m, .001)
    grid(W_-.044, -D/2+.001, zs, [1, 1, 1, 1, 2], D-.03, 'lip', m, lambda x, y, z: [cup(x+s, y, z, b, .095) for s in ((-.21, .21) if abs(x) < .01 else (0,))], gap=.0105)
    board((.018, .02, .15), (0, -D/2+.012, (zs[4]+zs[5])/2), m, .001, grain=2)


@model('dresser-shaker-white', 'White shaker dresser with oak top', 'dresser', 'painted', 'shaker', 'drawers')
def dresser_shaker():
    m, o = PAINT(), OAK()
    W_, D, H = 1.42, .48, .86
    carcass(W_, D, .09, H-.03, m, .022, top=False)
    board((W_+.04, D+.03, .03), (0, -.005, H-.015), o, .004)
    for x in (-1, 1):
        board((.05, .024, H-.03), (x*(W_/2-.025), -D/2-.002, (H-.03)/2), m, .003, grain=2)
        board((.05, .05, .10), (x*(W_/2-.025), D/2-.03, .05), m, .003, grain=2)
        # recessed end panel
        for y in (-D/2+.035, D/2-.03):
            board((.012, .06, H-.12), (x*(W_/2+.006), y, (H+.06)/2), m, .002, grain=2)
        for z in (.13, H-.07):
            board((.012, D-.125, .075), (x*(W_/2+.006), 0, z), m, .002, grain=1)
    arch = [(-W_/2+.05, .09), (-W_/2+.05, .02)]+[(-W_/2+.05+.09*(1-math.cos(a)), .02+.05*math.sin(a)) for a in (math.pi/2*i/8 for i in range(1, 9))]
    arch += [(-x, z) for x, z in arch[::-1]]
    prism(arch[::-1], .02, (0, -D/2+.008, 0), m, bevel=.002, grain=0)
    zs = [.105, .355, .59, .80]
    board((W_-.1, .024, .040), (0, -D/2+.006, .811), m, .002)
    for x in (-1, 1):
        board((.018, .020, .19), (x*(W_-.10)/6, -D/2+.012, .695), m, .001, grain=2)
    for z in zs[1:-1]:
        board((W_-.1, .02, .018), (0, -D/2+.012, z), m, .001)
    board((.03, .02, .49), (0, -D/2+.012, .345), m, .001, grain=2)
    grid(W_-.10, -D/2-.004, zs, [2, 2, 3], D-.04, 'shaker', m, lambda x, y, z: knob(x, y, z, NICKEL(), .016), gap=.011)


@model('campaign-chest-brass', 'Teak campaign chest with brass corners', 'chest', 'campaign', 'teak', 'brass', 'antique')
def campaign():
    m, b = TEAK(), BRASS()
    W_, D, H = .98, .48, .98
    for z0, z1 in ((.10, .54), (.545, H)):
        carcass(W_, D, z0, z1, m, .022)
        for x in (-1, 1):
            for z in (z0, z1):
                s = 1 if z == z0 else -1
                board((.055, .0016, .022), (x*(W_/2-.0275), -D/2-.0006, z+s*.011), b, .0004)
                board((.022, .0016, .055), (x*(W_/2-.011), -D/2-.0007, z+s*.0275), b, .0004)
                board((.0016, .055, .022), (x*(W_/2+.0006), -D/2+.0275, z+s*.011), b, .0004)
                board((.0016, .022, .055), (x*(W_/2+.0007), -D/2+.011, z+s*.0275), b, .0004)
                for q in (.018, .042):
                    lathe([(.0032, 0), (.0024, .0007), (0, .0009)], (x*(W_/2-q), -D/2-.0014, z+s*.011), b, (90, 0, 0), seg=12)
        # side carrying handles
        for x in (-1, 1):
            zc = (z0+z1)/2+.05
            board((.003, .13, .035), (x*(W_/2+.0015), 0, zc), b, .001)
            tube([(x*(W_/2+.004), -.05, zc), (x*(W_/2+.022), -.048, zc-.008), (x*(W_/2+.024), -.03, zc-.032), (x*(W_/2+.024), .03, zc-.032), (x*(W_/2+.022), .048, zc-.008), (x*(W_/2+.004), .05, zc)], .0045, b, seg=12)

    def pull(x, y, z):
        w = .36 if abs(x) < .01 else 0
        for s in ((-w/2-.05, w/2+.05) if w else (0,)):
            # recessed military handle
            board((.10, .0016, .046), (x+s, y-.0006, z), b, .0005)
            board((.082, .0012, .030), (x+s, y-.0016, z), PLAIN('brass-shadow', '#4a3719', .5, .8), .0003)
            tube([(x+s-.034, y-.002, z+.010), (x+s-.034, y-.0045, z-.009), (x+s+.034, y-.0045, z-.009), (x+s+.034, y-.002, z+.010)], .0026, b, smooth=False, seg=12)
        if w:
            keyhole(x, y, z+.05, b)
    grid(W_-.044, -D/2, [.122, .325, .518], [1, 1], D-.02, 'flat', m, pull, gap=.002)
    grid(W_-.044, -D/2, [.567, .775, .958], [1, 2], D-.02, 'flat', m, pull, gap=.002, first=3)
    for x in (-1, 1):
        for y in (-1, 1):
            turned(x*(W_/2-.07), y*(D/2-.07), 0, .10, .038, m, 'bun')


@model('lingerie-chest-cherry', 'Cherry lingerie chest', 'chest', 'cherry', 'narrow', 'drawers', 'traditional')
def lingerie():
    m, b = CHERRY(), BRASS()
    W_, D, H = .56, .42, 1.34
    carcass(W_, D, .13, H-.05, m, .022, top=False)
    sweep(three_sides(W_, D, H-.062), scaled(CROWN, .62), m)
    board((W_, .018, .050), (0, D/2-.009, H-.044), m, .001)
    board((W_+.075, D+.045, .02), (0, -.012, H-.010), m, .006)
    for x in (-1, 1):
        # reeded quarter columns
        for k in range(4):
            a = math.radians(-90+(k+.5)*22.5)
            tube([(x*(W_/2-.012+.013*math.cos(a)), -D/2+.012+.013*math.sin(a), .16), (x*(W_/2-.012+.013*math.cos(a)), -D/2+.012+.013*math.sin(a), H-.075)], .0036, m, smooth=False, seg=8)
    sweep(three_sides(W_, D, .10), [(0, 0), (.016, 0), (.018, .010), (.014, .022), (.006, .032), (0, .034)], m)
    n = 7
    for s in (-1, 1):
        foot = [(0, .10), (.12, .10), (.115, .082), (.085, .075), (.065, .055), (.055, .025), (.06, 0), (.012, 0), (.004, .04)]
        prism([(s*(W_/2+.012-a), c) for a, c in (foot if s < 0 else foot[::-1])], .024, (0, -D/2-.004, 0), m, bevel=.004, seg=2, grain=0)
        prism([(-s*(-(D/2+.012)+a), c) for a, c in (foot[::-1] if s < 0 else foot)], .024, (s*(W_/2+.004), 0, 0), m, (0, 0, 90), bevel=.004, seg=2, grain=0)
        board((.03, .03, .10), (s*(W_/2-.03), D/2-.03, .05), m, .003, grain=2)
    zs = [.152+(H-.152-.075)*(1-(1-i/n)**1.12) for i in range(n+1)]
    for z in zs[1:-1]:
        board((W_-.044, .02, .012), (0, -D/2+.012, z), m, .001)
    board((W_-.044, .022, .03), (0, -D/2+.012, H-.062), m, .001)
    grid(W_-.052, -D/2+.001, zs, [1]*n, D-.03, 'lip', m, lambda x, y, z: bail(x, y, z+.012, b, .07), gap=.0085)


def hanger(x, y, z, turn, wood):
    ca, sa = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    k = lambda u, v: (x+u*sa, y+u*ca, z+v)
    tube([k(.0, -.062), k(0, -.022), k(.012, -.012), k(.018, .004), k(.008, .018), k(-.010, .017), k(-.016, .004)], .0017, NICKEL(), seg=8)
    tube([k(-.21, -.135), k(-.12, -.092), k(0, -.066), k(.12, -.092), k(.21, -.135)], .0085, wood, seg=12)
    tube([k(-.205, -.137), k(.205, -.137)], .0052, wood, smooth=False, seg=10)


def shirt(x, y, z, mat, solid_=None, long=.62, seed=0):
    """Garment hanging from a hanger along Y: two draped faces with folds."""
    vs, fs, uv = [], [], []
    nu, nv = 48, 38
    for j in range(nv+1):
        # the first rows close over the hanger as the shoulder line
        t = max(0, (j-4)/(nv-4))
        shut = math.sin(min(j, 4)/4*math.pi/2)
        lift = .013*math.cos(min(j, 4)/4*math.pi/2)
        zz = z-.075-long*t
        for i in range(nu):
            a = 2*math.pi*i/nu
            c, s = math.cos(a), math.sin(a)
            half = .225+.03*t
            yy = half*abs(c)
            drop = (.22*yy+.26*max(0, yy-.12)-.011)*(1-t)-lift
            thick = (.019+.023*min(1, t*4))*(1+.35*min(1, .2+t*5)*math.sin(3*a+seed))
            fold = .012*min(1, t*2.2)*math.sin(9*c+seed+2*t)+.006*math.sin(17*c+seed*2)*t
            q = half*c
            vs.append((x+((math.copysign(abs(s)**.7, s)*thick+fold)*shut), y+q, zz+.004*(1-t)-drop+.006*math.sin(5*c+seed)*t))
            uv.append((i/nu*1.0/mat['tu'], long*t/mat['tv']))
    for j in range(nv):
        for i in range(nu):
            k = (i+1) % nu
            fs.append((j*nu+i, (j+1)*nu+i, (j+1)*nu+k, j*nu+k))
    o = real.obj('garment', vs, fs, mat)
    lay = o.data.uv_layers.new(name='UVMap')
    for p in o.data.polygons:
        wrap = {vs_i % nu for vs_i in p.vertices} >= {0, nu-1}
        for li in p.loop_indices:
            v = o.data.loops[li].vertex_index
            u, w = uv[v]
            lay.data[li].uv = (u+(1/mat['tu'] if wrap and v % nu == 0 else 0), w)
    if PART[0]:
        o['part'] = PART[0]
    m = o.modifiers.new('t', 'SOLIDIFY')
    m.thickness = .002
    apply(o)
    o.data.shade_smooth()
    # crumple the body a little, more towards the hem
    for v in o.data.vertices:
        t = (z-v.co.z)/long
        q = Vector((v.co.x*9, v.co.y*7, v.co.z*5+seed))
        v.co.x += .007*noise.noise(q)*min(1, t*2)+.0035*noise.noise(q*2.7)
    # sleeves: flattened tubes creased at the elbow, with cuffs
    for s in (-1, 1):
        n, k = 44, 18
        vs, fs, uv = [], [], []
        for i in range(n+1):
            t = i/n
            cuff = t > .90
            cy = y+s*(.205+.034*math.sin(min(1, t*3)*math.pi/2)-.022*t+.006*math.sin(t*5+seed))
            cz = z-.122-.028*(1-math.cos(min(1, t*4)*math.pi/2))-t*.53
            cx = x+.010*math.sin(seed+t*2.4)
            wide, thin = .064-.022*t, .021-.007*t
            if cuff:
                wide, thin = .047, .0125
            dome = math.sin(min(1, .12+t/.07)*math.pi/2)
            wide, thin = wide*dome*(1+.25*max(0, 1-t*4)), thin*dome
            fold = (1-abs(((t*9+seed) % 1)*2-1))**2*(.0045 if .32 < t < .72 else .0015)*(0 if cuff else 1)
            for j in range(k):
                a = 2*math.pi*j/k
                c, e = math.cos(a), math.sin(a)
                w = .006*noise.noise(Vector((c*1.5, t*13, seed+s)))*(0 if cuff else 1)
                vs.append((cx+math.copysign(abs(c)**.8, c)*(wide*.5+w), cy+e*(thin+w+fold*(1+c)), cz+.006*c*math.sin(t*20+seed)*(0 if cuff else 1)))
                uv.append((j/k*.14/mat['tu'], t*.53/mat['tv']))
        for i in range(n):
            for j in range(k):
                fs.append((i*k+j, i*k+(j+1) % k, (i+1)*k+(j+1) % k, (i+1)*k+j))
        fs.append(tuple(range(k))[::-1])
        fs.append(tuple(n*k+j for j in range(k)))
        w = real.obj('sleeve', vs, fs, mat, uv)
        if PART[0]:
            w['part'] = PART[0]
        lathe([(.0045, 0), (.0045, .0012), (.003, .0016), (0, .0010)], (x+.012, y+s*.232, z-.665), PLAIN('shirt-button', '#e9e4d8', .3), (90 if s < 0 else -90, 0, 0), seg=10)
    # collar: a stand with a turned-down leaf
    for lift, out, hgt in ((.0, .0, .030), (.004, .006, -.036)):
        vs, fs, uv = [], [], []
        N = 28
        for i in range(N+1):
            a = .16+(2*math.pi-.32)*i/N
            tip = max(0, 1-min(i, N-i)/6)*(hgt < 0)
            for q in (0, 1):
                r = 1+(out+.012*q*(hgt < 0))/.05
                vs.append((x+.034*r*math.cos(a), y+.062*r*math.sin(a), z-.076+.030*(hgt < 0)+lift+hgt*q-.016*tip*q-.014*math.cos(a)))
                uv.append((i/N*.4/mat['tu'], q*.035/mat['tv']))
        for i in range(N):
            fs.append((2*i, 2*i+2, 2*i+3, 2*i+1))
        w = real.obj('collar', vs, fs, mat, uv)
        if PART[0]:
            w['part'] = PART[0]
        m = w.modifiers.new('t', 'SOLIDIFY')
        m.thickness = .0022
        apply(w)
        w.data.shade_smooth()
    return o


@model('wardrobe-armoire-walnut', 'Walnut armoire with panelled doors', 'wardrobe', 'armoire', 'walnut', 'traditional')
def armoire():
    m, b = WALNUT(), BRASS()
    W_, D, H = 1.22, .60, 2.04
    y0 = -D/2
    carcass(W_, D, .12, H-.04, m, .025, back=INSIDE())
    sweep(three_sides(W_, D, H-.10), scaled(CROWN, 1.55), m)
    board((W_, .020, .062), (0, D/2-.010, H-.030), m, .001)
    board((W_+.14, D+.07, .012), (0, -.035, H+.004), m, .003)
    sweep(three_sides(W_, D, .0), scaled(BASE, 1.25, 1.45), m)
    for x in (-1, 1):
        board((.055, .022, H-.24), (x*(W_/2-.0275), y0-.004, H/2+.01), m, .003, grain=2)
    for z, h in ((.415, .028), (H-.125, .05), (.145, .03)):
        board((W_-.11, .022, h), (0, y0-.004, z), m, .002)
    w = (W_-.11)/2
    for s in (-1, 1):
        door(f"door-{'left' if s < 0 else 'right'}", s*w/2, y0-.012, (.43+H-.15)/2, w-.004, H-.15-.43-.004, 'raised', m, s, lambda x, y, z, s=s: (knob(x, y, z-.05, b, .013), keyhole(x, y, z-.13, b)), .024, rails=(.40,), stile=.075)
    board((.03, .012, H-.60), (.0, y0-.016, (.43+H-.15)/2), m, .004, grain=2)
    drawer('drawer-1', 0, y0-.012, .28, W_-.114, .236, D-.05, 'raised', m, lambda x, y, z: [bail(x+q, y, z+.01, b, .08) for q in (-.29, .29)], stile=.05)
    tube([(-W_/2+.02, 0, H-.20), (W_/2-.02, 0, H-.20)], .0125, b, smooth=False, seg=20)
    board((W_-.05, D-.05, .018), (0, 0, .415), INSIDE(), .002)


@model('wardrobe-sliding-mirror', 'Sliding wardrobe with mirror door', 'wardrobe', 'sliding', 'mirror', 'modern')
def sliding():
    m, a, d = OAK(), PLAIN('champagne-aluminium', '#c9bfae', .33, 1.), PLAIN('warm-grey-lacquer', '#c9c5bc', .2)
    W_, D, H = 1.8, .64, 2.10
    y0 = -D/2
    carcass(W_, D, .06, H, m, .022, back=INSIDE())
    board((W_-.05, .02, .06), (0, y0+.05, .03), m, .002)
    for z in (H-.045, .087):
        board((W_-.044, .075, .008), (0, y0+.045, z), a, .001)
        for y in (.012, .045, .078):
            board((W_-.044, .003, .022), (0, y0+y, z+(.004 if z < 1 else -.012)), a, .0006)
    board((.02, D-.10, H-.10), (0, .045, H/2+.02), m, .001, grain=2)
    w, h, z = W_/2+.005, H-.135, (H+.045)/2
    for s, y, n in ((-1, y0+.022, 'left'), (1, y0+.056, 'right')):
        x = s*(W_/4-.012)
        with part(f'sliding-door-{n}', (x, y, z)):
            for k in (-1, 1):
                board((.028, .026, h), (x+k*(w/2-.014), y, z), a, .003, grain=2)
                board((.006, .012, h-.02), (x+k*(w/2-.031), y-.007, z), a, .002, grain=2)
            for k in (-1, 1):
                board((w-.056, .024, .03), (x, y, z+k*(h/2-.015)), a, .002)
            if s < 0:
                board((w-.05, .005, h-.05), (x, y-.004, z), MIRROR(), .0004)
            else:
                board((w-.05, .014, h-.05), (x, y, z), d, .0006, grain=2)
                for q in (.333, .667):
                    board((w-.056, .020, .010), (x, y-.0005, z-h/2+h*q), a, .001)
    for x in (-1, 1):
        for q in (.55, 1.0, 1.45):
            if x > 0:
                board((W_/2-.035, D-.12, .018), (W_/4, .045, q), m, .001)
    tube([(-W_/2+.02, .04, H-.16), (-.01, .04, H-.16)], .0125, a, smooth=False, seg=18)
    for i in range(7):
        x = -W_/2+.12+i*.105+RND.uniform(-.01, .01)
        hanger(x, .04, H-.155, 0, BEECH())


@model('wardrobe-open-linen', 'Painted wardrobe with clothes, doors separate', 'wardrobe', 'painted', 'clothes', 'hangers')
def open_wardrobe():
    m, b = PAINT('#5f6f6a', 'sage-painted-wood'), BRASS()
    W_, D, H = 1.10, .58, 1.96
    y0 = -D/2
    carcass(W_, D, .10, H-.03, m, .022, back=INSIDE())
    board((W_+.05, D+.03, .028), (0, -.01, H-.014), m, .006)
    sweep(three_sides(W_, D, H-.052), [(0, 0), (.004, 0), (.008, .010), (.016, .016), (.018, .024), (0, .024)], m)
    for x in (-1, 1):
        for y in (-1, 1):
            taper(x*(W_/2-.04), y*(D/2-.04), .12, .12, .05, .035, m)
    board((W_-.05, D-.06, .02), (0, .01, .42), INSIDE(), .002)
    w = W_/2-.004
    for s in (-1, 1):
        n = f"door-{'left' if s < 0 else 'right'}"
        before = set(bpy.context.scene.objects)
        door(n, s*W_/4, y0-.024, (H+.07)/2, w, H-.15, 'shaker', m, s, lambda x, y, z: bar(x, y, z, .16, b, vertical=True), .022, rails=(.32,), stile=.08)
        # stand the doors open
        o0 = ORIGIN[n]
        R = Matrix.Translation(o0) @ Matrix.Rotation(math.radians(s*(108 if s < 0 else 96)), 4, 'Z') @ Matrix.Translation(-o0)
        bpy.context.view_layer.update()
        for o in set(bpy.context.scene.objects)-before:
            o.matrix_world = R @ o.matrix_world
        for z in (.35, 1.0, 1.65):
            lathe([(.006, 0), (.006, .06)], (s*(W_/2-.002), y0-.006, z), b, seg=12)
    tube([(-W_/2+.02, 0, H-.14), (W_/2-.02, 0, H-.14)], .0125, b, smooth=False, seg=20)
    pal = [LINEN('white-linen', '#e9e5dc'), LINEN('indigo-linen', '#3f4f6b'), COTTON('sky-cotton', '#a9bccb'), LINEN('rust-linen', '#9a5638'), LINEN('oat-linen', '#cdbfa6'), VELVET('forest-velvet', '#274536')]
    x = -W_/2+.11
    k = 0
    while x < W_/2-.10:
        hanger(x, 0, H-.135, RND.uniform(-.8, .8), BEECH())
        shirt(x, 0, H-.135, pal[k % 6], long=(.66, .74, .62, .92, .70, .84)[k % 6], seed=k*1.7)
        x += RND.uniform(.105, .135)
        k += 1
    for i, (c, n) in enumerate(((KNIT('oatmeal-knit', '#b7a78e'), 3), (KNIT('navy-knit', '#36425a'), 2))):
        z = .122
        for q in range(n):
            folded(.34, .27, .020, 3, (-.24+i*.44, -.02, z), c, seed=q+i*5, rot=RND.uniform(-3, 3))
            z += .064


@model('blanket-chest-oak', 'Framed oak blanket chest', 'chest', 'trunk', 'oak', 'antique')
def blanket_chest():
    m, b = OAK(), IRON()
    W_, D, H = 1.16, .50, .52
    for x in (-1, 1):
        for y in (-1, 1):
            board((.07, .045, H-.03), (x*(W_/2-.035), y*(D/2-.0225), (H-.03)/2), m, .004, grain=2)
    for y in (-1, 1):
        for z, h in ((.13, .08), (H-.07, .08)):
            board((W_-.14, .03, h), (0, y*(D/2-.020), z), m, .003)
        n = 3
        w = (W_-.14)/n
        for i in range(1, n):
            board((.06, .03, H-.25), (-W_/2+.07+w*i, y*(D/2-.020), (H+.06)/2-.02), m, .003, grain=2)
        for i in range(n):
            x = -W_/2+.07+w*(i+.5)
            board((w, .008, H-.24), (x, y*(D/2-.024), .29), m, .0005, grain=2)
            if y < 0:
                frustum(w-.10, H-.28, .03, .010, (x, -D/2+.021, .29), m, 2)
                sweep(rect(x, .30, w-(.06 if i == 1 else .03)-.0, H-.25, -D/2+.020), OGEE, m, closed=True, up=(0, -1, 0))
    for x in (-1, 1):
        for z, h in ((.13, .08), (H-.07, .08)):
            board((.03, D-.09, h), (x*(W_/2-.024), 0, z), m, .003)
        board((.008, D-.09, H-.24), (x*(W_/2-.026), 0, .29), m, .0005, grain=2)
        # oak pegs
        for z in (.115, .145, H-.085, H-.055):
            lathe([(.0045, 0), (.004, .0012), (0, .0016)], (x*(W_/2-.055), -D/2, z), m, (90, 0, 0), seg=12)
    board((W_-.06, D-.06, .016), (0, 0, .10), m, .001)
    with part('lid', (0, D/2-.005, H-.028)):
        for k in range(3):
            board((W_+.03, (D+.03)/3-.0012, .026), (0, -D/2-.012+(D+.03)/3*(k+.5), H-.014), m, .0035)
        for x in (-1, 1):
            board((.05, D+.03, .010), (x*(W_/2-.10), .003, H-.031), m, .002, grain=1)
        for x in (-.36, .36):
            board((.035, .30, .003), (x, D/2-.16, H+.0008), b, .001, grain=1)
            for q in (.05, .15, .27):
                lathe([(.006, 0), (.005, .002), (.002, .0035), (0, .004)], (x, D/2-q, H+.002), b, seg=12)
    prism([(-.030, .04), (.030, .04), (.030, -.02), (.018, -.045), (0, -.055), (-.018, -.045), (-.030, -.02)][::-1], .003, (0, -D/2+.0035, H-.075), b, bevel=.0008)
    keyhole(0, -D/2+.002, H-.082, b)


@model('nightstand-walnut-two-drawer', 'Walnut nightstand with two drawers', 'nightstand', 'bedside', 'walnut', 'midcentury')
def ns_walnut():
    m, b = WALNUT(), BRASS()
    W_, D, z0, H = .50, .40, .19, .56
    carcass(W_, D, z0, H, m, .02)
    zs = [z0+.02, (z0+H)/2, H-.02]
    grid(W_-.04, -D/2+.003, zs, [1, 1], D-.02, 'flat', m, lambda x, y, z: bar(x, y, z+.045, .14, b, .004, .022), gap=.002)
    for x in (-1, 1):
        for y in (-1, 1):
            taper(x*(W_/2-.055), y*(D/2-.055), z0, z0, .034, .019, m, (x*.03, y*.022), True)
            lathe([(.0097, 0), (.0112, .002), (.0125, .022), (.0105, .022)], (x*(W_/2-.055+.03), y*(D/2-.055+.022), 0), b, seg=24)


@model('nightstand-marble-pedestal', 'Round pedestal nightstand with marble top', 'nightstand', 'bedside', 'marble', 'fluted')
def ns_round():
    b, m, t = BRASS(), BLACK(), use(sf.marble('white-marble'))
    R, H = .225, .55
    lathe([(0, 0), (R-.012, 0), (R-.008, .004), (R-.008, .034), (R-.012, .038), (0, .038)], (0, 0, 0), b, seg=72)
    n = 44
    r = R-.020
    for i in range(n):
        a = 2*math.pi*i/n
        if abs((math.degrees(a)+90+180) % 360-180) < 58 and True:
            continue
        lathe([(math.pi*r/n*1.02, .038), (math.pi*r/n*1.02, H-.022)], (r*math.cos(a), r*math.sin(a), 0), m, seg=14)
    lathe([(0, .038), (r-.004, .038), (r-.004, H-.022), (0, H-.022)], (0, 0, 0), m, seg=60)
    with part('door', (r*math.cos(math.radians(-90-58)), r*math.sin(math.radians(-90-58)), .3)):
        for i in range(n):
            a = 2*math.pi*i/n
            if abs((math.degrees(a)+90+180) % 360-180) < 58:
                lathe([(0, .041), (math.pi*r/n*.9, .041), (math.pi*r/n*1.02, .043), (math.pi*r/n*1.02, H-.027), (math.pi*r/n*.9, H-.025), (0, H-.025)], (r*math.cos(a), r*math.sin(a), 0), m, seg=14)
        a = math.radians(-90+46)
        knob(r*math.cos(a), r*math.sin(a)-.004, .32, b, .011)
    lathe([(0, 0), (R-.004, 0), (R, .004), (R, .016), (R-.004, .020), (0, .020)], (0, 0, H-.020), t, seg=80)


@model('nightstand-shaker-white', 'White nightstand with drawer and shelf', 'nightstand', 'bedside', 'painted', 'shaker')
def ns_shaker():
    m, o = PAINT(), OAK()
    W_, D, H = .46, .38, .62
    for x in (-1, 1):
        for y in (-1, 1):
            taper(x*(W_/2-.02), y*(D/2-.02), H-.022, H-.022, .040, .030, m)
        board((.014, D-.08, .165), (x*(W_/2-.014), 0, H-.105), m, .001, grain=1)
        board((.018, D-.075, .03), (x*(W_/2-.022), 0, .19), m, .002, grain=1)
    board((W_-.08, .014, .165), (0, D/2-.014, H-.105), m, .001)
    for z, h in ((H-.03, .016), (H-.18, .016)):
        board((W_-.08, .02, h), (0, -D/2+.018, z), m, .001)
    board((W_+.035, D+.035, .022), (0, 0, H-.011), o, .005)
    for i in range(6):
        board((W_-.07, (D-.02)/6-.004, .014), (0, -D/2+.01+(D-.02)/6*(i+.5), .212), o, .002)
    drawer('drawer-1', 0, -D/2+.006, H-.105, W_-.088, .126, D-.05, 'shaker', m, lambda x, y, z: knob(x, y, z, NICKEL(), .014), stile=.03)


@model('nightstand-cane-ash', 'Ash nightstand with cane door', 'nightstand', 'bedside', 'cane', 'rattan')
def ns_cane():
    m, b = ASH(), BRASS()
    W_, D, z0, H = .48, .38, .16, .58
    # rounded outer shell bent from one board
    r = .055
    pts = []
    for cx, cz, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for k in range(9):
            a = math.radians(a0+k*11.25)
            pts.append((cx*(W_/2-r)+r*math.cos(a), (H+z0)/2+cz*((H-z0)/2-r)+r*math.sin(a)))
    t = .020
    inn = []
    for cx, cz, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for k in range(9):
            a = math.radians(a0+k*11.25)
            inn.append((cx*(W_/2-r)+(r-t)*math.cos(a), (H+z0)/2+cz*((H-z0)/2-r)+(r-t)*math.sin(a)))
    prism(pts, D, (0, 0, 0), m, holes=[inn[::-1]], bevel=.003, grain=1, angle=50)
    board((W_-.04, .008, H-z0-.04), (0, D/2-.012, (H+z0)/2), m, .0005, grain=2)
    board((W_-.04, D-.05, .014), (0, .01, (H+z0)/2-.02), m, .001)
    w, h = W_-2*t-.006, H-z0-2*t-.006
    with part('door', (-w/2, -D/2+.014, (H+z0)/2)):
        s = .036
        for k in (-1, 1):
            board((s, .018, h-.05), (k*(w/2-s/2), -D/2+.014, (H+z0)/2), m, .003, grain=2)
            board((w-.05, .018, s), (0, -D/2+.014, (H+z0)/2+k*(h/2-s/2)), m, .003)
        for k in (-1, 1):
            for q in (-1, 1):
                c = Vector((k*(w/2-.035), -D/2+.014, (H+z0)/2+q*(h/2-.035)))
                arc = [(k*.035*math.cos(math.radians(j*11.25)), q*.035*math.sin(math.radians(j*11.25))) for j in range(9)]
                pp = [(0, 0)]+arc
                prism(pp if k*q > 0 else pp[::-1], .018, tuple(c), m, bevel=.002, grain=0)
        board((w-2*s+.01, .002, h-2*s+.01), (0, -D/2+.013, (H+z0)/2), use(sf.cane('cane')), 0, grain=0)
        sweep(rect(0, (H+z0)/2, w-2*s, h-2*s, -D/2+.013), [(0, 0), (0, .004), (.0025, .006), (.005, .004), (.005, 0)], m, closed=True, up=(0, -1, 0))
        knob(w/2-s/2, -D/2+.005, (H+z0)/2, b, .010)
    for x in (-1, 1):
        for y in (-1, 1):
            taper(x*(W_/2-.07), y*(D/2-.06), z0+.004, z0+.004, .032, .02, m, (x*.02, y*.015), True)


@model('nightstand-iron-industrial', 'Black steel nightstand with wood shelves', 'nightstand', 'bedside', 'metal', 'industrial')
def ns_iron():
    m, o = METAL('black-powder-coat', '#1d1d1e', .46, .04, metallic=0.), W('rustic-pine', 'pine', .6, 5)()
    W_, D, H = .44, .38, .60
    s = .018
    for x in (-1, 1):
        for y in (-1, 1):
            board((s, s, H-.02), (x*(W_/2-s/2), y*(D/2-s/2), (H-.02)/2+.004), m, .0015, grain=2)
            lathe([(.008, 0), (.010, .001), (.010, .005), (.004, .005)], (x*(W_/2-s/2), y*(D/2-s/2), 0), PLAIN('rubber', '#151515', .9), seg=16)
        for z in (.13, .36, H-.025):
            board((s, D-2*s, s), (x*(W_/2-s/2), 0, z), m, .0015)
        tube([(x*(W_/2-s/2), -D/2+s, .14), (x*(W_/2-s/2), D/2-s, .35)], .0035, m, smooth=False)
        tube([(x*(W_/2-s/2), D/2-s, .14), (x*(W_/2-s/2), -D/2+s, .35)], .0035, m, smooth=False)
    for y in (-1, 1):
        for z in (.13, .36, H-.025):
            board((W_-2*s, s, s), (0, y*(D/2-s/2), z), m, .0015)
    for z, over in ((.139+.011, 0), (H-.016+.011, 1)):
        for k in range(3):
            d = (D+.01*over*2)/3
            board((W_+(.02 if over else -.004), d-.002, .022), (0, -d*1.5+d*(k+.5), z), o, .003)
    drawer('drawer-1', 0, -D/2-.002, .4675, W_-2*s-.005, .188, D-.03, 'flat', o, lambda x, y, z: cup(x, y, z+.01, m, .09), wood=m)


@model('nightstand-leather-wrapped', 'Leather-wrapped nightstand with stitching', 'nightstand', 'bedside', 'leather', 'modern')
def ns_leather():
    m, b = LEATHER('cognac-leather', '#7d4725'), BRASS()
    W_, D, z0, H = .52, .42, .09, .50
    t = .028
    for s in (-1, 1):
        cushion((t, D, H-z0), (s*(W_/2-t/2), 0, (H+z0)/2), m, r=.006, step=.05, lump=.0006)
    for z in (z0+t/2, H-t/2, (z0+H)/2):
        cushion((W_-2*t+.004, D-.004, t if z != (z0+H)/2 else .016), (0, 0, z), m, r=.005, step=.05, lump=.0005)
    board((W_-.05, .01, H-z0-.05), (0, D/2-.012, (H+z0)/2), m, .001)
    th = PLAIN('waxed-thread', '#d8c49c', .7)

    def stitch(p, q):
        p, q = Vector(p), Vector(q)
        n = int((q-p).length/.0075)
        for i in range(n):
            a, c = p.lerp(q, (i+.18)/n), p.lerp(q, (i+.82)/n)
            tube([a, c], .0006, th, seg=5, smooth=False)
    for i, (za, zb) in enumerate(((z0+t, (z0+H)/2-.008), ((z0+H)/2+.008, H-t))):
        z, w, h = (za+zb)/2, W_-2*t-.006, zb-za-.006
        with part(f'drawer-{i+1}', (0, -D/2+.004, z)):
            cushion((w, .022, h), (0, -D/2+.015, z), m, r=.005, step=.05, lump=.0008)
            for s in (-1, 1):
                board((.012, D-.07, h-.03), (s*(w/2-.02), .012, z-.004), INSIDE(), .001)
                stitch((-w/2+.008, -D/2+.0035, z+s*(h/2-.008)), (w/2-.008, -D/2+.0035, z+s*(h/2-.008)))
                stitch((s*(w/2-.008), -D/2+.0035, z-h/2+.012), (s*(w/2-.008), -D/2+.0035, z+h/2-.012))
            board((w-.05, .012, h-.03), (0, D/2-.03, z-.004), INSIDE(), .001)
            board((w-.05, D-.08, .006), (0, .01, z-h/2+.022), INSIDE(), .0005)
            # folded leather tab
            tube([(-.03, -D/2+.002, z+.01), (-.028, -D/2-.012, z+.008), (.028, -D/2-.012, z+.008), (.03, -D/2+.002, z+.01)], .0042, b, seg=14, smooth=False)
    for s in (-1, 1):
        for y in (-1, 1):
            lathe([(.012, 0), (.013, .002), (.013, z0), (0, z0)], (s*(W_/2-.05), y*(D/2-.05), 0), b, seg=28)
        stitch((s*(W_/2-.009), -D/2-.0004, z0+.012), (s*(W_/2-.009), -D/2-.0004, H-.012))
    stitch((-W_/2+t, -D/2+.0012, H-.009), (W_/2-t, -D/2+.0012, H-.009))
