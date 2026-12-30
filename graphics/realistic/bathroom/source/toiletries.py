"""Bottles, brushes, soap and other small things that live by the basin."""
from forge import *
from accessories import lump


def label(w, h, draw, px=900, bg=None):
    p = Pen(w, h, px, bg)
    draw(p)
    return p.image()


def pump(loc, mat, stem, part='pump', yaw=0, s=1.):
    """Lotion pump: ribbed collar, stem and a flat spout."""
    n = len(S['objs'])
    lathe([(.0125*s, 0), (.0135*s, .001), (.0135*s, .013*s), (.0125*s, .0145*s), (.006*s, .015*s)], mat, r=.0008, seg=48, cap1=True)
    for k in range(30):
        a = 2*pi*k/30
        cyl(.0007*s, .010*s, mat, seg=6, b=0, loc=(.0135*s*cos(a), .0135*s*sin(a), .007*s), inst='rib')
    cyl(.0038*s, .024*s, stem, loc=(0, 0, .026*s), part=part, seg=24)
    lathe([(.0075*s, .036*s), (.0095*s, .038*s), (.0095*s, .044*s), (.0085*s, .0465*s), (.0005, .047*s)], mat, r=.0012, seg=36, part=part, cap0=True)
    tube([(0, 0, .042*s), (0, -.018*s, .0425*s), (0, -.031*s, .0405*s), (0, -.034*s, .0365*s)], [.0055*s, .0046*s, .0038*s, .0034*s], mat, seg=24, cr=7, flat=1.25, part=part)
    place(S['objs'][n:], Matrix.Translation(loc)@Matrix.Rotation(math.radians(yaw), 4, 'Z'))


def soap_dispenser():
    m = Mat('stone')
    chips, cell, edge = m.voro(.006, 'CELL'), m.voro(.0022, 'CELL'), m.voro(.006, 'DISTANCE_TO_EDGE')
    fine = m.noise(.0012, 3)

    def speck(c, d, e, f):
        pal = np.array([lin(x) for x in ('#d9d4ca', '#8c8a86', '#d9d4ca', '#b49a7e', '#cfc9bd', '#5e5c5a', '#e2ddd3', '#d9d4ca')], 'f')
        a = pal[np.minimum((c*8).astype(int), 7)]*np.where(e > .1, 1, 0)[:, None]+pal[0]*np.where(e > .1, 0, 1)[:, None]
        return (np.where((d > .9)[:, None], pal[5], a))*(.93+.14*f)[:, None]
    stone = m.out(m.fn(speck, chips, cell, edge, fine), m.rng(m.noise(.02, 5), .3, .7, .32, .5), normal=m.bump((m.noise(.004, 3), .00008)), gdist=.02)
    lathe([(.0315, 0), (.034, .002), (.0345, .12), (.0325, .1235), (.013, .1245)], stone, r=.002, cap0=True, cap1=True)
    st = metal('#c9cacb', .22, brush=(1, 1, .05))
    pump((0, 0, .1243), st, st, yaw=-14)
    return 'Soap dispenser', 'soap dispenser pump liquid terrazzo stone basin bathroom', dict(px=1024)


def soap_dish():
    c = ceramic('#dfe3e1')
    P = [(.001, -.02, 0, .046, .032, 3), (.004, 0, 0, .054, .04, 3), (.014, 0, 0, .065, .048, 3.2), (.0205, 0, 0, .0685, .0515, 3.2), (.0215, 0, 0, .0665, .0495, 3.2), (.0185, 0, 0, .062, .045, 3.2), (.0125, 0, 0, .056, .039, 3.2), (.0105, 0, 0, .045, .03, 3), (.0103, 0, 0, .001, .001)]
    P[0] = (0, 0, 0, .05, .036, 3)
    loft(P, c, seg=96, smooth=5, cap0=True, cap1=True)
    for i in range(5):
        tube([(-.043, -.022+i*.011, .0103), (-.03, -.022+i*.011, .0126), (.03, -.022+i*.011, .0126), (.043, -.022+i*.011, .0103)], .0019, c, seg=12, cr=5)
    # a used bar: worn dish in the middle, soft edges, dried foam at the rim
    m = Mat('soap')
    veil = m.noise(.018, 5, (1, 2.2, 1))
    soap = m.out(m.mix(m.rng(veil, .3, .8), lin('#ebe3c2'), lin('#f0e9d1')), m.rng(m.noise(.02, 5), .3, .7, .28, .52), normal=m.bump((m.noise(.012, 3), .0005), (m.noise(.0015, 2), .00004)), grime=.12)
    R = [(0, 0, 0, .030, .0165, 2.7), (.0012, 0, 0, .0360, .0220, 2.7), (.005, 0, 0, .0400, .0257, 2.7), (.0108, 0, 0, .0412, .0268, 2.7), (.0155, 0, 0, .0398, .0256, 2.7), (.0188, 0, 0, .0367, .0230, 2.7), (.0208, 0, 0, .0320, .0190, 2.6), (.0214, 0, 0, .024, .014, 2.5), (.0208, 0, 0, .012, .006), (.0205, 0, 0, .0005, .0005)]
    o = loft(R, soap, seg=80, smooth=5, cap0=True, cap1=True, part='soap')
    warp(o, lambda x, y, z: (x*(1+.03*lump((y, z, 0), .03)), y*(1-.07*(1-(x/.042)**2))+.0008*lump((x, z, 0), .02), z+.0012*lump((x, y, 0), .03)*(z/.02)))
    move(o, (.002, .001, .0133), (0, 0, 7))
    # pressed oval
    tube([(.0245*cos(a), .0125*sin(a)*(1-.07), .0349) for a in np.linspace(0, 2*pi, 80, endpoint=False)], .0006, soap, seg=8, closed=True, part='soap', rot=(0, 0, 7), loc=(.002, .001, -.0004))
    return 'Soap bar on a dish', 'soap bar dish ceramic basin bathroom', dict(px=1024)


