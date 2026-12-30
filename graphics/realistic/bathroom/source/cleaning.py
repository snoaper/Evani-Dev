"""Mops, brooms, sprays and the rest of the cleaning cupboard."""
from forge import *
from accessories import lump
from toiletries import label


def warn_art(w, h, word, ink='#1c1c1c'):
    """A caution panel: triangle, a slipping stick figure and a word."""
    def draw(p):
        s = w*.40
        p.poly([(0, h*.44), (-s, h*.44-s*1.73), (s, h*.44-s*1.73)], ink)
        k = .82
        cy = h*.44-s*1.155
        p.poly([(0, cy+s*1.155*k), (-s*k, cy-s*.577*k), (s*k, cy-s*.577*k)], '#f3c21b')
        q = s/10
        c = cy-s*.12
        p.disc(1.3*q, c+4.2*q, 1.15*q, ink)
        for a, b in (((.7, 2.8), (-1.2, -.2)), ((-1.2, -.2), (1.4, -1.6)), ((1.4, -1.6), (3.3, -3.6)), ((-1.2, -.2), (-1.0, -2.2)), ((-1.0, -2.2), (-3.6, -3.4)), ((.5, 2.4), (3.0, 1.4)), ((.5, 2.4), (-2.4, 2.9))):
            p.line([(a[0]*q, c+a[1]*q), (b[0]*q, c+b[1]*q)], ink, 1.05*q)
            p.disc(b[0]*q, c+b[1]*q, .52*q, ink)
        p.line([(-4.4*q, c-4.3*q), (4.6*q, c-4.3*q)], ink, .5*q)
        for i, t in enumerate(word):
            p.text(t, 0, -h*.24-i*w*.17, w*.115, ink, .2)
    return label(w, h, draw, 900)


