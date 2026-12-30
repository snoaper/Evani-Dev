"""Towels, paper, bins, scales and other bathroom accessories."""
from forge import *


def lump(co, s, seed=0.):
    return noise((co[0]/s+seed, co[1]/s-seed*2, co[2]/s+seed*3))*.8


def folded(z0, W, D, mat, col, t=.0105, seed=0, yaw=0, load=0., lint=2600):
    """A towel folded in half twice: two nested folds, the round outer one at the front."""
    for turn, r in (('outer', 1.5*t), ('inner', .5*t)):
        k = 0 if turn == 'outer' else 1
        back = D/2-(.004 if k else 0)-.003*sin(seed*3+k)
        front = -D/2+r+(t if k else 0)
        path = [(back, -r)]+[(y, -r) for y in np.linspace(back, front, 17)[1:]]
        path += [(front-r*1.35*sin(a), -r*cos(a)) for a in np.linspace(0, pi, 11)[1:-1]]
        path += [(y, r) for y in np.linspace(front, back+.006*sin(seed+k*2), 17)]
        rows = []
        for j, (y, z) in enumerate(path):
            row = []
            for x in np.linspace(-W/2, W/2, 44):
                e = min(1, (W/2-abs(x))/.02)
                f = min(1, max(0, (y+D/2)/.03))
                sag = (.0035*lump((x*1.3, y*1.2, seed), .11, seed)+.0014*lump((x, y, z*8), .035, seed+k))*(.6+.4*f)
                puff = .0022*(1-e)*(-1 if z > 0 else 1)
                xx = x+.004*lump((z*30+k, y, seed), .09)*(abs(x)/(W/2))**3
                row.append((xx, y+.0022*lump((x, z*20, seed+k), .06), z+2*t+sag*(1-load*.4)+puff))
            rows.append(row)
        o = sheet(rows, t*.86, mat, uv0=(-W/2, 0), loc=(0, 0, z0), rot=(0, 0, yaw), angle=80)
        fuzz(o, lint//4 if k else lint//2, .0022, col, seed=int(seed*7+k+1))
    return 4*t


def towel_stack():
    z = 0
    for i, (c, l) in enumerate((('#e9e6df', '#f4f2ec'), ('#8fa6ab', '#9db3b8'), ('#e9e6df', '#f4f2ec'), ('#5d7681', '#6d8691'))):
        W, D = .335-.006*i+.004*sin(i*4), .225-.004*(i % 2)
        z += folded(z, W, D, fabric('terry_cloth', c), l, seed=i+1.3, yaw=(1.6, -2.1, .9, -1.2)[i], load=(3-i)/3)-.0012
    return 'Folded towel stack', 'towel towels folded stack terry cotton linen bathroom', {'px': 2048}


def rolled_towels():
    """Six rolled hand towels in a woven basket."""
    w1, w2 = wood('wicker', zoom=.6, rough=.6), wood('wicker', '#e2d2ba', zoom=.6, rough=.62)
    A, B, H = .185, .125, .125
    # weave: uprights with strands passing in front and behind by turns
    n = 44
    ang = [2*pi*(i+.5)/n for i in range(n)]
    def at(a, z, off=0.):
        k = 1+.10*z/H
        x, y = se(a, A*k+off, B*k+off, 3.2)
        return x, y, z
    for a in ang:
        tube([at(a, z) for z in np.linspace(.004, H, 6)], .0021, w2, seg=6, angle=80)
    z, r = .007, 0
    while z < H-.006:
        P = []
        for i in range(n*3):
            a = 2*pi*i/(n*3)
            P.append(at(a, z+.0006*sin(a*3+r), .0031*cos(n*a/2+pi*r)))
        tube(P, .0031, w1, seg=6, closed=True, angle=80)
        z, r = z+.0060, r+1
    for zz in (.004, H):
        for q in (0, 1, 2):
            tube([(lambda p: (p[0], p[1], p[2]+.0032*sin(40*a+q*2*pi/3)))(at(a, zz, .0034*cos(40*a+q*2*pi/3))) for a in np.linspace(0, 2*pi, 240, endpoint=False)], .0027, w2, seg=6, closed=True, angle=80)
    prism([se(a, A, B, 3.2) for a in np.linspace(0, 2*pi, 64, endpoint=False)], .006, w2, loc=(0, 0, .006), b=.002)
    cols = [('#e8e4da', '#f3efe6'), ('#a9b8a4', '#b8c6b3'), ('#e8e4da', '#f3efe6'), ('#cfa58f', '#dcb5a0'), ('#e8e4da', '#f3efe6')]
    spots = [(-.105, .052, 0), (0, .05, 3), (.105, .052, -4), (-.054, .122, 5), (.054, .121, -3)]
    for i, ((c, l), (x, zz, yaw)) in enumerate(zip(cols, spots)):
        rolled((x, 0, zz+.004), .0465, .205, fabric('terry_cloth', c), l, yaw, i)
    return 'Rolled towels in a basket', 'towel towels rolled basket wicker woven terry bathroom spa storage', {}


def rolled(loc, R, L, mat, lint, yaw, seed):
    t = .0088
    turns = (R-.004)/t
    a = np.linspace(0, 2*pi*turns, int(30*turns))
    sec = [((.004+t*x/(2*pi))*cos(x+seed), (.004+t*x/(2*pi))*sin(x+seed)) for x in a]
    rows = []
    for (x, z), q in zip(sec, a):
        row = []
        for y in (-L/2, -L/2+.004, -L/2+.012, -L/4, 0, L/4, L/2-.012, L/2-.004, L/2):
            e = max(0, 1-(L/2-abs(y))/.012)
            k = 1-.03*e+.02*lump((x, y, z), .05, seed)
            tele = .006*lump((q*.02, seed, 0), .2)*(1 if y < 0 else -1)*(abs(y)/(L/2))**4
            row.append((x*k, y+tele, z*k))
        rows.append(row)
    o = sheet(rows, t*.8, mat, loc=loc, rot=(0, 0, yaw), angle=80)
    fuzz(o, 700, .002, lint, seed=seed+3)


def hanging(xs, W, front, back, y, z, r, mat, col, seed, lint, t=.0055, amp=.006):
    """A sheet folded over a bar with soft vertical folds that open towards the hem."""
    path = [(-r, -s) for s in np.linspace(front, 0, 44)]+[(-r*cos(a), r*sin(a)) for a in np.linspace(0, pi, 14)[1:-1]]+[(r, -s) for s in np.linspace(0, back, 36)]
    rows = []
    for yy, zz in path:
        d = max(0, -zz)
        k = min(1, d/.35)
        row = []
        for x in np.linspace(-W/2, W/2, 72):
            wave = amp*(k**.8)*(sin(x*2*pi/.115+seed+1.5*lump((x, d, 0), .25, seed))+.7*lump((x*1.2, d*.35, yy > 0), .07, seed+3))
            sag = .0025*lump((x, d, seed), .05)
            sgn = -1 if yy < 0 else 1
            hem = .003*sin(x*9+seed)*k
            row.append((x*(1-.018*k)+.0035*lump((d, seed, yy), .12)*k, yy+(wave if yy < 0 else max(wave*.6, -r*.6))+sag*k+sgn*.0045*k, zz+hem))
        rows.append(row)
    o = sheet(rows, t, mat, loc=(xs, y, z), angle=80)
    fuzz(o, lint, .0021, col, seed=int(seed*3+2))
    return o


def towel_rail():
    ch = metal()
    z, L = .56, .6
    for s in (-1, 1):
        lathe([(.026, 0), (.026, .005), (.024, .008), (.0115, .009), (.0105, .055)], ch, r=.0015, loc=(s*L/2, .07, z), rot=(90, 0, 0))
        ball(.0145, ch, loc=(s*L/2, .008, z))
    cyl(.0085, L, ch, axis='x', loc=(0, .008, z), b=.001)
    F, B = .52, .40
    path = F+B+.045
    a = fabric('terry_cloth', '#dcd8cd', band=((.075, path-.075), .02))
    hanging(-.045, .42, F, B, .008, z+.0008, .0125, a, '#ebe7dc', 1.2, 4000, amp=.012)
    return 'Towel on a rail', 'towel rail bar chrome hanging terry bathroom', {}


def hook_towel():
    """A hand towel caught by its middle on a wall hook."""
    ch = metal('#c4a56c', .24, brush=(1, 1, .05), spots=.6)
    z = .62
    lathe([(.024, 0), (.024, .004), (.021, .007), (.0005, .0075)], ch, r=.0012, loc=(0, .03, z), rot=(90, 0, 0))
    tube([(0, .026, z), (0, .0, z-.004), (0, -.018, z-.014), (0, -.034, z-.004), (0, -.04, z+.018)], [.0075, .0068, .006, .0056, .0062], ch, cr=8, seg=24)
    ball(.0088, ch, loc=(0, -.0402, z+.02), seg=28)
    # radial pleats gathered at the hook, opening out below
    col, H = '#7f9486', .6
    m = fabric('terry_cloth', col, band=((H-.06,), .017))
    rows = []
    n = 150
    for j, s in enumerate(np.linspace(0, 1, 60)):
        d = s*H
        k = 1-math.exp(-(d/.105)**1.25)
        half = .012+.088*k**.75+.018*s
        row = []
        for i in range(n):
            a = 2*pi*i/n
            pleat = 1+(.34*(1-.45*s))*sin(a*9+.7*sin(a*2)+.5*lump((a, s*2, 0), .8))*min(1, .25+k)
            sx = half*(.93+.09*sin(a*3+1))
            sy = (.014+.034*k**.8+.006*s)
            x = sx*cos(a)*(1+.10*(pleat-1))
            y = sy*sin(a)*pleat
            y = min(y, .017)-.021+.002*lump((x, d, y), .03)
            hem = -.035*abs(cos(a))**1.5*s+.018*s*sin(a*2+.6)
            top = .012*max(0, 1-d/.04)*(-sin(a))
            row.append((x+.012*s*sin(d*6), y, z-.008-d+hem+top+.003*lump((x, d, 1), .04)))
        rows.append(row)
    cap = [[(x*.3, (y+.02)*.3-.02, zz+.004) for x, y, zz in rows[0]]]
    o = sheet(cap+rows, .0055, m, wrapu=True, close0=True, angle=80)
    fuzz(o, 4000, .0021, '#8fa395', seed=5)
    return 'Hand towel on a hook', 'towel hook wall brass hanging terry bathroom', {}


def bath_mat():
    W, D = .75, .48
    col = '#a9b5b0'
    m = fabric('terry_cloth', col, zoom=1.7, stripe=(1, .08, .55, '#e6e6df'))
    rows = []
    for y in np.linspace(-D/2, D/2, 100):
        row = []
        for x in np.linspace(-W/2, W/2, 90):
            e = min(W/2-abs(x), D/2-abs(y))
            f = 1-max(0, 1-e/.016)**2.5
            rib = .0016*sin(y*2*pi/.02)*f
            row.append((x+.002*lump((y, 0, 0), .1), y+.0025*lump((x, 0, 1), .13), .003+.0155*f+rib*1.7+.0042*lump((x, y, 0), .07)*f))
        rows.append(row)
    o = grid(rows, m, angle=80)
    fuzz(o, 19000, .0085, '#d3d8d3', seed=2, width=.0012)
    # turned hem and rubber backing
    edge = [(x, y) for x, y in rrect(W-.006, D-.006, .012, 6)]
    prism(edge, .003, rubber('#d8d6cf', .8), b=.0006, loc=(0, 0, .0015))
    return 'Bath mat', 'mat rug bath tufted cotton floor bathroom', {}


def paper_roll(loc, rot, R=.054, W=.1, tail=0., seed=0):
    """Quilted tissue on a card core, with a loose tail."""
    pm = Mat('tissue')
    b = lin('#f4f2ee')
    def quilt(u, v):
        p = .0125  # pressed dots along a diamond lattice, over a fine dimple
        a, c = (u+v)/p, (u-v)/p
        line = np.minimum(abs(a-np.round(a)), abs(c-np.round(c)))*p/1.4142
        dot = .5+.5*np.cos(2*pi*np.where(abs(a-np.round(a)) < abs(c-np.round(c)), c, a)*6)
        return np.clip(line/.0013, 0, 1)**.7+.35*(1-np.clip(line/.0011, 0, 1))*dot+.10*np.sin(2*pi*u/.0013)*np.sin(2*pi*v/.0013)
    paper = pm.out(pm.mix(pm.noise(.03, 3), tuple(x*.96 for x in b), b), .95, normal=pm.bump((pm.fn(quilt, pm.u(0), pm.u(1)), .00042), (pm.noise(.0012, 4), .00012)), grime=.12)
    em2 = Mat('edges')
    end = em2.out(em2.mix(em2.noise(.0007, 3), tuple(x*.82 for x in b), b), .97, normal=em2.bump((em2.noise(.0008, 3), .0005)), grime=.2)
    core = Mat('card')
    cc = core.out(core.mix(core.noise(.004, 5), (.36, .25, .15), (.45, .33, .21)), .9, normal=core.bump((core.noise(.001, 4), .0001)), grime=.3)
    n = 128
    r0 = .0205
    def R_(a, x):
        return R*(1+.006*sin(2*a+seed)+.004*lump((cos(a), sin(a), x*9), .7, seed))
    xs = np.linspace(-W/2, W/2, 26)
    rows = [[(x, R_(a, x)*cos(a), R_(a, x)*sin(a)) for a in np.linspace(0, 2*pi, n, endpoint=False)] for x in xs]
    grid(rows, paper, wrapu=True, loc=loc, rot=rot, angle=80)
    for s in (-1, 1):
        ring = []
        for k, r in enumerate(np.linspace(1, 0, 24)):
            ring.append([(s*W/2-s*(.0005+.0012*abs(lump((r*3, 0, 0), .12, seed))), (r0+(R_(a, s*W/2)-r0)*r)*cos(a), (r0+(R_(a, s*W/2)-r0)*r)*sin(a)) for a in np.linspace(0, 2*pi, n, endpoint=False)])
        grid(ring if s < 0 else ring[::-1], end, wrapu=True, loc=loc, rot=rot)
    prof = [(-W/2+.0008, r0), (W/2-.0008, r0), (W/2-.0008, r0-.0012), (-W/2+.0008, r0-.0012)]
    grid([[(x, r*cos(a), r*sin(a)) for a in np.linspace(0, 2*pi, 64, endpoint=False)] for x, r in prof], cc, wrapu=True, wrapv=True, loc=loc, rot=rot)
    if tail:
        rows = []
        for s in np.linspace(-.05, tail, 40):
            row = []
            for i, x in enumerate(np.linspace(-W/2, W/2, 22)):
                if s < 0:
                    a = pi+s/R
                    y, z = R*1.012*cos(a), -R*1.012*sin(a)
                else:
                    y, z = -R*1.012+.012*(s/tail)**2+.002*sin(x*60+s*30)*s/tail, -s
                if s >= tail-1e-6:
                    z += .0012*((i*7) % 3-1)
                row.append((x, y, z))
            rows.append(row)
        sheet(rows, .0005, paper, loc=loc, rot=rot, angle=80, part='tail')


def toilet_roll():
    paper_roll((0, 0, .05), (0, 90, 0), seed=1)
    # a second roll lying on its side in front, starting to unwind
    paper_roll((.115, -.03, .0535), (0, 0, 24), R=.053, seed=2)
    return 'Toilet rolls', 'toilet roll paper tissue loo bathroom', {'px': 2048}


def toilet_roll_holder():
    ch = metal()
    z = .13
    lathe([(.027, 0), (.027, .005), (.024, .0085), (.0005, .009)], ch, r=.0015, loc=(.085, .085, z+.004), rot=(90, 0, 0))
    tube([(.085, .08, z+.004), (.085, 0, z+.004), (-.075, 0, z+.004), (-.075, 0, z+.022)], .0062, ch, fil=.013, n=8, seg=24)
    # flap cover
    R = .064
    P = [[(x, R*cos(a), R*sin(a)) for x in np.linspace(-.068, .068, 8)] for a in np.linspace(math.radians(38), math.radians(168), 36)]
    sheet(P, .0011, ch, loc=(0, 0, z-.004), part='cover', angle=50)
    pivot('cover', (0, .055, z+.035))
    cyl(.0034, .142, ch, axis='x', loc=(0, .0508, z+.0355), seg=20)
    for s in (-1, 1):
        box(.006, .012, .045, ch, b=.002, loc=(s*.066+(.0 if s > 0 else .0), .054, z+.018))
    box(.14, .012, .008, ch, b=.002, loc=(.012, .056, z+.0005))
    paper_roll((0, 0, z-.0145+.004), (0, 0, 0), R=.05, tail=.11, seed=3)
    return 'Toilet roll holder', 'toilet roll holder chrome cover paper wall bathroom', {}


def toilet_brush():
    st, br = metal('#cfd0d1', .2, brush=(1, 1, .03)), plastic('#f3f3f0', .4)
    lathe([(.046, 0), (.048, .002), (.048, .118), (.0465, .12), (.044, .119), (.0435, .006), (.0005, .005)], st, r=.0012, cap0=True, seg=72)
    lathe([(.0495, .0), (.0495, .006), (.0482, .0075)], rubber(), r=.001, seg=72)
    lathe([(.0445, .121), (.0445, .1235), (.03, .128), (.012, .131), (.0075, .137)], st, r=.002, part='brush', cap0=True)
    cyl(.0065, .25, st, loc=(0, 0, .255), part='brush')
    lathe([(.0066, .36), (.0095, .364), (.0098, .375), (.0098, .392), (.007, .397), (.0005, .398)], st, r=.002, part='brush', seg=36)
    cyl(.012, .07, br, loc=(0, 0, .065), part='brush')
    R = random.Random(4)
    for k in range(420):
        z, a = R.uniform(.035, .098), R.uniform(0, 2*pi)
        L = R.uniform(.024, .029)
        d = Vector((cos(a), sin(a), R.uniform(-.25, .05)))
        b = Vector((cos(a)*.01, sin(a)*.01, z))
        tube([b, b+d*L], .0007, br, seg=4, caps=False, part='brush', inst='bristle')
    pivot('brush', (0, 0, .12))
    return 'Toilet brush', 'toilet brush holder steel cleaning loo bathroom', {}


def pedal_bin():
    st, bk_ = metal('#cfd0d2', .2, brush=(1, 1, .02)), plastic('#1d1e20', .45, grain=.00008)
    H, R = .255, .102
    lathe([(R+.002, .0), (R+.004, .003), (R+.004, .02), (R+.001, .024)], bk_, r=.0015, seg=96, cap0=True)
    lathe([(R, .022), (R, H)], st, seg=96)
    lathe([(R+.0012, H-.012), (R+.0025, H-.010), (R+.0025, H), (R-.003, H+.002), (R-.006, H-.03)], bk_, r=.001, seg=96)
    lathe([(R+.001, H+.0035), (R+.003, H+.005), (R+.003, H+.014), (R-.004, H+.0195), (R*.7, H+.027), (R*.35, H+.031), (.0005, H+.032)], st, r=.004, n=6, seg=96, part='lid', cap0=True)
    box(.05, .022, .03, bk_, b=.004, loc=(0, R+.008, H-.006))
    cyl(.0045, .056, metal(), axis='x', loc=(0, R+.014, H+.006), seg=20)
    pivot('lid', (0, R+.014, H+.006))
    # pedal
    prism(rnd2([(-.031, .0), (.031, 0), (.03, -.044), (-.03, -.044)], .009, True), .006, bk_, b=.0022, part='pedal', loc=(0, -R-.004, .012), rot=(8, 0, 0))
    for i in range(4):
        box(.044-.004*i, .0025, .0015, rubber('#3a3b3e'), b=.0006, loc=(0, -R-.014-.0075*i, .0145-.001*i), part='pedal', rot=(8, 0, 0))
    pivot('pedal', (0, -R, .013))
    # carry handle at the back, liner bucket inside
    tube([(-.05, R*.9, .205), (-.05, R+.03, .2), (.05, R+.03, .2), (.05, R*.9, .205)], .0032, metal(), fil=.012, seg=16)
    lathe([(R-.012, .03), (R-.007, H-.006), (R-.0085, H-.006), (R-.0135, .032), (.0005, .032)], bk_, r=.001, seg=72, part='bucket', cap0=True)
    return 'Pedal bin', 'bin waste trash pedal steel lid bathroom', {}


def bathroom_scales():
    st, bl = metal('#cfd0d2', .24, brush=(.02, 1, 1)), plastic('#e9eaea', .35)
    W, D = .30, .30
    prism(rrect(W, D, .028, 12), .0065, glass('#e3efec'), b=.0014, loc=(0, 0, .0215))
    # printed underside: white panel, steel contact pads, screen
    prism(rrect(W-.012, D-.012, .024, 12), .0008, enamel('#f0f1f1', .25), b=.0002, loc=(0, 0, .0176))
    for s in (-1, 1):
        prism(rrect(.085, .21, .02, 8), .0009, st, b=.0003, loc=(s*.082, -.012, .0249+.0005))
    prism(rrect(.082, .034, .005, 6), .0005, plain('screen', '#0c1110', .15), b=.0001, loc=(0, .112, .0183))
    seven('64.8', .019, plain('digits', '#a9d3cf', .5, emit='#7fd6cf'), (0, .112, .0187))
    prism(rrect(.17, .2, .02, 8), .010, bl, b=.003, loc=(0, 0, .0122))
    for x in (-1, 1):
        for y in (-1, 1):
            cyl(.0215, .012, bl, loc=(x*.112, y*.112, .0112), b=.003)
            cyl(.0165, .0055, rubber('#5a5c5f'), loc=(x*.112, y*.112, .00275), b=.0015)
    return 'Bathroom scales', 'scales weight digital glass bathroom', {}


def shower_caddy():
    ch = metal(rough=.12)
    W, D = .28, .12
    def basket(z, h):
        for zz, r in ((z+h, .003), (z+h*.5, .0018), (z, .0024)):
            tube([(x, y, zz) for x, y in rrect(W, D, .03, 6)], r, ch, closed=True, seg=12)
        for i in range(17):
            x = -W/2+.02+i*(W-.04)/16
            tube([(x, -D/2, z+h-.001), (x, -D/2, z), (x, D/2, z), (x, D/2, z+h-.001)], .0014, ch, fil=.004, n=3, seg=8)
        for i in range(1, 5):
            y = -D/2+i*D/5
            tube([(-W/2, y, z+h-.001), (-W/2, y, z-.002), (W/2, y, z-.002), (W/2, y, z+h-.001)], .0014, ch, fil=.004, n=3, seg=8)
    basket(.02, .055)
    basket(.30, .055)
    for s in (-1, 1):
        tube([(s*.055, D/2+.003, .0), (s*.055, D/2+.003, .2), (s*.055, D/2+.003, .47), (s*.052, D/2+.003, .53), (s*.038, D/2-.004, .575), (s*.018, D/2-.024, .597), (0, D/2-.03, .600)], .0034, ch, cr=8, seg=16)
        lathe([(.014, 0), (.0165, -.004), (.006, -.007), (.005, -.012)][::-1], plain('sucker', '#e4ecec', .2, trans=.8), r=.001, seg=32, loc=(s*.055, D/2+.017, .02), rot=(90, 0, 0))
        tube([(s*.1, -D/2+.0, .02), (s*.1, -D/2+.004, -.002), (s*.1, -D/2-.012, -.012), (s*.1, -D/2-.022, .0)], .0022, ch, cr=6, seg=10)
    return 'Shower caddy', 'shower caddy rack wire basket chrome hanging storage bathroom', {}


def laundry_hamper():
    w1, w2 = wood('wicker', zoom=.6, rough=.62), wood('wicker', '#e2d2ba', zoom=.6, rough=.62)
    A, B, H = .20, .15, .52
    n = 50
    def at(a, z, off=0.):
        k = .9+.1*(z/H)**.8+.03*sin(pi*z/H)
        x, y = se(a, A*k+off, B*k+off, 3.4)
        return x, y, z
    for i in range(n):
        a = 2*pi*(i+.5)/n
        tube([at(a, z) for z in np.linspace(.01, H, 9)], .0032, w2, seg=6, caps=False, angle=80)
    z, r = .014, 0
    while z < H-.008:
        P = [at(2*pi*i/(n*2), z+.0012*sin(4*pi*i/n+r*1.7), .0044*cos(pi*i/2+pi*r+pi/4)*1.3) for i in range(n*2)]
        tube(P, .0062, w1 if r % 14 > 1 else w2, seg=5, closed=True, angle=80, flat=.62)
        z, r = z+.0110, r+1
    def braid(zz, k=1., part='body', off=.004, rr=.0048):
        for q in range(3):
            P = []
            for a in np.linspace(0, 2*pi, 200, endpoint=False):
                x, y, z_ = at(a, min(zz, H), off+rr*cos(34*a+q*2*pi/3))
                P.append((x*k, y*k, zz+rr*sin(34*a+q*2*pi/3)))
            tube(P, .0046, w2, seg=5, closed=True, angle=80, part=part)
    braid(.008)
    braid(H)
    prism([at(a, .02)[:2] for a in np.linspace(0, 2*pi, 72, endpoint=False)], .006, w2, loc=(0, 0, .015), b=.001)
    # lid: weave over a shallow dome
    for k in np.linspace(.97, .05, 19):
        P = []
        for i in range(n*2):
            a = 2*pi*i/(n*2)
            x, y, _ = at(a, H, .012)
            P.append((x*k, y*k, H+.014+.018*(1-k*k)+.0018*cos(pi*i/2+pi*round(k*20)+pi/4)))
        tube(P, .0056, w1, seg=5, closed=True, angle=80, part='lid', flat=.7)
    for i in range(0, n, 2):
        a = 2*pi*(i+.5)/n
        x, y, _ = at(a, H, .012)
        tube([(x*k, y*k, H+.013+.018*(1-k*k)) for k in np.linspace(1, .05 if i % 8 == 0 else .4, 6)], .0028, w2, seg=6, part='lid', caps=False, angle=80)
    braid(H+.0125, 1.0, 'lid', .012)
    tube([(-.05, 0, H+.034), (-.045, 0, H+.052), (.045, 0, H+.052), (.05, 0, H+.034)], .006, wood('wicker', '#c0a888', zoom=.6), fil=.015, seg=14, part='lid')
    pivot('lid', (0, B, H+.01))
    # cotton liner folded over the rim
    P = []
    for zz, off in ((H-.25, -.012), (H-.02, -.010), (H+.004, -.006)):
        P.append([at(a, min(zz, H), off)[:2]+(zz,) for a in np.linspace(0, 2*pi, 144, endpoint=False)])
    sheet(P, .0012, fabric('rough_linen', '#e6e0d2'), wrapu=True, part='liner')
    return 'Woven laundry hamper', 'laundry hamper basket wicker woven lid storage bathroom', {}


def tissue_box():
    W, D, H = .125, .125, .13
    m = Mat('card')
    cell, edge, spread_ = m.voro(.017, 'CELL', (1, 1, 1)), m.voro(.017, 'DISTANCE_TO_EDGE'), [lin(q) for q in ('#6f8f86', '#c9b79a', '#4f6d70', '#d99f7e')]
    base = lin('#ece8de')

    def chips(c, e):
        pick = np.array([base, *spread_, base, base], 'f')[np.minimum((c*7).astype(int), 6)]
        return np.where((e > .11)[:, None], pick, np.array(base, 'f'))
    card = m.out(m.fn(chips, cell, edge), .42, normal=m.bump((m.noise(.0008, 3), .00002)), grime=.15)
    oval = [(.043*cos(a), .020*sin(a)) for a in np.linspace(0, 2*pi, 40, endpoint=False)]
    t = .0012
    prism(rrect(W, D, .0025, 4), H, card, b=.0004, loc=(0, 0, H/2), holes=[rrect(W-2*t, D-2*t, .001, 3)])
    prism(rrect(W, D, .0025, 4), .0012, card, b=.0004, loc=(0, 0, H+.0002), holes=[oval])
    box(W-.003, D-.003, .001, card, b=0, loc=(0, 0, .002))
    pm = Mat('tissue')
    c = lin('#f7f6f3')
    paper = pm.out(pm.mix(pm.noise(.02, 4), tuple(x*.96 for x in c), c), .95, normal=pm.bump((pm.noise(.0011, 4), .0002)), grime=.1)
    # a tissue pulled up through the slot
    rows = []
    for s in np.linspace(0, 1, 46):
        row = []
        for u in np.linspace(-1, 1, 70):
            w = .034+.045*s**.8
            fold = (.006+.014*s)*sin(u*7.5+1.2*s)+.007*s*sin(u*15+2)
            peak = .085-.034*abs(u)**1.6-.02*(u-.25)**2
            lean = .022*s**2*(1+.4*sin(u*3))
            row.append((u*w*(1-.12*s*s)+.006*s, fold*.8-lean, H-.022+(.022+peak)*s+.004*lump((u, s*2, 0), .3)))
        rows.append(row)
    sheet(rows, .0005, paper, part='tissue', angle=80)
    return 'Tissue box', 'tissue box paper cube tissues bathroom', {}


MODELS = [towel_stack, rolled_towels, towel_rail, hook_towel, bath_mat, toilet_roll, toilet_roll_holder, toilet_brush, pedal_bin, bathroom_scales, shower_caddy,
          laundry_hamper, tissue_box]