def toothbrush(M, col, part):
    n = len(S['objs'])
    b, g, w = plastic('#f1f2f2', .22), rubber(col, .5), plastic('#f7f8f8', .5)
    tube([(0, 0, 0), (0, .001, .02), (0, -.0015, .05), (0, .0015, .085), (0, 0, .115), (0, 0, .15), (0, .0005, .166)], [.0052, .0066, .0056, .006, .0036, .0028, .003], b, seg=24, cr=8, flat=1.25, part=part)
    tube([(0, -.0035, .012), (0, -.0052, .035), (0, -.0042, .06), (0, -.0022, .078)], [.0022, .0036, .0034, .0012], g, seg=16, cr=8, flat=1.3, part=part)
    prism(rrect(.0118, .026, .0055, 8), .0044, b, axis='y', b=.0016, loc=(0, 0, .178), part=part)
    for i in range(5):
        for j in range(11):
            x, z = (i-2)*.0021, .1665+j*.0023
            if abs(i-2) == 2 and j in (0, 10):
                continue
            c = w if (i+j) % 4 else plastic(col, .5)
            o = cyl(.00092, .0105+.0008*(j % 2), c, axis='y', seg=8, b=0, loc=(x, -.0072, z), part=part)
            o.inst = 'tuft'+str((i+j) % 4 == 0)
    place(S['objs'][n:], M)


def toothbrush_cup():
    gl = glass('#eef4f3')
    lathe([(.0005, .0012), (.026, .0010), (.0295, 0), (.0335, .002), (.0365, .098), (.0355, .0988), (.0345, .098), (.0322, .0058), (.0305, .0040), (.0005, .0038)], gl, r=.0012, seg=80)
    for k, (yaw, tilt, col) in enumerate(((35, 17, '#2f7f8c'), (205, 16, '#d8694f'))):
        M = Matrix.Rotation(math.radians(yaw), 4, 'Z')@Matrix.Translation((0, -.021, .006))@Matrix.Rotation(math.radians(-tilt), 4, 'X')@Matrix.Rotation(math.radians(180), 4, 'Z')
        toothbrush(M, col, f'brush-{k+1}')
    return 'Toothbrushes in a glass', 'toothbrush cup glass tumbler dental basin bathroom', dict(px=1024)