def mop_bucket():
    y = plastic('#e9b50f', .36, grain=.00003)
    dk, st = plastic('#2a2c2f', .45), metal('#c7c9cc', .3)
    pic = warn_art(.17, .20, ('CAUTION',))
    body = plastic('#e9b50f', .36, grain=.00003, decals=[(pic, 0, .15, .17, .20, dict(rough=.4))])
    z0, H = .075, .33
    R = [(z0, 0, 0, .13, .19, 5), (z0+.006, 0, 0, .14, .20, 5), (z0+.03, 0, 0, .146, .206, 5), (z0+H-.03, 0, 0, .175, .24, 5), (z0+H-.024, 0, 0, .186, .251, 5), (z0+H-.002, 0, 0, .189, .254, 5), (z0+H, 0, 0, .184, .249, 5),
         (z0+H-.004, 0, 0, .173, .238, 5), (z0+H-.04, 0, 0, .170, .235, 5), (z0+.03, 0, 0, .141, .201, 5), (z0+.014, 0, 0, .13, .19, 4), (z0+.012, 0, 0, .01, .01)]
    loft(R, body, seg=128, smooth=3, cap0=True, cap1=True)
    for s in (-1, 1):  # moulded ribs
        for k in (-1, 0, 1):
            tube([(s*.1455, k*.09, z0+.03), (s*.174, k*.09, z0+H-.035)], .0075, y, seg=14, flat=1.4)
    # dirty water
    m = Mat('water')
    wat = m.out(m.mix(m.noise(.05, 4), lin('#6f6a5c'), lin('#8b8676')), .06, normal=m.bump((m.noise(.05, 2), .0012)), grime=.1)
    loft([(z0+.17, 0, 0, .1515, .2145, 5), (z0+.1701, 0, 0, .001, .001, 5)], wat, seg=96)
    # casters
    for x in (-1, 1):
        for yy in (-1, 1):
            c = (x*.105, yy*.165)
            box(.05, .05, .012, y, b=.004, loc=(*c, z0-.002))
            cyl(.0065, .02, st, loc=(*c, z0-.014), seg=20)
            n = len(S['objs'])
            for s in (-1, 1):
                prism(rnd2([(-.014, .0), (.014, 0), (.024, -.036), (.008, -.042)], .005, True, 4), .0025, st, axis='x', b=.0006, loc=(s*.0145, 0, 0))
            box(.031, .028, .003, st, b=.001, loc=(0, 0, 0))
            cyl(.025, .018, dk, axis='x', loc=(0, .014, -.032), b=.005)
            cyl(.012, .0205, y, axis='x', loc=(0, .014, -.032), b=.002)
            cyl(.004, .036, st, axis='x', loc=(0, .014, -.032), seg=16)
            place(S['objs'][n:], Matrix.Translation((*c, .057))@Matrix.Rotation([.5, -1.1, 2.4, 1.7][(x+1)+(yy+1)//2], 4, 'Z'))
    # side-press wringer over the back half
    zt, cy = z0+H, .115
    W, D, h = .27, .19, .20
    for s in (-1, 1):
        prism([(-D/2, -.10), (D/2, -.10), (D/2, .10), (-D/2, .10)], .008, y, axis='x', b=.002, loc=(s*W/2, cy, zt+.02))
        prism(rnd2([(-.02, 0), (.02, 0), (.02, .035), (-.02, .035)], .008, True), .03, y, axis='x', b=.003, loc=(s*(W/2+.02), cy, zt-.004))
    slots = [rrect(.010, .045, .0045, 4, cx=-.105+i*.03, cy=-.055+j*.062) for i in range(8) for j in range(3)]
    prism(rrect(W, h, .006, 4), .008, y, axis='y', b=.002, loc=(0, cy+D/2, zt+.02), holes=slots)
    prism(rrect(W, h, .006, 4), .008, y, axis='y', b=.002, loc=(0, cy-D/2, zt+.02), holes=slots)
    prism(rrect(W-.024, h-.03, .006, 4), .009, dk, axis='y', b=.002, loc=(0, cy+.02, zt+.02), rot=(-10, 0, 0), part='press', holes=[rrect(.010, .04, .0045, 4, cx=-.09+i*.03, cy=-.045+j*.055) for i in range(7) for j in range(2)])
    box(W+.012, .03, .016, y, b=.005, loc=(0, cy-D/2-.004, zt+.122))
    box(W+.012, .03, .016, y, b=.005, loc=(0, cy+D/2+.004, zt+.122))
    # lever and carry handle
    cyl(.02, .02, dk, axis='x', loc=(W/2+.018, cy, zt+.09), b=.003, part='lever')
    tube([(W/2+.02, cy, zt+.09), (W/2+.024, cy+.06, zt+.22), (W/2+.024, cy+.10, zt+.36)], .0095, st, cr=6, seg=20, part='lever')
    tube([(W/2+.024, cy+.083, zt+.295), (W/2+.024, cy+.107, zt+.385)], [.0145, .0135], dk, seg=24, part='lever')
    pivot('lever', (W/2+.018, cy, zt+.09))
    tube([(-.19, -.03, zt-.012), (-.200, -.03, zt-.03), (-.202, -.16, zt-.11), (0, -.262, zt-.155), (.202, -.16, zt-.11), (.200, -.03, zt-.03), (.19, -.03, zt-.012)], .0042, st, cr=9, seg=14, part='handle')
    pivot('handle', (0, -.03, zt-.012))
    return 'Mop bucket with wringer', 'mop bucket wringer cleaning janitor yellow caution casters', {}


def string_mop():
    w, st = wood('pine', rough=.5, arch=.08), metal('#c7c9cc', .3)
    dk = plastic('#2f6fa3', .4)
    m = Mat('yarn')
    b = lin('#d9d3c4')
    tw = m.fn(lambda u, v: abs(np.sin(pi*(v/.006+u/.012))), m.u(0), m.u(1))
    yarn = m.out(m.mix(m.noise(.09, 4), tuple(x*.72 for x in b), m.mix(tw, tuple(x*.62 for x in b), b)), .95, normal=m.bump((tw, .0007)), grime=.5, gdist=.015, gcol=(.35, .3, .24))
    lathe([(.0125, .16), (.0125, 1.33), (.0115, 1.342), (.006, 1.348), (.0005, 1.349)], w, seg=32, cap0=True, r=.002)
    lathe([(.015, .13), (.0165, .135), (.0165, .20), (.0145, .23), (.0128, .232)], dk, r=.002, seg=36, cap0=True)
    prism(rnd2([(-.075, .095), (.075, .095), (.075, .118), (.022, .150), (-.022, .150), (-.075, .118)], .008, True), .034, dk, axis='y', b=.005)
    for s in (-1, 1):
        cyl(.004, .04, st, axis='y', loc=(s*.055, 0, .108), seg=16)
    r = random.Random(8)
    N = 118
    for i in range(N):
        x0 = -.07+.14*((i % 40)/39)
        side = -1 if i % 2 else 1
        a = math.atan2(side*(.5+r.random()*.9), x0*22+r.uniform(-.5, .5))
        L = r.uniform(.15, .245)
        d = Vector((cos(a), sin(a), 0))
        s0 = Vector((x0, side*.011, .097))
        q = Vector((-d.y, d.x, 0))
        lay = .0042+.0062*(i % 4)
        c1, c2, c3 = (r.uniform(-.018, .018) for _ in range(3))
        out = .038+.030*r.random()
        P = [s0, s0+d*.012+Vector((0, 0, -.022)), s0+d*out*.8+Vector((0, 0, -.056)), Vector((x0, side*.011, 0))+d*(out+.025)+q*c1+Vector((0, 0, lay+.010)), Vector((x0, side*.011, 0))+d*(out+.025+(L-.06)*.5)+q*c2+Vector((0, 0, lay)), Vector((x0, side*.011, 0))+d*(out+L-.04)+q*c3+Vector((0, 0, max(.0036, lay*.6)))]
        tube(P, [.0036, .0038, .004, .004, .004, .0042], yarn, cr=4, seg=6)
    return 'String mop', 'mop string cotton floor cleaning wood handle', {}


def broom():
    w, bl = wood('pine', rough=.5, arch=.08), wood('beech', '#c9a27c', rough=.5, rot=90)
    br = plastic('#8a3b2a', .55)
    lathe([(.0125, .115), (.0125, 1.38), (.0115, 1.392), (.006, 1.398), (.0005, 1.399)], w, seg=32, cap0=True, r=.002)
    prism(rnd2([(-.15, -.024), (.15, -.024), (.15, .024), (-.15, .024)], .012, True, 6), .036, bl, b=.007, seg=5, loc=(0, 0, .098))
    lathe([(.021, .112), (.0215, .118), (.0165, .142), (.0135, .144)], bl, r=.003, seg=36)
    r = random.Random(2)
    for i in range(30):
        for j in range(5):
            x, y = -.14+i*.28/29, -.018+j*.009
            for k in range(6):
                dx, dy = (x/.14)*.026+r.uniform(-.008, .008), (y/.018)*.018+r.uniform(-.005, .005)
                x0, y0 = x+r.uniform(-.002, .002), y+r.uniform(-.002, .002)
                tube([(x0, y0, .083), (x0+dx*.35, y0+dy*.35, .045), (x0+dx, y0+dy, .0015)], [.0009, .0008, .0006], br, cr=2, seg=4, caps=False, inst=f'straw{k}')
    return 'Wooden broom', 'broom brush sweeping floor wood bristles cleaning', {}


def dustpan_brush():
    p = plastic('#3f7d74', .34, grain=.00002)
    rb = rubber('#24282a', .6)
    # pan: a raised-back scoop
    W = .115
    rows = []
    for t in np.linspace(0, 1, 34):
        y = -.115+.205*t
        zb = .0028+.010*t**2
        side = .034*min(1, t*1.6)**.8+.0006
        back = .040*max(0, (t-.86)/.14)**1.5
        half = W*(1-.05*t)
        row = [(-half-.004*side/.034, y, zb+side), (-half-.0005, y, zb+max(side*.45, back*.85)), (-half+.004, y, zb+max(.002, back*.87))]+[(x, y, zb+back*(1-.12*(x/half)**4)+.0007*sin(x*2*pi/.02)*(.15 < t < .85)) for x in np.linspace(-half+.010, half-.010, 38)]+[(half-.004, y, zb+max(.002, back*.87)), (half+.0005, y, zb+max(side*.45, back*.85)), (half+.004*side/.034, y, zb+side)]
        rows.append(row)
    sheet(rows, .0024, p, angle=55)
    box(W*2-.004, .010, .003, rb, b=.0011, loc=(0, -.1165, .0022))
    tube([(0, .080, .040), (0, .10, .046), (0, .13, .046), (0, .19, .040), (0, .215, .036)], [.013, .0125, .011, .0135, .0105], p, cr=7, seg=28, flat=1.3)
    lathe([(.0085, -.003), (.0085, .003), (.0065, .003), (.0065, -.003), (.0085, -.003)], p, seg=28, loc=(0, .214, .036), r=.0008)
    # hand brush resting across it
    n = len(S['objs'])
    br = plastic('#e9ece8', .55)
    R = [(-.082, .0125), (-.07, .0165), (0, .0175), (.065, .0165), (.085, .012), (.105, .0095), (.13, .012), (.17, .0128), (.192, .0085)]
    C = [(x, 0, .020*math.sin(max(0, x-.06)/.14*pi/2) if x > .06 else 0) for x, _ in R]
    tube(C, [a for _, a in R], p, cr=6, seg=28, flat=1.0, part='brush')
    r = random.Random(6)
    for i in range(24):
        for j in range(5):
            x, y = -.072+i*.144/23, -.0115+j*.00575
            for k in range(9):
                dx, dy = (x/.075)*.009+r.uniform(-.004, .004), (y/.0115)*.010+r.uniform(-.0035, .0035)
                tube([(x+r.uniform(-.0013, .0013), y+r.uniform(-.0013, .0013), -.006), (x+dx, y+dy, -.050+r.uniform(-.0008, .0012))], [.00048, .00036], br, seg=4, caps=False, part='brush', inst=f'hair{k}')
    place(S['objs'][n:], Matrix.Translation((-.012, -.018, .066))@Matrix.Rotation(math.radians(24), 4, 'Z')@Matrix.Rotation(math.radians(6), 4, 'Y'))
    return 'Dustpan and brush', 'dustpan brush sweeping hand cleaning plastic', {}


def spray_bottle():
    H = .205

    def draw(p):
        p.rect(0, 0, .108, .10, '#ffffff', .005)
        p.rect(0, .034, .108, .032, '#2c9c6a', .004).rect(0, .022, .108, .008, '#2c9c6a')
        p.text('BATHROOM', 0, .035, .0088, '#ffffff', .19)
        p.text('CLEANER', 0, .0068, .0092, '#1c5f45', .19)
        p.text('REMOVES LIMESCALE', 0, -.0085, .0039, '#1c5f45', .15).text('AND SOAP SCUM', 0, -.0155, .0039, '#1c5f45', .15)
        for x, y, r in ((-.034, -.034, .006), (-.022, -.028, .0035), (.03, -.032, .007), (.018, -.038, .0035)):
            p.disc(x, y, r, '#dff3ec', '#7cc9ad', .0006).disc(x-r*.3, y+r*.3, r*.2, '#ffffff')
        p.text('750 ML', 0, -.040, .0045, '#1c5f45', .16)
    pic = label(.108, .10, draw, 1200)
    rear = back_label(.072, .10, 'DIRECTIONS', '#1c5f45', '#ffffff')
    m = plastic('#dcebe4', .2, seam=True, decals=[(pic, 0, .082, .108, .10, dict(rough=.3))]+[(rear, s*perimeter(.046, .032, 3.2)/2, .082, .072, .10, dict(rough=.3)) for s in (-1, 1)])
    R = [(0, 0, 0, .040, .026, 3.2), (.002, 0, 0, .0435, .0295, 3.2), (.007, 0, 0, .046, .032, 3.2), (.05, 0, 0, .046, .032, 3.2), (.125, 0, 0, .046, .032, 3.2), (.148, 0, 0, .041, .029, 3), (.172, 0, 0, .026, .0235, 2.4), (.19, 0, 0, .0165, .0165, 2), (H, 0, 0, .0145, .0145, 2)]
    loft(R, m, seg=112, smooth=7, cap0=True, cap1=True)
    g, wh = plastic('#2c9c6a', .32), plastic('#f4f6f5', .3)
    lathe([(.0165, .193), (.0178, .195), (.0178, .212), (.0165, .214)], wh, r=.0008, seg=56, cap0=True, cap1=True)
    for k in range(32):
        a = 2*pi*k/32
        cyl(.0008, .0145, wh, seg=6, b=0, loc=(.0178*cos(a), .0178*sin(a), .2035), inst='rib')
    # trigger head, nozzle to the left (-X)
    prof = rnd2([(-.047, .238), (-.030, .2325), (-.0125, .229), (-.0125, .2135), (.0125, .2135), (.0135, .226), (.034, .232), (.036, .244), (.014, .256), (-.030, .2585), (-.047, .256)], [.0052, .006, .004, .0052, .0052, .004, .0062, .006, .01, .008, .0052], True, 6)
    prism(prof, .0225, wh, axis='y', b=.0048, seg=6)
    lathe([(.0112, .211), (.0112, .2165)], wh, seg=40)
    prism(rrect(.0165, .0165, .002, 4), .013, g, axis='x', b=.0015, loc=(-.0525, 0, .247), part='nozzle')
    cyl(.0014, .0006, plain('shadow', '#0a0a0a', .7), axis='x', loc=(-.0593, 0, .247), b=0, seg=14, part='nozzle')
    pivot('nozzle', (-.046, 0, .247))
    P = [(-.020, 0, .238), (-.029, 0, .226), (-.033, 0, .210), (-.031, 0, .194), (-.036, 0, .182)]
    tube(P, [.0048, .0045, .0042, .004, .0034], g, cr=7, seg=20, flat=1.9, part='trigger')
    pivot('trigger', (-.020, 0, .240))
    tube([(0, 0, .19), (.002, 0, .02)], .0022, plain('tube', '#eef3f1', .3, trans=.8), seg=12)
    return 'Bathroom cleaner spray', 'spray bottle trigger cleaner cleaning product bathroom', {}


def rubber_gloves():
    gl = Mat('rubber')
    b = lin('#e8a91a')
    dim = gl.fn(lambda x: x, gl.voro(.0034))
    latex = gl.out(gl.mix(gl.noise(.03, 5), tuple(x*.86 for x in b), b), gl.rng(gl.noise(.02, 5), .3, .7, .34, .5), normal=gl.bump((dim, .00028), (gl.noise(.018, 4), .0007)), grime=.35, gdist=.012, gcol=(.45, .3, .12))

    def hand(P):
        # palm: a flat bag of latex, thicker at the thumb root
        d = capsule(P, (-.012, -.012, .013), (.014, -.010, .013), .037, .036, .34)
        d = smin(d, capsule(P, (-.013, .022, .014), (.018, .020, .014), .030, .029, .42), .02)
        tips = (((-.034, .044), (-.050, .083), (-.057, .117), .0112, .0092, .0085), ((-.012, .052), (-.017, .099), (-.021, .142), .0116, .0098, .0088),
                ((.012, .050), (.017, .096), (.018, .135), .0113, .0096, .0086), ((.033, .038), (.046, .073), (.053, .102), .0100, .0084, .0075))
        for k, (a, b_, c, r0, r1, r2) in enumerate(tips):
            z = .0095+.0015*(k % 2)
            f = np.minimum(capsule(P, (*a, .014), (*b_, z+.004), r0, r1, .80), capsule(P, (*b_, z+.004), (*c, .0095), r1, r2, .84))
            d = smin(d, f, .0075)
        th = np.minimum(capsule(P, (-.030, -.022, .014), (-.066, .008, .017), .0175, .0128, .80), capsule(P, (-.066, .008, .017), (-.085, .040, .012), .0128, .0098, .84))
        d = smin(d, th, .010)
        d = smin(d, capsule(P, (.0, -.045, .0135), (.003, -.165, .015), .038, .052, .30), .02)
        # soft creases across the wrist and long ones down the cuff
        y = P[..., 1]
        wrist, cuff = np.exp(-((y+.050)/.030)**2), np.clip((-.05-y)/.06, 0, 1)
        d = d+.0042*wrist*fbm(P, .034, 1, (.45, 1, .4))+.0050*cuff*fbm(P, .060, 1, (1, .35, .5))+.0007*fbm(P, .022, 2)
        # rolled bead at the opening
        shell = capsule(P, (.0, -.118, .0145), (.003, -.26, .0165), .026, .0600, .25)
        bead = np.hypot(y+.163, d)-.0024
        d = np.maximum(d, -.164-y)
        d = np.minimum(d, bead)
        d = np.maximum(d, -shell)
        return np.maximum(d, .0010-P[..., 2])
    lo, hi = (-.105, -.175, -.003), (.078, .160, .040)
    n = len(S['objs'])
    blob(hand, lo, hi, .00235, latex)
    place(S['objs'][n:], Matrix.Translation((-.070, .004, 0))@Matrix.Rotation(math.radians(14), 4, 'Z'))
    n = len(S['objs'])
    o = blob(hand, lo, hi, .00235, latex)
    move(o, scale=(-1, 1, 1))
    o.T, o.UV = o.T[:, ::-1], o.UV[:, ::-1]
    # the second glove lies over the first one's edge
    V = o.V
    V[:, 2] += .026*np.clip((-.012-V[:, 0]-.16*V[:, 1])/.055, 0, 1)**1.4
    place(S['objs'][n:], Matrix.Translation((.080, -.020, 0))@Matrix.Rotation(math.radians(-13), 4, 'Z'))
    return 'Rubber gloves', 'rubber gloves washing up latex cleaning yellow pair', {}


def plunger():
    rb, w = rubber('#9c2f24', .5), wood('beech', rough=.45, arch=.08)
    pr = [(.070, 0), (.0725, .002), (.0725, .008), (.069, .013), (.068, .03), (.062, .048), (.047, .064), (.028, .072), (.021, .075), (.0195, .083), (.0195, .098), (.017, .101), (.0118, .1015)]
    lathe([tuple(p) for p in catmull(pr[2:9], 6)][:-1]+pr[8:], rb, seg=96)
    lathe([(.070, 0), (.0722, .0008), (.0729, .003), (.0729, .0065), (.0725, .0081)], rb, r=.001, seg=96)
    lathe([(.070, 0), (.066, .0006), (.064, .012), (.063, .028), (.057, .044), (.043, .058), (.02, .066), (.0005, .067)], rb, r=.005, seg=96, flip=True)
    for z in (.087, .0935):
        tube([(.0197*cos(a), .0197*sin(a), z) for a in np.linspace(0, 2*pi, 56, endpoint=False)], .0013, rb, seg=10, closed=True)
    lathe([(.0115, .07), (.0115, .50), (.0125, .515), (.0125, .53), (.010, .54), (.0005, .5415)], w, r=.005, seg=40)
    return 'Plunger', 'plunger sink toilet drain rubber wood handle', dict(px=1024)


def sponges():
    def foam(c):
        m = Mat('foam')
        a, d = m.voro(.0024), m.voro(.0011)
        pit = m.fn(lambda x, y: np.clip((x-.16)/.35, 0, 1)*.7+np.clip((y-.2)/.4, 0, 1)*.3, a, d)
        return m.out(m.mix(pit, tuple(x*.42 for x in lin(c)), lin(c)), .95, normal=m.bump((pit, .0008)), grime=.3, gdist=.01)

    def scour(c):
        m = Mat('scourer')
        f1, f2 = m.noise(.0011, 4, (1, .25, 1)), m.noise(.0011, 4, (.25, 1, 1))
        h = m.fn(np.maximum, f1, f2)
        return m.out(m.mix(m.fn(lambda h: np.clip((h-.45)/.3, 0, 1), h), tuple(x*.35 for x in lin(c)), tuple(min(1, x*1.25) for x in lin(c))), .85, normal=m.bump((h, .0009)), grime=.3)
    sc = scour('#2f6f3a')
    for i, (c, M) in enumerate((('#efc93a', Matrix.Translation((-.03, .012, 0))@Matrix.Rotation(.18, 4, 'Z')), ('#e98aa0', Matrix.Translation((.045, -.028, 0))@Matrix.Rotation(-.42, 4, 'Z')), ('#5aa7cf', Matrix.Translation((.008, .006, .0302))@Matrix.Rotation(math.radians(-31), 4, 'Z')@Matrix.Rotation(.02, 4, 'Y')))):
        n = len(S['objs'])
        # waisted outline for the fingers
        pts = []
        for t in np.linspace(-1, 1, 26):
            pts.append((.055*t, -.0345+.0058*math.exp(-(t/.45)**2)))
        out = pts+[(-x, -y) for x, y in pts]
        out = rnd2(out, .0045, True, 3)
        o = prism(out, .022, foam(c), b=.0022, seg=3, loc=(0, 0, .011))
        q = prism(out, .0072, sc, b=.0016, seg=2, loc=(0, 0, .0256))
        for z in (o, q):
            z.V = np.array([(x+.0006*lump((y, zz, i), .02), y+.0006*lump((x, zz, i), .02), zz) for x, y, zz in z.V])
        place(S['objs'][n:], M)
    return 'Washing-up sponges', 'sponge scourer washing up foam cleaning kitchen bathroom', dict(px=1024)


def squeegee():
    st, rb, ch = metal('#cfd1d3', .22, brush=(.04, 1, 1)), rubber('#1d1e20', .5), metal()
    # leaning head-down is unstable, so it lies on its back
    n = len(S['objs'])
    box(.26, .012, .010, st, b=.0025, loc=(0, 0, 0))
    prism(rnd2([(-.003, 0), (.003, 0), (.0012, -.030), (-.0004, -.030)], .0004, True, 2), .256, rb, axis='x', b=.0003, loc=(0, 0, -.004))
    for s in (-1, 1):
        box(.004, .014, .013, plastic('#26282b', .4), b=.002, loc=(s*.1305, 0, 0))
    tube([(-.055, 0, .004), (-.03, 0, .022), (0, 0, .030), (.03, 0, .022), (.055, 0, .004)], .0045, ch, cr=7, seg=20)
    lathe([(.006, .026), (.0085, .03), (.0085, .05), (.0105, .055), (.0112, .10), (.0112, .165), (.0095, .172), (.0005, .1735)], st, r=.002, seg=48, cap0=True)
    for k in range(9):
        lathe([(.0112, -.0022), (.0122, -.001), (.0122, .001), (.0112, .0022)], rb, r=.0006, seg=40, loc=(0, 0, .075+k*.009), inst='grip')
    tube([(.0055*cos(a), 0, .177+.0065*sin(a)) for a in np.linspace(0, 2*pi, 30, endpoint=False)], .0014, ch, seg=10, closed=True)
    place(S['objs'][n:], Matrix.Rotation(math.radians(-28), 4, 'Z')@Matrix.Translation((0, 0, .0123))@Matrix.Rotation(math.radians(-88), 4, 'X'))
    return 'Shower squeegee', 'squeegee shower window glass cleaning steel rubber', dict(px=1024)


def wet_floor_sign():
    pic = warn_art(.25, .44, ('CAUTION', 'WET FLOOR'))
    H, a = .62, 13.5
    for s in (1, -1):
        n = len(S['objs'])
        m = plastic('#f0bd12', .34, grain=.00003, decals=[(pic, 0, .325, .25, .44, dict(rough=.38, face=(0, -s, 0)))])
        w0, w1 = .150, .098
        out = rnd2([(-w0, 0), (-w0+.045, 0), (-w0+.065, .045), (w0-.065, .045), (w0-.045, 0), (w0, 0), (w1, H), (-w1, H)], [.006, .006, .02, .02, .006, .006, .03, .03], True, 6)
        hole = rrect(.10, .026, .012, 7, cy=H-.045)
        prism(out, .0045, m, axis='y', b=.0015, holes=[hole])
        rim = inset(clean(out), .006)
        tube([(x, -.003, z) for x, z in rim], .0042, plastic('#f0bd12', .34, grain=.00003), seg=10, closed=True)
        M = Matrix.Translation((0, 0, H*cos(math.radians(a))))@Matrix.Rotation(math.radians(0 if s > 0 else 180), 4, 'Z')@Matrix.Rotation(math.radians(-a), 4, 'X')@Matrix.Translation((0, -.004, -H))
        place(S['objs'][n:], M)
        for o in S['objs'][n:]:
            o.part = 'front' if s > 0 else 'back'
    z = H*cos(math.radians(a))
    for s in (-1, 1):
        cyl(.0065, .04, plastic('#f0bd12', .34, grain=.00003), axis='x', loc=(s*.05, 0, z-.004), seg=28)
    pivot('front', (0, 0, z))
    pivot('back', (0, 0, z))
    return 'Wet floor sign', 'wet floor sign caution yellow folding cleaning janitor', {}


def scrubbing_brush():
    w, br = wood('beech', rough=.5, rot=90), plastic('#d9c7a2', .6)
    out = [(p[0], p[1]*(1-.10*math.exp(-(p[0]/.03)**2))) for p in (se(q, .088, .0285, 2.7) for q in np.linspace(0, 2*pi, 88, endpoint=False))]
    b = prism(out, .021, w, b=.0085, seg=6, loc=(0, 0, .0365))
    warp(b, lambda x, y, z: (x, y, z+.0035*(1-(x/.088)**2)*(z > 0)))
    r = random.Random(4)
    for i in range(-10, 11):
        for j in range(-3, 4):
            x, y = i*.0076+(.0038 if j % 2 else 0), j*.0072
            if (abs(x)/.080)**3+(abs(y)/.026)**3 > 1:
                continue
            for k in range(13):
                q = 2*pi*k/13+r.random()
                dx, dy = x*.085+.0024*cos(q)+r.uniform(-.0012, .0012), y*.20+.0024*sin(q)+r.uniform(-.0012, .0012)
                tube([(x+.0009*cos(q), y+.0009*sin(q), .0275), (x+dx, y+dy, .0006+r.random()*.0012)], [.00042, .00034], br, seg=4, caps=False, inst=f'bristle{k % 3}')
    return 'Scrubbing brush', 'scrubbing brush wood bristles floor cleaning', {}


def stick_vacuum():
    g, dk, ac = plastic('#c9ccd0', .3), plastic('#26282c', .4), plastic('#b8452c', .3)
    al, ch = metal('#c3c6ca', .28), metal()
    clear = plain('bin', '#dfe5ea', .06, trans=.9)
    # floor head
    prism(rrect(.255, .085, .018, 7), .042, dk, b=.009, seg=5, loc=(0, -.015, .032))
    prism(rrect(.235, .044, .010, 6), .012, clear, b=.004, loc=(0, -.028, .0555))
    rl = cyl(.0165, .235, ac, axis='x', loc=(0, -.03, .0205), seg=40, part='roller')
    for s in range(4):
        tube([(x, -.03+.0168*cos(x*22+s*pi/2), .0205+.0168*sin(x*22+s*pi/2)) for x in np.linspace(-.112, .112, 60)], .0019, dk, seg=8, part='roller')
    pivot('roller', (0, -.03, .0205))
    for s in (-1, 1):
        cyl(.012, .010, rubber(), axis='x', loc=(s*.095, .032, .012), seg=32)
    cyl(.017, .05, g, axis='x', loc=(0, .03, .046), b=.004)
    # everything above the hinge leans back
    n = len(S['objs'])
    tube([(0, 0, .0), (0, 0, .075)], [.0185, .0205], g, seg=36)
    cyl(.0225, .03, dk, loc=(0, 0, .082), b=.004)
    tube([(0, 0, .09), (0, 0, .70)], .0172, al, seg=40)
    cyl(.0225, .045, dk, loc=(0, 0, .70), b=.004)
    box(.012, .010, .026, ac, b=.003, loc=(0, -.0235, .702))
    lathe([(.0205, .71), (.021, .728), (.030, .7365), (.030, .742)], g, r=.002, seg=48, loc=(0, -.006, 0))
    # motor body: dust bin, cyclone cone, filter housing
    zb = .735
    lathe([(.0005, .0), (.036, 0), (.047, .006), (.052, .02), (.055, .13), (.0535, .13), (.0505, .021), (.045, .0085), (.0005, .0035)], clear, r=.003, seg=88, loc=(0, -.012, zb), part='bin')
    lathe([(.018, .01), (.022, .05), (.040, .115), (.042, .128)], g, r=.004, seg=64, loc=(0, -.012, zb), cap0=True)
    m = Mat('dust')
    du = m.out(m.mix(m.noise(.008, 5), lin('#6b645b'), lin('#a39b8f')), 1., normal=m.bump((m.noise(.004, 5), .002)), grime=.4)
    o = lathe([(.0005, .012), (.044, .012), (.0465, .022), (.04, .030), (.02, .034), (.0005, .032)], du, r=.004, seg=48, loc=(0, -.012, zb), part='bin')
    o.V += np.array([(0, 0, .010*lump(v, .025, 2) if v[2] > .02 else 0) for v in o.V])
    pivot('bin', (0, -.012, zb))
    lathe([(.0555, .129), (.0585, .131), (.0585, .148), (.0565, .152), (.056, .205), (.050, .222), (.036, .230), (.0005, .231)], g, r=.004, seg=88, loc=(0, -.012, zb))
    lathe([(.0588, .1375), (.0594, .1385), (.0594, .1415), (.0588, .1425)], ac, seg=88, loc=(0, -.012, zb))
    for k in range(44):  # exhaust slits
        q = 2*pi*k/44
        box(.0032, .002, .030, dk, b=.0008, loc=(.0562*cos(q), -.012+.0562*sin(q), zb+.180), rot=(0, 0, math.degrees(q)+90), inst='slit')
    # handle loop and battery
    tube([(0, .030, zb+.215), (0, .070, zb+.222), (0, .112, zb+.195), (0, .122, zb+.140), (0, .106, zb+.085), (0, .070, zb+.066), (0, .035, zb+.075)], [.018, .0155, .0158, .0165, .0165, .017, .019], dk, cr=8, seg=28, flat=1.1)
    prism(rrect(.052, .070, .010, 6), .040, g, b=.005, loc=(0, .098, zb+.052))
    for k in range(3):
        cyl(.0017, .001, plain('lamp', '#8fe0ff', .4, emit='#58c0f0'), axis='y', loc=(-.008+k*.008, .1335, zb+.052), seg=12, b=0)
    box(.013, .010, .028, ac, b=.004, loc=(0, .098, zb+.145), rot=(12, 0, 0), part='trigger')
    pivot('trigger', (0, .10, zb+.158))
    place(S['objs'][n:], Matrix.Translation((0, .03, .046))@Matrix.Rotation(math.radians(-13), 4, 'X'))
    M = Matrix.Translation((0, .03, .046))@Matrix.Rotation(math.radians(-13), 4, 'X')
    for q in ('bin', 'trigger'):
        S['pivots'][q] = Vector(M[:3, :3]@S['pivots'][q]+M[:3, 3])
    del rl, ch
    return 'Cordless stick vacuum', 'vacuum cleaner cordless stick hoover floor dust appliance cleaning', {}


MODELS = [mop_bucket, string_mop, broom, dustpan_brush, spray_bottle, rubber_gloves, plunger, sponges, squeegee, wet_floor_sign, scrubbing_brush, stick_vacuum]