def electric_toothbrush():
    b, g, ch = plastic('#f3f4f5', .2), rubber('#3c6f8f', .5), metal()
    # charger
    lathe([(.026, 0), (.028, .002), (.0275, .014), (.024, .018), (.012, .0185)], b, r=.003, cap0=True, cap1=True)
    cyl(.0052, .012, b, loc=(0, 0, .024), seg=24)
    tube([(0, .024, .006), (0, .045, .005), (.02, .07, .0035), (.06, .085, .0025), (.10, .06, .0025), (.085, .025, .0025), (.05, .035, .0025), (.055, .07, .0062), (.095, .092, .0040), (.118, .098, .0095)], .0021, b, cr=10, seg=10)
    plug((.146, .104, .0106), 12, '#f3f4f5')
    z = .0205
    R = [(z, 0, 0, .0125, .0125), (z+.003, 0, 0, .0138, .0138), (z+.03, 0, 0, .0145, .0145), (z+.08, 0, 0, .0148, .0148), (z+.125, 0, 0, .0132, .0132), (z+.15, 0, 0, .0095, .0095), (z+.158, 0, 0, .0068, .0068), (z+.16, 0, 0, .004, .004)]
    loft(R, b, seg=48, smooth=6, cap0=True, cap1=True, part='handle')
    # soft grip, button and light
    P = []
    for t in np.linspace(0, 1, 26):
        zz = z+.028+t*.105
        r = np.interp(zz-z, [0, .03, .08, .125, .15], [.0125, .0145, .0148, .0132, .0095])+.0008
        half = .95*math.sqrt(max(0, 1-(2*t-1)**4))+.02
        P.append([(r*sin(a), -r*cos(a), zz) for a in np.linspace(-half, half, 16)])
    grid(P, g, part='handle', angle=70)
    prism([(.0052*cos(a), .0068*sin(a)) for a in np.linspace(0, 2*pi, 32, endpoint=False)], .003, plastic('#e9ecee', .3), axis='y', b=.001, loc=(0, -.0142, z+.105), part='handle')
    prism(rrect(.0022, .007, .001, 4), .001, plain('light', '#7ff0b0', .4, emit='#38d080'), axis='y', b=.0002, loc=(0, -.0149, z+.05), part='handle')
    # head
    tube([(0, 0, z+.159), (0, 0, z+.175), (0, .0005, z+.2), (0, .001, z+.214)], [.0055, .0044, .0034, .0036], b, seg=28, cr=6, part='head')
    cyl(.0014, .0025, ch, loc=(0, 0, z+.1605), part='head', seg=20)
    cyl(.0068, .006, b, axis='y', loc=(0, -.001, z+.218), b=.0015, part='head', seg=40)
    for k in range(3):
        m = (1, 7, 14)[k]
        for j in range(m):
            a = 2*pi*j/m
            o = cyl(.00095, .0085, plastic('#f7f8f8' if (j+k) % 3 else '#5aa0c4', .5), axis='y', seg=8, b=0, loc=(k*.0025*cos(a), -.0076, z+.218+k*.0025*sin(a)), part='head')
            o.inst = 'tuft'+str(bool((j+k) % 3))
    pivot('head', (0, 0, z+.159))
    pivot('handle', (0, 0, z))
    return 'Electric toothbrush', 'toothbrush electric charger dental basin bathroom', dict(px=1024)


def toothpaste():
    L, W = .135, .052

    def draw(p):
        p.rect(0, 0, L, W*1.02, '#f4f7f7')
        p.poly([(-L/2, -W*.52), (-L/2, -.004), (-.02, -.017), (.03, -.012), (L/2, .006), (L/2, -W*.52)], '#1f8a8c')
        p.poly([(-L/2, -.0045), (-.02, -.0175), (.03, -.0125), (L/2, .0055), (L/2, .0085), (.03, -.0095), (-.02, -.0145), (-L/2, -.0015)], '#7cc7b4')
        p.text('FRESH MINT', -.004, .009, .0088, '#175f66', .17)
        p.text('FLUORIDE TOOTHPASTE', -.004, -.0025, .0032, '#175f66', .13)
        p.text('75 ML', .052, -.0165, .003, '#f4f7f7', .14)
    pic = label(L, W*1.02, draw, 1400)
    m = plastic('#f4f7f7', .3, decals=[(pic, 0, 0, L, W*1.02, dict(rough=.26, face=(0, 0, 1)))])
    rows = []
    n = 72
    for i, s in enumerate(np.linspace(0, 1, 70)):
        t = s**1.0
        w = W/2*(1-.02*s)*(1 if s < .9 else 1-.42*((s-.9)/.1)**2)
        h = .0012+.0165*min(1, s/.75)**.8*(1 if s < .9 else 1-.1*((s-.9)/.1))
        row = []
        for a in np.linspace(0, 2*pi, n, endpoint=False):
            c, si = cos(a), sin(a)
            e = 1-.45*min(1, s/.8)
            x = math.copysign(abs(c)**(e), c)*w
            y = math.copysign(abs(si)**(e), si)*h
            dent = .0035*math.exp(-((s-.42)**2/.012+(x-.006)**2/.00018))+.0022*math.exp(-((s-.25)**2/.006+(x+.012)**2/.0001))
            crease = .0006*sin(s*70+x*300)*max(0, 1-s*3)
            if si > 0:
                y -= dent*min(1, h/.006)
                y += crease
            row.append((-L/2+t*L, -x, y+h*.0))
        rows.append(row)
    o = grid(rows, m, wrapu=True, cap0=True, cap1=True, flip=True, angle=70)
    # flat projection so the print lies along the top
    o.UV = np.stack([o.V[o.T][..., 0], o.V[o.T][..., 1]], 2)
    nz = np.cross(o.V[o.T[:, 1]]-o.V[o.T[:, 0]], o.V[o.T[:, 2]]-o.V[o.T[:, 0]])[:, 2] > 0
    o.UV[~nz] = o.UV[~nz]*[1, -1]
    o.C = nz.astype(int)
    lay = .0175
    o.V[:, 2] += lay
    # keep the back in touch with the table
    o.V[:, 2] -= (1-np.clip((o.V[:, 0]+L/2)/L, 0, 1))*.0163
    # crimp
    for i in range(16):
        cyl(.0005, .0042, plastic('#f4f7f7', .3), axis='x', seg=6, b=0, loc=(-L/2+.004, -W/2+.0025+i*W/16.4, .0026), inst='crimp')
    c = plastic('#1f8a8c', .28)
    cyl(.0095, .004, plastic('#f4f7f7', .3), axis='x', loc=(L/2+.001, 0, lay))
    lathe([(.0142, 0), (.0146, .001), (.0135, .021), (.0125, .0222), (.0005, .0225)], c, r=.001, seg=60, loc=(L/2+.003, 0, lay), rot=(0, 90, 0), part='cap', cap0=True)
    for k in range(28):
        a = 2*pi*k/28
        cyl(.0007, .017, c, axis='x', seg=6, b=0, loc=(L/2+.0135, .0142*cos(a), lay+.0142*sin(a)), part='cap', inst='rib')
    pivot('cap', (L/2+.003, 0, lay))
    M = Matrix.Rotation(.22, 4, 'Z')@Matrix.Rotation(.30, 4, 'X')  # rolled over a little, so the print faces the room
    place(S['objs'], M)
    S['pivots']['cap'] = Vector(M[:3, :3]@S['pivots']['cap'])
    return 'Toothpaste tube', 'toothpaste tube mint dental basin bathroom', dict(px=2048)


def shampoo_bottles():
    def bottle(x, y, yaw, W, D, H, col, cap, draw, part, pumpy):
        n = len(S['objs'])
        w, h = W*1.55, H*.72
        pic = label(w, h, draw, 900)
        rear = back_label(W*.74, H*.58, 'HOW TO USE', '#3c4a3f' if pumpy else '#f5efe6', '#f3efe4' if pumpy else None, 3)
        m = plastic(col, .24, decals=[(pic, 0, H*.44, w, h, dict(rough=.34))]+[(rear, s*perimeter(W/2, D/2, 3)/2, H*.46, W*.74, H*.58, dict(rough=.34)) for s in (-1, 1)])
        loft([(0, 0, 0, W/2-.006, D/2-.006, 3), (.001, 0, 0, W/2-.003, D/2-.003, 3), (.005, 0, 0, W/2, D/2, 3), (H*.5, 0, 0, W/2, D/2, 3), (H*.82, 0, 0, W/2-.001, D/2-.0005, 3), (H*.93, 0, 0, W/2-.007, D/2-.004, 2.8), (H*.985, 0, 0, W/2-.02, D/2-.0085, 2.3), (H, 0, 0, .0125, .0125, 2)], m, seg=96, smooth=6, cap0=True, cap1=True)
        if pumpy:
            pump((0, 0, H-.001), cap, cap, part=part)
        else:
            lathe([(.0155, 0), (.0162, .001), (.0162, .028), (.0145, .0305), (.0005, .031)], cap, r=.0015, seg=56, loc=(0, 0, H-.001), part=part, cap0=True)
            lathe([(.01635, .0195), (.01585, .0199), (.01635, .0203)], cap, seg=56, loc=(0, 0, H-.001), part=part)
        place(S['objs'][n:], Matrix.Translation((x, y, 0))@Matrix.Rotation(math.radians(yaw), 4, 'Z'))

    def a(p):
        p.rect(0, .012, .058, .06, '#f3efe4', .002).text('SHAMPOO', 0, .028, .0062, '#3c4a3f', .15).line([(-.02, .019), (.02, .019)], '#3c4a3f', .0004)
        p.text('ROSEMARY & SAGE', 0, .0125, .0029, '#3c4a3f', .13).text('400 ML', 0, -.011, .0027, '#3c4a3f', .13)
        for i in range(7):
            s = -1 if i % 2 else 1
            p.poly([(s*.0006, -.003+i*.0018), (s*.005, .000+i*.0018), (s*.0066, .0032+i*.0016), (s*.003, .0016+i*.0018)], '#6d8468')

    def b(p):
        p.text('CONDITIONER', 0, .030, .0056, '#f5efe6', .15).line([(-.024, .0225), (.024, .0225)], '#f5efe6', .0004)
        p.text('ARGAN OIL', 0, .016, .0032, '#f5efe6', .13).text('SMOOTH FINISH', 0, .0095, .0026, '#f5efe6', .12).text('300 ML', 0, -.032, .0026, '#f5efe6', .13)
        p.disc(0, -.010, .009, None, '#f5efe6', .0005).disc(0, -.010, .0055, None, '#f5efe6', .0004)
    bottle(-.043, 0, 8, .078, .046, .165, '#7f9a80', plastic('#26302a', .3), a, 'pump', True)
    bottle(.043, -.006, -10, .066, .042, .172, '#b7674a', plastic('#efe6d8', .25), b, 'cap', False)
    return 'Shampoo and conditioner', 'shampoo conditioner bottle pump toiletries shower bathroom', {}


def hair_dryer():
    b, d, ch = plastic('#2b2d31', .36, grain=.00003), plastic('#17181a', .5), metal('#b9a07c', .2)
    # barrel along -X, resting on a table on its side: build upright then lay down
    n = len(S['objs'])
    R = [(-.075, .0245), (-.062, .0262), (-.03, .031), (.005, .0385), (.04, .0425), (.072, .0425), (.09, .0395), (.097, .034)]
    pr = catmull(R, 7)
    lathe([(r, z) for z, r in pr], b, seg=80)
    lathe([(.0425, .0705), (.0433, .071), (.0433, .0735), (.0425, .074)], ch, seg=80, r=.0004)
    # intake grille
    for k in range(1, 7):
        tube([(k*.0052*cos(a), k*.0052*sin(a), .0965-.00018*k*k) for a in np.linspace(0, 2*pi, 48, endpoint=False)], .0009, d, seg=8, closed=True)
    for k in range(6):
        a = pi*k/6
        tube([(.033*cos(a), .033*sin(a), .0905), (0, 0, .0960), (-.033*cos(a), -.033*sin(a), .0905)], .0009, d, seg=8, cr=6)
    cyl(.033, .002, plastic('#0c0c0d', .7), loc=(0, 0, .086))
    # nozzle
    lathe([(.0258, -.062), (.0268, -.064), (.0262, -.078), (.0245, -.079)], d, r=.001, seg=72, part='nozzle')
    P = []
    for t in np.linspace(0, 1, 16):
        rx, ry = .0262*(1-t)+.034*t, .0262*(1-t)+.0062*t
        P.append([(*se(a, rx, ry, 2+2.5*t), -.076-.045*t) for a in np.linspace(0, 2*pi, 72, endpoint=False)])
    Q = [[(x*.93, y*(.93 if t < 8 else .8), z) for x, y, z in r] for t, r in enumerate(P)]
    grid(P+Q[::-1], d, wrapu=True, part='nozzle', flip=True, angle=50)
    cyl(.022, .002, plastic('#0c0c0d', .7), loc=(0, 0, -.072), part='nozzle')
    pivot('nozzle', (0, 0, -.062))
    # handle down (+Y here), with trim, switches and a hanging loop
    H = [(.018, 0, .038, .016, .0195, 2.4), (.045, 0, .034, .0155, .019, 2.4), (.08, 0, .029, .0155, .0185, 2.4), (.115, 0, .025, .0165, .0195, 2.4), (.138, 0, .022, .0165, .0195, 2.4), (.146, 0, .0215, .0135, .0165, 2.4)]
    o = loft(H, b, seg=56, smooth=6, cap1=True)
    o.V = np.stack([o.V[:, 0], o.V[:, 2], o.V[:, 1]], 1)
    o.T, o.UV = o.T[:, ::-1], o.UV[:, ::-1]
    for k, z in enumerate((.066, .087)):
        box(.011, .015, .005, plastic('#4a4d52', .4), b=.0018, loc=(0, z, .0305-.0105*0-.0005*k-.022+.0035), part=f'switch-{k+1}')
        for j in range(3):
            box(.008, .0011, .0012, ch, b=.0004, loc=(0, z-.003+.003*j, .0092-.0005*k), part=f'switch-{k+1}')
    # flex with a strain relief, looping over the table to its plug
    tube([(0, .145, .0215), (0, .158, .021)], [.0065, .0045], d, seg=20)
    for k in range(5):
        cyl(.0062-.0004*k, .0011, d, axis='y', loc=(0, .1475+k*.0025, .0213), seg=24, b=.0004)
    # the dryer lies on its side, rolled until the handle touches the table
    B = np.eye(4)
    B[:3, :3] = [[0, 0, 1], [0, -1, 0], [1, 0, 0]]
    M = Matrix.Translation((0, 0, .0434))@Matrix.Rotation(math.radians(10.3), 4, 'X')@B
    place(S['objs'][n:], M)
    for q in ('nozzle', 'switch-1', 'switch-2'):
        if q in S['pivots']:
            S['pivots'][q] = Vector(M[:3, :3]@S['pivots'][q]+M[:3, 3])
    tube([(.0212, -.150, .0172), (.0212, -.176, .0110), (.032, -.208, .0034), (.075, -.232, .0032), (.135, -.220, .0032), (.170, -.170, .0032), (.150, -.118, .0032), (.108, -.112, .0032), (.092, -.155, .0032), (.115, -.200, .0050), (.139, -.2205, .0094), (.170, -.232, .0060), (.206, -.226, .0098)], .0031, plastic('#1d1e20', .5), cr=12, seg=12)
    plug((.2355, -.2165, .0106), 18)
    return 'Hair dryer', 'hair dryer blower styling appliance bathroom', {}


def razor():
    ch, tw = metal(), metal('#cfd0d1', .16)
    z = .0125
    # knurled safety-razor handle lying down
    lathe([(.0005, -.045), (.0055, -.045), (.0062, -.043), (.0062, -.038), (.0050, -.036), (.0050, .028), (.0062, .030), (.0062, .034), (.0045, .037), (.0042, .044)], ch, r=.0008, seg=48, loc=(0, 0, z), rot=(0, 90, 0), cap1=True)
    m = Mat('knurl')

    def kn(u, v):
        a, b = (u+v)/.0014, (u-v)/.0014
        return np.abs(np.sin(pi*a))*np.abs(np.sin(pi*b))
    k = m.out(lin('#d6d7d8'), .12, 1., m.bump((m.fn(kn, m.u(0), m.u(1)), .0005)), grime=.45, gdist=.004)
    lathe([(.0050, -.034), (.0056, -.0335), (.0056, .0255), (.0050, .026)], k, seg=48, loc=(0, 0, z), rot=(0, 90, 0), dens=2.5)
    # head: base comb, blade, curved cap, at the +X end
    n = len(S['objs'])
    P = [[(x, .0128*sin(a), .0050-.0052*(1-cos(a*1.0))*1.4) for x in (-.0205, .0205)] for a in np.linspace(-1.05, 1.05, 24)]
    grid_rows = [[(-.0205+.041*i/20, r[0][1], r[0][2]) for i in range(21)] for r in P]
    sheet(grid_rows, .0014, ch, angle=50)
    box(.0425, .0215, .0002, tw, b=0, loc=(0, 0, .0009))
    box(.041, .0195, .0022, ch, b=.0009, loc=(0, 0, -.0006))
    for i in range(15):
        for s in (-1, 1):
            box(.0014, .004, .0016, ch, b=.0005, loc=(-.0189+i*.0027, s*.0108, -.0007), inst='tooth')
    cyl(.0045, .006, ch, loc=(0, 0, -.004))
    place(S['objs'][n:], Matrix.Translation((.0505, 0, z))@Matrix.Rotation(math.radians(90), 4, 'Y')@Matrix.Rotation(math.radians(90), 4, 'Z'))
    place(S['objs'], Matrix.Rotation(math.radians(20), 4, 'Z'))
    return 'Safety razor', 'razor shaving safety chrome knurled bathroom', dict(px=1024)


def sea_sponge():
    m = Mat('sponge')
    a, b, c = m.voro(.0095), m.voro(.0042), m.noise(.0022, 4)
    pit = m.fn(lambda x, y, n: np.clip((x-.18)/.35, 0, 1)*.75+np.clip((y-.15)/.4, 0, 1)*.3+.25*n, a, b, c)
    col = m.mix(pit, lin('#7a5427'), lin('#e2bd76'))
    s = m.out(col, .95, normal=m.bump((pit, .0022)), grime=.55, gdist=.012, gcol=(.35, .24, .12))
    th, ph = np.linspace(-pi/2+.02, pi/2-.02, 110), np.linspace(0, 2*pi, 200, endpoint=False)
    T, P = np.meshgrid(th, ph, indexing='ij')
    d = np.stack([np.cos(T)*np.cos(P), np.cos(T)*np.sin(P), np.sin(T)], 2)
    base = d*np.array([.068, .052, .038])
    q = base.reshape(-1, 3).astype('f')

    def vor(per):
        o = np.empty(len(q), 'f')
        K.voro(len(q), fp(q), cf(per), fp(np.ones(3, 'f')), 0, fp(o))
        return o.reshape(T.shape)

    def fb(per, seed):
        o = np.empty(len(q), 'f')
        K.fbm(len(q), fp(q), cf(per), fp(np.ones(3, 'f')), cf(3), cf(.55), cf(seed), fp(o))
        return o.reshape(T.shape)-.5
    v1, v2 = vor(.0095), vor(.0042)
    h = .020*fb(.055, 3)-.0052*(1-np.clip((v1-.15)/.33, 0, 1))-.0016*(1-np.clip((v2-.15)/.3, 0, 1))
    V = base+d*h[..., None]
    V[..., 2] = np.maximum(V[..., 2], -.026+.002*fb(.01, 8))
    grid(V, s, wrapu=True, cap0=True, cap1=True, angle=70)
    return 'Sea sponge', 'sponge bath natural sea porous bathroom', {}


def cotton_jar():
    lathe([(.0005, .0013), (.039, .0011), (.0425, 0), (.0465, .002), (.0475, .006), (.0475, .083), (.0462, .0845), (.0448, .083), (.0447, .0066), (.0425, .0042), (.0005, .0040)], glass('#eff5f4'), r=.0014, seg=88)
    w = wood('bamboo', rough=.5)
    lathe([(.0435, .078), (.0435, .0855), (.0485, .0858), (.049, .087), (.049, .095), (.048, .0962)], w, r=.0009, seg=88, part='lid', cap0=True, cap1=True)
    tube([(.0436*cos(a), .0436*sin(a), .0815) for a in np.linspace(0, 2*pi, 72, endpoint=False)], .0012, plain('seal', '#e8eeee', .4), seg=10, closed=True, part='lid')
    pivot('lid', (0, 0, .0855))
    m = Mat('cotton')
    c = m.out(m.mix(m.noise(.004, 4), (.80, .79, .78), (.92, .915, .90)), 1., normal=m.bump((m.noise(.003, 5), .0009), (m.noise(.0007, 3), .0003)), grime=.18, gdist=.01)
    r = random.Random(5)
    pts = []
    while True:  # drop balls to the lowest free spot, on the glass or on each other
        spots = []
        for _ in range(140):
            a, q = r.uniform(0, 2*pi), .0318*math.sqrt(r.random())
            x, y, z = q*cos(a), q*sin(a), .0165+r.uniform(0, .004)
            for o in pts:
                h = .0202**2-(x-o[0])**2-(y-o[1])**2
                if h > 0:
                    z = max(z, o[2]+math.sqrt(h))
            spots.append((z, x, y))
        z, x, y = min(spots)
        if z > .070 or len(pts) == 48:
            break
        pts.append((x, y, z))

    def puff(P, e):
        # loose fibres wound into a soft ball: broad dents, then wisps
        return np.linalg.norm(P, axis=-1)-.0112+.0022*fbm(P+e, .013, 1)+.0011*abs(fbm(P+e, .006, 2, (1, 1, .4)))
    for i, p in enumerate(pts):
        n = len(S['objs'])
        o = blob(lambda P: puff(P, (i % 6)*.05), (-.0142,)*3, (.0142,)*3, .0016, c, inst=f'puff{i % 6}')
        fuzz(o, 260, .0036, '#f4f2ee', seed=i, width=.00013)
        place(S['objs'][n:], Matrix.Translation(p)@euler((r.uniform(0, 6), r.uniform(0, 6), r.uniform(0, 6))))
    return 'Cotton wool jar', 'cotton wool balls jar glass bamboo lid storage bathroom', dict(px=1024)


def rubber_duck():
    y, o_ = plastic('#f2b90f', .3), plastic('#e2650f', .32)
    B = [(0, 0, 0, .020, .024, 2.2, .022), (.0025, 0, 0, .027, .032, 2.2, .030), (.010, 0, 0, .0325, .039, 2.1, .036), (.020, 0, 0, .0345, .043, 2.05, .0375), (.030, 0, .001, .0325, .043, 2, .0345), (.038, 0, -.0005, .0265, .036, 2, .0285), (.043, 0, -.006, .0195, .022, 2, .021), (.046, 0, -.010, .0165, .0165)]
    b = loft(B, y, seg=88, smooth=7, cap0=True, cap1=True)
    warp(b, lambda x, yy, z: (x*(1-.35*max(0, (yy-.02)/.03)**1.5), yy, z+max(0, (yy-.014)/.03)**2*.014*(z/.03)))
    ball(.0228, y, seg=64, loc=(0, -.0125, .0612), scale=(.97, 1, .97))
    # bill
    for up, z0 in ((1, .0588), (-1, .0576)):
        P = []
        for t in np.linspace(0, 1, 14):
            w, h = .0098*(1+.25*sin(pi*t))*(1-.25*t**3), .0042*(1-.75*t)+.0004
            yy = -.033-.0145*t
            P.append([(w*cos(a), yy, z0+up*(h*sin(a) if sin(a) > 0 else .0003*sin(a))+.0022*t*t*up*.6) for a in np.linspace(0, 2*pi, 32, endpoint=False)])
        grid(P, o_, wrapu=True, cap1=True, flip=up > 0, angle=60)
    for s in (-1, 1):
        ball(.0034, plastic('#121212', .12), seg=24, loc=(s*.0098, -.0312, .0677), scale=(.85, .5, 1), rot=(0, 0, s*18))
        ball(.0009, plastic('#ffffff', .2), seg=12, loc=(s*.0094, -.0333, .069))
        # wing, laid on the flank
        P = []
        for t in np.linspace(0, 1, 22):
            yy = -.014+.044*t
            hh = .0105*math.sin(pi*min(1, t*1.08)**.75)**.8+.0004 if t < .925 else .0004
            zz = .0245+.0085*t*t
            P.append([(s*(.0343*math.sqrt(max(.05, 1-(max(0, yy)/.043)**2))-.0022-.0022*cos(a)**2+.0042*max(0, sin(a))*(hh/.0105)), yy, zz+hh*cos(a)) for a in np.linspace(0, 2*pi, 28, endpoint=False)])
        grid(P, y, wrapu=True, cap0=True, cap1=True, flip=s < 0, angle=70)
    return 'Rubber duck', 'rubber duck toy bath yellow floating child bathroom', dict(px=1024)


def hairbrush():
    w = wood('beech', rough=.38)
    pad, pin, tip = rubber('#26272a', .55), metal('#c9cacb', .2), plastic('#111214', .4)
    out = []
    for t in np.linspace(0, 1, 60):
        y = -.115+.235*t
        hw = np.interp(t, [0, .02, .08, .2, .36, .46, .55, .7, .85, .95, 1], [.004, .0085, .0115, .0125, .0095, .011, .021, .0315, .0305, .02, .006])
        out.append((hw, y))
    R = catmull([(h, y) for h, y in out[::3]]+[out[-1]], 5)
    prof = [(x, y) for x, y in R]+[(-x, y) for x, y in R[::-1]]
    b = prism(prof, .012, w, b=.0052, seg=6)
    # grain follows the handle on the sides as well
    v = b.V[b.T]
    b.UV = np.where((b.UV[..., :1]*0+abs(np.cross(v[:, 1]-v[:, 0], v[:, 2]-v[:, 0])[:, 2] /np.maximum(np.linalg.norm(np.cross(v[:, 1]-v[:, 0], v[:, 2]-v[:, 0]), axis=1), 1e-20))[:, None, None]) > .5, b.UV, b.UV[..., ::-1])
    warp(b, lambda x, y, z: (x, y, z+.006-.010*max(0, (-y-.0)/.115)**2*.0+.0025*sin((y+.115)*13)))
    c = (0, .063)

    P = [[(c[0]+.0245*k*cos(a), c[1]+.041*k*sin(a), .0128+.0058*(1-k**2.4)) for a in np.linspace(0, 2*pi, 64, endpoint=False)] for k in np.linspace(1, .02, 14)]
    grid(P, pad, wrapu=True, cap1=True, angle=60)
    for i in range(-4, 5):
        for j in range(-8, 9):
            x, y = i*.0052, j*.0048+(.0024 if i % 2 else 0)
            q = (x/.0222)**2+(y/.0385)**2
            if q > 1:
                continue
            z = .0128+.0058*(1-math.sqrt(q)**2.4)
            tx, ty = x*4.5, y*2.6
            tube([(x, c[1]+y, z-.0006), (x+tx*.012, c[1]+y+ty*.012, z+.0145)], .00048, pin, seg=6, inst='pin')
            ball(.0010, tip, seg=10, loc=(x+tx*.012, c[1]+y+ty*.012, z+.0148), inst='tip')
    return 'Hairbrush', 'hairbrush brush paddle beech wood pins grooming bathroom', {}


MODELS = [soap_dispenser, soap_dish, toothbrush_cup, electric_toothbrush, toothpaste, shampoo_bottles, hair_dryer, razor, sea_sponge, cotton_jar, rubber_duck, hairbrush]
