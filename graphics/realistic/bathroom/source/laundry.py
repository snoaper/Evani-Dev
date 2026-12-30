"""Washing, drying and ironing."""
from forge import *
from toiletries import label


def screw(loc, axis='y', r=.004):
    cyl(r, .0016, metal(rough=.25), axis=axis, loc=loc, seg=20, b=.0005, inst='screw'+axis)


def foot(x, y, r=.02, h=.022):
    cyl(r, h*.55, rubber(), loc=(x, y, h*.275), seg=28, inst='foot')
    cyl(r*.4, h, metal(rough=.3), loc=(x, y, h*.55), seg=16, inst='stem')


def top_load_washer():
    w, st, dk = enamel('#eef0f0', .22), metal('#cfd1d3', .24, brush=(1, 1, .04)), plastic('#2a2d31', .35)
    W, D, H, z0 = .69, .66, .92, .025
    for x in (-1, 1):
        for y in (-1, 1):
            foot(x*(W/2-.05), y*(D/2-.05))
    # cabinet shell with a pressed front panel, open at the top
    prism(rrect(W, D, .022, 6), H-z0-.03, w, b=.003, loc=(0, 0, z0+(H-z0-.03)/2), holes=[rrect(W-.03, D-.03, .014, 5)])
    prism(rrect(W-.10, H-.22, .03, 8), .005, w, axis='y', b=.0024, loc=(0, -D/2-.001, z0+.42))
    # top deck with a round-cornered opening
    cy = -.045
    prism(rrect(W+.006, D+.006, .026, 8), .034, w, b=.009, seg=5, loc=(0, 0, H-.017), holes=[rrect(.52, .44, .07, 10, cy=cy)])
    # drum: rolled rim, punched steel wall, agitator
    R = .235
    m = Mat('drum')
    hole = m.fn(lambda u, v: np.clip((np.hypot(((u/.028+.5*(np.floor(v/.028) % 2)) % 1)-.5, (v/.028) % 1-.5)-.11)/.03, 0, 1), m.u(0), m.u(1))
    sm = m.noise(.02, 5)
    drum = m.out(m.mix(hole, (.012, .012, .013), lin('#c9cbcd')), m.fn(lambda h, s: .18+.12*s+.5*(1-h), hole, sm), hole, m.bump((hole, .0006)), grime=.3)
    lathe([(R, H-.05), (R, .42), (R-.02, .39), (.0005, .385)], drum, seg=96, flip=True, r=.012)
    lathe([(R-.004, H-.06), (R-.012, H-.048), (R+.004, H-.040), (R+.025, H-.044), (R+.040, H-.055)], dk, r=.006, seg=96)
    ag = plastic('#e7eaec', .3)
    lathe([(.105, .392), (.085, .41), (.05, .45), (.038, .52), (.034, .68), (.031, .74), (.02, .765), (.0005, .768)], ag, r=.012, seg=64, part='agitator', cap0=True)
    for k in range(4):
        a = pi/2*k
        P = [[((.030+q*np.interp(t, [0, .25, 1], [.085, .045, .012]))*cos(a+.5*t+s*.05/(1+6*q)), (.030+q*np.interp(t, [0, .25, 1], [.085, .045, .012]))*sin(a+.5*t+s*.05/(1+6*q)), .40+.29*t) for q, s in [(0, -1), (.5, -1), (.95, -.7), (1, 0), (.95, .7), (.5, 1), (0, 1)]] for t in np.linspace(0, 1, 20)]
        grid(P, ag, wrapu=True, cap0=True, cap1=True, part='agitator', angle=50)
    pivot('agitator', (0, 0, .39))
    # the whole tub sits under the opening
    for o in S['objs'][-7:]:
        o.matrix_world = Matrix.Translation((0, cy, 0))@o.matrix_world
    S['pivots']['agitator'] = Vector((0, cy, .39))
    # lid: steel frame and glass, propped wide open
    n = len(S['objs'])
    hy = cy+.235
    prism(rrect(.56, .47, .035, 8), .016, w, b=.004, holes=[rrect(.44, .34, .04, 8, cy=.0)], loc=(0, -.235, .008), part='lid')
    prism(rrect(.452, .352, .043, 8), .005, glass('#dfe8e8'), b=.001, loc=(0, -.235, .009), part='lid')
    prism(rrect(.12, .014, .006, 5), .008, dk, b=.002, loc=(0, -.462, .002), part='lid')
    place(S['objs'][n:], Matrix.Translation((0, hy, H+.002))@Matrix.Rotation(math.radians(-100), 4, 'X'))
    pivot('lid', (0, hy, H+.002))
    for s in (-1, 1):
        cyl(.008, .05, dk, axis='x', loc=(s*.2, hy+.004, H+.003), seg=24)
    # sloping console with dial, buttons and printed marks
    Wc, y0 = W, D/2-.105
    prof = [(y0, H), (D/2, H), (D/2, H+.17), (D/2-.035, H+.175), (y0+.012, H+.018)]
    prism(rnd2([(a, b) for a, b in prof], [.004, .004, .012, .012, .006], True), Wc-.004, w, axis='x', b=.004)
    ang = math.degrees(math.atan2(.157, D/2-.035-y0-.012))
    N = Matrix.Translation((0, (y0+.012+D/2-.035)/2, H+.0965))@Matrix.Rotation(math.radians(ang), 4, 'X')

    def draw(p):
        p.rect(0, 0, .60, .125, '#24272b', .006)
        for i, t in enumerate(('COTTON', 'HEAVY', 'QUICK', 'DELICATE', 'WOOL', 'RINSE', 'SPIN', 'BULKY')):
            a = math.radians(-20+i*(220/7))
            x, y = -.19+.052*cos(a), .0-.006+.044*sin(a)
            p.disc(-.19+.041*cos(a), -.006+.041*sin(a), .0011, '#e8ecee')
            p.text(t, x+(.016 if cos(a) > .2 else -.016 if cos(a) < -.2 else 0), y+(.004 if abs(cos(a)) <= .2 else 0), .0052, '#e8ecee', .17)
        for i, t in enumerate(('TEMP', 'SOIL', 'SPIN')):
            p.text(t, .06+i*.062, .028, .0058, '#e8ecee', .17)
        p.text('START', .245, .028, .0058, '#e8ecee', .17)
    pic = label(.60, .125, draw, 1700)
    pan = plastic('#24272b', .2, decals=[(pic, 0, 0, .60, .125, dict(rough=.2, face=tuple(N[:3, 2])))])
    n = len(S['objs'])
    prism(rrect(.60, .125, .006, 6), .003, pan, b=.001, loc=(0, 0, .001), dens=3)
    lathe([(.0325, .002), (.0325, .008), (.029, .011), (.0275, .03), (.0255, .0325), (.0005, .033)], st, r=.002, seg=72, loc=(-.19, -.006, 0), part='dial', cap0=True)
    box(.0025, .022, .001, plastic('#1c1e21', .4), b=.0003, loc=(-.19, .008, .0333), part='dial')
    for i in range(3):
        prism(rrect(.034, .016, .005, 5), .006, plastic('#3b4046', .35), b=.0018, loc=(.06+i*.062, .008, .004), part=f'button-{i+1}')
        for j in range(3):
            cyl(.0016, .001, plain('lamp', '#bfe8ff', .4, emit='#6fb7e8') if j == i else plastic('#55595e', .4), loc=(.048+i*.062+j*.012, -.012, .0028), seg=14, b=0)
    cyl(.017, .007, st, loc=(.245, .0, .005), b=.002, part='start')
    prism(rrect(.07, .024, .003, 5), .001, plain('screen', '#07090b', .1), b=.0003, loc=(.12, -.036, .0032))
    seven('0:48', .013, plain('digits', '#cfeaff', .5, emit='#9fd4ff'), (.12, -.036, .0038))
    place(S['objs'][n:], N)
    pivot('dial', N[:3, 3]+N[:3, :3]@np.array([-.19, -.006, .002]))
    service(W, D/2, .88, w)
    return 'Top-loading washing machine', 'washing machine washer top loader laundry appliance agitator drum', {}


def service(W, y, z, w):
    """The back of a washer: a screwed-on panel, two water inlets, the drain hose and the mains lead."""
    st, dk = metal('#c3c6c9', .3), plastic('#33373c', .5)
    prism(rrect(W-.14, z-.24, .02, 6), .003, st, axis='y', b=.001, loc=(0, y+.001, .12+(z-.24)/2))
    for sx in (-1, 1):
        for q in (.14, .5, .86):
            cyl(.0045, .003, metal(rough=.25), axis='y', b=.001, seg=16, loc=(sx*(W/2-.085), y+.004, .12+(z-.24)*q))
    for x, c in ((-W*.30, '#b3322a'), (-W*.18, '#2b62ab')):  # hot and cold
        lathe([(.021, 0), (.021, .006), (.0135, .008), (.0135, .028), (.0145, .029), (.0145, .031)], plastic(c, .35), r=.001, seg=40, loc=(x, y, z-.075), rot=(-90, 0, 0))
        cyl(.0105, .002, dk, axis='y', loc=(x, y+.029, z-.075), b=0)
    P = catmull([(W*.24, y-.004, .20), (W*.24, y+.045, .20), (W*.26, y+.055, .32), (W*.27, y+.045, .60), (W*.26, y+.045, z-.12), (W*.20, y+.050, z-.045), (W*.13, y+.045, z-.12), (W*.12, y+.040, z-.24)], 26)
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    s = np.arange(0, d[-1], .0045)
    tube(np.stack([np.interp(s, d, P[:, i]) for i in range(3)], 1), [.0140+.0016*(i % 2) for i in range(len(s))], plastic('#8b9095', .5), seg=14)
    box(.05, .02, .012, dk, b=.003, loc=(W*.265, y+.030, .62))
    # mains lead, looped and hung on its clip
    x = -W*.24
    tube([(x, y-.004, .17), (x, y+.018, .17), (x+.01, y+.022, .26), (x-.035, y+.022, .42), (x+.0, y+.026, .53), (x+.035, y+.026, .42), (x-.004, y+.030, .30), (x-.035, y+.034, .42), (x+.002, y+.034, .525), (x+.055, y+.030, .44), (x+.062, y+.026, .33)], .0042, dk, cr=9, seg=10)
    box(.03, .03, .008, dk, b=.002, loc=(x, y+.014, .518))
    n = len(S['objs'])
    plug((0, 0, 0), 0)
    place(S['objs'][n:], Matrix.Translation((x+.062, y+.026, .302))@Matrix.Rotation(pi/2, 4, 'Y'))


def coin_washer():
    """A steel laundrette machine with a round door and a coin box."""
    st, w, ch = metal('#c9cbce', .26, brush=(.03, 1, 1)), enamel('#d9dcdf', .25), metal()
    dk = plastic('#202327', .4)
    W, D, H = .66, .70, 1.06
    cz = .47
    box(W-.02, D-.02, .06, dk, loc=(0, 0, .03))
    ringp = [(.205*cos(a), cz+.205*sin(a)) for a in np.linspace(0, 2*pi, 72, endpoint=False)]
    front = rrect(W, .80, .012, 5, cy=.46)
    prism(front, .012, st, axis='y', b=.002, loc=(0, -D/2+.006, 0), holes=[ringp])
    for s in (-1, 1):
        box(.012, D-.014, .80, w, b=.002, loc=(s*(W/2-.006), .004, .46))
    box(W-.024, .01, .98, w, b=.002, loc=(0, D/2-.006, .55))
    box(W, D-.01, .012, st, b=.003, loc=(0, .002, .866))
    # raised control head
    prof = [(-D/2, .872), (D/2, .872), (D/2, H), (-D/2+.13, H), (-D/2, .905)]
    prism(rnd2(prof, [.003, .003, .012, .012, .006], True), W, st, axis='x', b=.003)

    def draw(p):
        p.rect(0, 0, .60, .13, '#17324d', .004)
        p.text('WASH', -.235, .045, .013, '#ffffff', .17)
        for i, t in enumerate(('HOT', 'WARM', 'COLD', 'DELICATE')):
            p.text(t, -.10+i*.06, .038, .0072 if len(t) < 6 else .0062, '#ffffff', .17)
        p.text('INSERT COINS', .225, .049, .0074, '#ffd45e', .17)
        for i, t in enumerate(('1 LOAD', '2 SELECT', '3 PAY', '4 START')):
            p.text(t, -.235, .017-i*.0175, .0072, '#bcd3e6', .16)
    pic = label(.60, .13, draw, 1700)
    a = math.atan2(H-.905, .13)
    N = Matrix.Translation((0, -D/2+.065, (H+.905)/2))@Matrix.Rotation(a, 4, 'X')
    n = len(S['objs'])
    prism(rrect(.60, .13, .004, 5), .002, plastic('#17324d', .3, decals=[(pic, 0, 0, .60, .13, dict(rough=.28, face=tuple(N[:3, 2])))]), b=.0006, loc=(0, 0, .001), dens=3)
    for i in range(4):
        lathe([(.0145, 0), (.0145, .003), (.0115, .004), (.0112, .007), (.0005, .0078)], ch, r=.0008, seg=48, loc=(-.10+i*.06, .010, .002), part=f'button-{i+1}', cap0=True)
    prism(rrect(.09, .032, .004, 5), .002, plain('screen', '#0b0a08', .12), b=.0004, loc=(-.01, -.034, .002))
    seven('32', .019, plain('digits', '#ff7a5a', .5, emit='#ff3a1c'), (-.01, -.034, .0032))
    # coin slot plate and return cup
    prism(rrect(.075, .085, .006, 6), .006, ch, b=.0015, loc=(.225, -.012, .003))
    box(.0035, .03, .003, plain('shadow', '#030303', .7), b=0, loc=(.212, -.004, .0052))
    cyl(.0105, .008, ch, loc=(.24, .0, .008), b=.002, part='coin-return')
    box(.034, .022, .002, plain('shadow', '#030303', .7), b=0, loc=(.225, -.037, .0055))
    place(S['objs'][n:], N)
    # drum, seal and door
    m = Mat('drum')
    hole = m.fn(lambda u, v: np.clip((np.hypot(((u/.024+.5*(np.floor(v/.024) % 2)) % 1)-.5, (v/.024) % 1-.5)-.12)/.03, 0, 1), m.u(0), m.u(1))
    drum = m.out(m.mix(hole, (.012, .012, .013), lin('#c9cbcd')), m.fn(lambda h: .2+.5*(1-h), hole), hole, m.bump((hole, .0006)), grime=.3)
    R = Matrix.Translation((0, 0, cz))@Matrix.Rotation(math.radians(90), 4, 'X')
    n = len(S['objs'])
    zf = D/2
    lathe([(.0005, -.20), (.24, -.20), (.265, -.18), (.265, zf-.06), (.2, zf-.05)][::-1], drum, r=.01, seg=96, part='drum')
    for k in range(3):
        q = 2*pi*k/3+.4
        box(.04, .05, .42, drum, b=.014, loc=(.245*cos(q), .245*sin(q), .06), rot=(0, 0, math.degrees(q)+90), part='drum')
    lathe([(.206, zf-.002), (.2, zf-.012), (.192, zf-.02), (.198, zf-.036), (.215, zf-.05)], rubber('#3a3c40', .5), r=.004, seg=96)
    place(S['objs'][n:], R)
    pivot('drum', (0, 0, cz))
    n = len(S['objs'])
    lathe([(.168, zf+.004), (.172, zf+.03), (.20, zf+.036), (.232, zf+.026), (.236, zf+.004), (.225, zf+.002)], ch, r=.006, n=6, seg=112, part='door')
    lathe([(.17, zf+.02), (.166, zf-.03), (.14, zf-.07), (.08, zf-.085), (.0005, zf-.088), (.0005, zf-.082), (.08, zf-.079), (.136, zf-.066), (.160, zf-.028), (.163, zf+.02)], glass('#e6efec'), r=.006, seg=96, part='door')
    place(S['objs'][n:], R)
    for s in (-1, 1):
        box(.05, .03, .045, ch, b=.005, loc=(-.245, -D/2-.014, cz+s*.075))
    cyl(.009, .20, ch, loc=(-.262, -D/2-.022, cz), seg=28)
    tube([(.19, -D/2-.034, cz+.045), (.205, -D/2-.062, cz+.035), (.21, -D/2-.064, cz-.035), (.195, -D/2-.034, cz-.045)], .0095, ch, fil=.014, seg=24, part='door')
    pivot('door', (-.262, -D/2-.022, cz))
    for x in (-1, 1):
        for z in (.09, .84):
            screw((x*(W/2-.025), -D/2-.0006, z))
    service(W, D/2, .84, w)
    return 'Coin-operated washing machine', 'washing machine washer coin laundrette laundromat steel front loader laundry appliance', {}


def ironing_board():
    m = Mat('cover')
    base, leaf = lin('#dfe5e4'), lin('#5b8590')

    def leaves(u, v):
        p = .07
        i = np.floor(v/p)
        x, y = (u/p+.5*(i % 2)) % 1-.5, (v/p) % 1-.5
        r = np.hypot(x, y)
        a = np.arctan2(y, x)
        return (r < .30*abs(np.cos(3*a))**.6+.02).astype('f')*(abs(np.sin(3*a)) > .06)
    we = m.noise(.0011, 2)
    cover = m.out(m.mix(m.fn(leaves, m.u(0), m.u(1)), base, leaf), .88, normal=m.bump((m.fn(lambda u, v: np.sin(2*pi*u/.0009)*np.sin(2*pi*v/.0009), m.u(0), m.u(1)), .00006), (m.noise(.05, 3), .0012), (we, .00008)), grime=.2)
    H, L = .90, 1.22
    pts = []
    for t in np.linspace(0, 1, 70):
        x = -L/2+L*(1-(1-t)**1.0)
        half = .19*min(1, ((t)/.03)**.5)*(1 if t < .55 else math.sqrt(max(0, 1-((t-.55)/.45)**2.3))*.93+.07*(1-t)/.45)
        pts.append((x, max(half, .001)))
    out = [(x, -h) for x, h in pts]+[(x, h) for x, h in pts[::-1]]
    out = rnd2(out, .01, True, 2)
    prism(out, .024, cover, b=.0105, seg=6, loc=(0, 0, H))
    fr = metal('#d9dbdd', .3)
    mesh_ = Mat('expanded')
    hole = mesh_.fn(lambda u, v: np.clip((np.hypot(((u/.016+.5*(np.floor(v/.009) % 2)) % 1-.5)*1.7, (v/.009) % 1-.5)-.36)/.06, 0, 1), mesh_.u(0), mesh_.u(1))
    under = mesh_.out(mesh_.mix(hole, (.02, .02, .02), lin('#c9ccd0')), .4, mesh_.math('MULTIPLY', hole, .8), mesh_.bump((hole, .0008)), grime=.3)
    prism(inset(clean(out), .012), .003, under, b=.0006, loc=(0, 0, H-.0135))
    leg = enamel('#e9ebec', .3)
    zt = H-.024
    # crossed legs
    for y, xt, xb in ((.085, -.30, .43), (.15, .30, -.43)):
        tube([(xt, -y, zt), (xb, -y*1.0, .012), (xb, y, .012), (xt, y, zt)], .0105, leg, fil=.03, n=8, seg=20, part='leg-'+('front' if xt < 0 else 'rear'))
        for s in (-1, 1):
            cyl(.0145, .045, rubber('#4a4d52'), axis='y', loc=(xb, s*y*.86, .0145), seg=28, part='leg-'+('front' if xt < 0 else 'rear'))
    zc = .012+(zt-.012)*.411
    xm = .43+(-.30-.43)*.411
    cyl(.006, .33, fr, axis='y', loc=((.43*.30-(-.30)*-.43)*0+.0, 0, .012+(zt-.012)*.589), seg=24)
    for s in (-1, 1):
        box(.70, .012, .022, leg, b=.002, loc=(0, s*.10, H-.0265))
    # iron rest at the square end
    for k in range(5):
        y = -.09+k*.045
        tube([(-L/2+.02, y, H-.006), (-L/2-.09, y, H-.006), (-L/2-.20, y, H+.012), (-L/2-.215, y, H+.03)], .003, fr, cr=6, seg=10)
    tube([(-L/2+.01, -.125, H-.012), (-L/2-.20, -.125, H-.004), (-L/2-.20, .125, H-.004), (-L/2+.01, .125, H-.012)], .0065, leg, fil=.04, n=8, seg=18)
    del zc, xm
    return 'Ironing board', 'ironing board iron rest folding laundry', {}


def steam_iron():
    b, c2, dk = plastic('#eceff1', .2), plastic('#2f6f8f', .24), plastic('#23272b', .4)
    sole = Mat('soleplate')

    def outline(t, k=1.):
        """Half width of an iron t from heel (0) to toe (1)."""
        return k*.057*(1-.02*(t < .05))*(1-max(0, (t-.25)/.75)**1.9)**.9
    L = .245
    ts = np.concatenate([[0], np.linspace(.0, 1, 40)])

    def ring(z, inset_, shift=0., cut=1.):
        P = []
        for t in ts:
            P.append((-L/2+inset_*.6+t*(L-inset_*1.6)*cut+shift, -max(0, outline(t)-inset_), z))
        q = [(x, -y, z_) for x, y, z_ in P[::-1]]
        a = [Vector(p) for p in P+q]
        a = np.array(rnd2([v for i, v in enumerate(a) if i == 0 or (v-a[i-1]).length > 1e-5], .012, True, 4))
        d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(np.concatenate([a, a[:1]]), axis=0), axis=1))])
        s = np.linspace(0, d[-1], 160, endpoint=False)
        aa = np.concatenate([a, a[:1]])
        return np.stack([np.interp(s, d, aa[:, i]) for i in range(3)], 1)
    n = len(S['objs'])
    plate = sole.out(lin('#c9cccf'), sole.rng(sole.noise(.0012, 3, (.03, 1, 1)), .3, .7, .14, .26), 1., sole.bump((sole.noise(.0012, 3, (.03, 1, 1)), .00003)), grime=.3)
    grid([ring(0, .003), ring(.0008, .0008), ring(.006, 0), ring(.0075, .0012)], plate, wrapu=True, cap0=True, cap1=True)
    grid([ring(.0078, .0025), ring(.009, .0018), ring(.018, .002), ring(.0205, .0035)], dk, wrapu=True, cap0=True, cap1=True)
    rows = [ring(z, i, s, 1) for z, i, s in ((.021, .0025, 0), (.024, .0022, 0), (.036, .006, 0), (.050, .0125, -.001), (.060, .0195, -.003), (.0655, .028, -.004), (.068, .04, -.004))]
    grid(rows, b, wrapu=True, cap1=True, cap0=True)
    # tinted water tank wrapped round the nose, with a rounded back edge
    def nose(z, inset_, shift, x0=.012):
        P = ring(z, inset_, shift)
        P = P[P[:, 0] > x0]
        k = int(np.argmax(np.linalg.norm(P-np.roll(P, 1, 0), axis=1)))
        P = np.roll(P, -k, 0)
        d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        side = np.stack([np.interp(np.linspace(0, d[-1], 90), d, P[:, i]) for i in range(3)], 1)
        c_, a_ = .008, np.linspace(0, pi/2, 9)[1:]
        e0, e1 = side[0], side[-1]
        sg = np.sign(e1[1])
        first = [(x0-c_*sin(t), e1[1]-sg*c_*(1-cos(t)), z) for t in a_]
        last = [(x0-c_*sin(t), e0[1]+sg*c_*(1-cos(t)), z) for t in a_[::-1]]
        back = [(x0-c_, first[-1][1]+(last[0][1]-first[-1][1])*t, z) for t in np.linspace(0, 1, 12)[1:-1]]
        return np.concatenate([side, first, back, last])
    tk = plain('tank', '#7fb6cf', .06, trans=.75)
    grid([nose(z, i, s, .012+c) for z, i, s, c in ((.0325, .0052, 0, .003), (.0335, .0036, 0, .0008), (.036, .0040, 0, 0), (.049, .0104, -.001, 0), (.0585, .0168, -.003, .001), (.0605, .0195, -.003, .004))], tk, wrapu=True, cap0=True, cap1=True, angle=60)
    # arched handle
    tube([(-.102, 0, .05), (-.112, 0, .082), (-.098, 0, .117), (-.045, 0, .130), (.02, 0, .125), (.052, 0, .102), (.055, 0, .06)], [.0185, .0165, .0165, .0162, .0165, .0175, .021], b, cr=8, seg=32, flat=.92)
    tube([(-.094, 0, .1045), (-.045, 0, .1165), (.012, 0, .1125)], [.009, .0125, .009], c2, cr=8, seg=24, flat=1.25)
    # dial, buttons and spray nozzle
    lathe([(.0235, 0), (.025, .002), (.0245, .010), (.022, .0125), (.0005, .013)], c2, r=.0015, seg=60, loc=(-.030, 0, .0675), part='dial', cap0=True)
    box(.012, .0018, .0008, plastic('#ffffff', .4), b=.0002, loc=(-.022, 0, .0808), part='dial')
    pivot('dial', (-.030, 0, .0675))
    for i, y in enumerate((-.0085, .0085)):
        cyl(.0068, .009, c2, loc=(.0335, y, .1245), rot=(0, 26, 0), b=.002, part=f'button-{i+1}', seg=36)
    cyl(.0055, .012, dk, axis='x', loc=(.073, 0, .064), rot=(0, 10, 0), seg=28)
    cyl(.0016, .0125, metal(), axis='x', loc=(.0735, 0, .064), rot=(0, 10, 0), seg=16)
    # flex with a strain relief
    for k in range(6):
        cyl(.0075-.0005*k, .003, dk, axis='x', loc=(-.128-.0042*k, 0, .098), seg=24, b=.001)
    tube([(-.12, 0, .098), (-.155, 0, .098), (-.20, .012, .085), (-.225, .05, .03), (-.20, .11, .0045), (-.13, .145, .0035), (-.03, .15, .0035), (.03, .125, .0035), (.075, .135, .005), (.095, .142, .0098)], .0033, fabric('rough_linen', '#33373b', zoom=.8), cr=10, seg=12)
    plug((.124, .152, .0106), 18)
    place(S['objs'][n:], Matrix.Rotation(math.radians(212), 4, 'Z'))
    S['pivots']['dial'] = Vector(Matrix.Rotation(math.radians(212), 4, 'Z')[:3, :3]@S['pivots']['dial'])
    return 'Steam iron', 'steam iron ironing clothes laundry appliance', {}


def drying_rack():
    fr, wr = enamel('#f0f1f1', .28), metal('#e6e8e9', .3)
    H = .92
    # X-frame
    for i, (y, s) in enumerate(((.245, 1), (.262, -1))):
        part = f'legs-{i+1}'
        tube([(s*.30, -y, .012), (-s*.30, -y, H-.02), (-s*.30, y, H-.02), (s*.30, y, .012)], .0088, fr, fil=.03, n=7, seg=20, part=part)
        cyl(.006, y*2, fr, axis='y', loc=(s*.265, 0, .066), seg=20, part=part)
        for e in (-1, 1):
            cyl(.0115, .03, rubber('#3c6f8f', .5), loc=(s*.302, e*y, .0145), seg=24, part=part)
    cyl(.004, .54, metal(), axis='y', loc=(0, 0, .012+(H-.032)/2), seg=16)
    # table top and two wings
    def table(x0, x1, z0, z1, part):
        a, b = Vector((x0, 0, z0)), Vector((x1, 0, z1))
        y = .27
        tube([(x0, -y, z0), (x1, -y, z1), (x1, y, z1), (x0, y, z0)], .0078, fr, fil=.028, n=6, closed=True, seg=18, part=part)
        m = max(3, int((b-a).length/.052))
        for k in range(1, m):
            p = a+(b-a)*(k/m)
            tube([(p.x, -y, p.z), (p.x, y, p.z)], .0024, wr, seg=10, part=part, inst='wire', caps=False)
    table(-.32, .32, H, H, 'body')
    table(.335, .80, H+.0, H+.115, 'wing-right')
    table(-.335, -.80, H+.0, H+.115, 'wing-left')
    for s in (-1, 1):
        pivot('wing-'+('right' if s > 0 else 'left'), (s*.328, 0, H))
        for e in (-1, 1):
            box(.034, .014, .022, plastic('#3c6f8f', .35), b=.003, loc=(s*.328, e*.27, H))
            tube([(s*.30*.62, e*.262, .012+(H-.032)*.81), (s*.62, e*.262, H+.066)], .0032, wr, seg=10, part='body')
    # a tea towel over the middle wires
    from accessories import hanging
    n = len(S['objs'])
    hanging(0, .42, .30, .25, 0, H+.0035, .0068, fabric('waffle_pique_cotton', '#d8c6a8'), '#e2d3ba', 2.1, 300, t=.0026, amp=.013)
    o = S['objs'][n:]
    for q in o:
        q.matrix_world = Matrix.Rotation(math.radians(90), 4, 'Z')@q.matrix_world
        q.matrix_world[:3, 3] = [-.055, 0, H+.0035]
    n = len(S['objs'])
    hanging(0, .40, .36, .33, 0, H+.0035, .0068, fabric('terry_cloth', '#7d9aa8'), '#8eabb8', 4.4, 900, t=.0045, amp=.011)
    for q in S['objs'][n:]:
        q.matrix_world = Matrix.Rotation(math.radians(90), 4, 'Z')@q.matrix_world
        q.matrix_world[:3, 3] = [.145, .02, H+.0035]
    return 'Folding clothes airer', 'clothes airer drying rack folding laundry towel', {}


def laundry_basket():
    p = plastic('#dfe3e4', .36, grain=.00002)
    A, B, H = .30, .21, .265
    n = 120

    def at(a, z, off=0.):
        k = .84+.16*z/H
        x, y = se(a, A*k+off, B*k+off, 3.6)
        return x, y, z
    an = [2*pi*i/n for i in range(n)]
    # floor
    prism([at(a, 0)[:2] for a in an[::2]], .004, p, b=.0015, loc=(0, 0, .010))
    loft([(.0, 0, 0, A*.80, B*.80, 3.6), (.002, 0, 0, A*.825, B*.825, 3.6), (.03, 0, 0, A*.858, B*.858, 3.6), (.0315, 0, 0, A*.857, B*.855, 3.6), (.0315, 0, 0, A*.849, B*.844, 3.6), (.012, 0, 0, A*.836, B*.828, 3.6)], p, seg=144)
    # wall bands and ribs leave rows of slots
    def band(z0, z1, t=.0026):
        P = [[at(a, z, o) for a in an] for z, o in ((z0, 0), (z0, t), (z1, t), (z1, 0))]
        grid(P, p, wrapu=True, wrapv=True, angle=30, flip=False)
    zs = [.030, .072, .114, .156, .198]
    for z in zs[1:]:
        band(z-.0045, z+.0045)
    m = 44
    for i in range(m):
        a = 2*pi*(i+.5)/m
        path = [at(a, z, .0013) for z in np.linspace(.029, .206, 8)]
        tube(path, .0052, p, seg=8, flat=.26 if False else .5, caps=False)
    band(.200, .215)
    # solid band under the rim, with a real grip hole at each end, then the rolled rim
    S_ = np.cumsum([0]+[math.dist(at(a, H)[:2], at(b, H)[:2]) for a, b in zip(np.linspace(0, 2*pi, 721)[:-1], np.linspace(0, 2*pi, 721)[1:])])
    ang = np.linspace(0, 2*pi, 721)
    full = S_[-1]
    for h in (0, 1):  # half a turn each, so the hole sits in the middle of a panel
        c = h*full/2
        top = [(x, H-.012) for x in np.linspace(full/4, -full/4, 90)]
        low = [(x, .209) for x in np.linspace(-full/4, full/4, 90)]
        hole = [(e[0], e[1]) for e in rnd2([(-.052, .2185), (.052, .2185), (.052, .243), (-.052, .243)], .0118, True, 7)]
        fill = []
        for k, e in enumerate(hole):  # short steps follow the curve
            q = hole[(k+1) % len(hole)]
            m_ = max(1, int(math.dist(e, q)/.008))
            fill += [(e[0]+(q[0]-e[0])*t/m_, e[1]+(q[1]-e[1])*t/m_) for t in range(m_)]
        o = prism(low+top, .0030, p, axis='y', b=0, holes=[fill], angle=50)
        V = o.V
        a = np.interp((V[:, 0]+c) % full, S_, ang)
        o.V = np.array([at(a_, z, .0015-y) for a_, y, z in zip(a, V[:, 1], V[:, 2])])
    P = []
    for z, o in ((H-.017, .0005), (H-.018, .003), (H-.016, .014), (H-.006, .0205), (H, .017), (H+.001, .008), (H-.004, .0005)):
        P.append([(*at(a, min(z, H), o)[:2], z) for a in an])
    grid(P, p, wrapu=True, wrapv=True, angle=50)
    # washing piled inside
    cols = [('#5d7f97', 'cotton_jersey'), ('#e7e2d6', 'terry_cloth'), ('#b86f57', 'rough_linen')]
    from accessories import lump
    for k, (c, kind) in enumerate(cols):
        rows = []
        for v in np.linspace(-1, 1, 64):
            row = []
            for u in np.linspace(-1, 1, 64):
                x, y = u*.235, v*.155
                r = max(abs(u), abs(v))
                ang = [.3, 1.4, 2.5][k]
                crease = .034*lump((x*1.0, y*1.0, k*3), .075, k)+.016*abs(lump((x*1.6, y*1.6, k*5), .05, k+4))
                h = [.165, .200, .222][k]+crease-.11*max(0, ((u-[.0, -.35, .4][k])**2+(v-[0, .15, -.2][k])**2)-[.55, .18, .12][k])
                row.append((x*(1-.05*r)+.012*lump((y, k, 0), .05), y*(1-.05*r)+.012*lump((x, k, 1), .05), max(h, .03)+.004*sin(ang+u*9)))
            rows.append(row)
        grid(rows, fabric(kind, c), angle=80, part='washing')
    return 'Laundry basket with washing', 'laundry basket plastic clothes washing slots handles', {}


def detergent_bottle():
    m_col, cap = '#1f5fa8', plastic('#e9862a', .3)
    H = .245

    def draw(p):
        p.rect(0, 0, .098, .115, '#f5f7fa', .006)
        p.poly([(-.049, -.02), (-.01, -.034), (.049, -.008), (.049, -.05), (.043, -.0575), (-.043, -.0575), (-.049, -.05)], '#e9862a')
        p.text('LAUNDRY', 0, .040, .0095, '#1f4f8c', .19).text('LIQUID', 0, .024, .0095, '#1f4f8c', .19)
        for i, (x, y, r) in enumerate(((-.026, .001, .0065), (-.012, .006, .004), (.002, -.002, .0055), (.018, .006, .007), (.031, .0, .0035))):
            p.disc(x, y, r, '#d3e5f6', '#6fa3d6', .0006).disc(x-r*.3, y+r*.3, r*.2, '#ffffff')
        p.text('40 WASHES', -.0, -.045, .0062, '#ffffff', .17).text('2 L', .036, -.024, .005, '#1f4f8c', .16)
    pic = label(.098, .115, draw, 1200)
    rear = back_label(.098, .125, 'HOW TO USE', '#1f4f8c', '#f5f7fa', 2)
    m = plastic(m_col, .24, seam=True, decals=[(pic, -.02, .098, .098, .115, dict(rough=.3))]+[(rear, s*perimeter(.086, .0455, 3.2)/2, .098, .098, .125, dict(rough=.3)) for s in (-1, 1)])
    hx = .058
    R = [(0, 0, 0, .078, .038, 3.2), (.002, 0, 0, .083, .043, 3.2), (.008, 0, 0, .086, .0455, 3.2), (.10, 0, 0, .086, .0455, 3.2), (.17, -.002, 0, .084, .043, 3), (.205, -.012, 0, .068, .037, 2.7), (.228, -.026, 0, .042, .030, 2.3), (.240, -.032, 0, .026, .026, 2), (.25, -.032, 0, .024, .024, 2)]
    loft(R, m, seg=112, smooth=6, cap0=True, cap1=True)
    # moulded grip
    tube([(-.008, 0, .222), (.034, 0, .240), (.078, 0, .230), (.101, 0, .185), (.098, 0, .135), (.076, 0, .095)], [.016, .0145, .0142, .0142, .015, .018], plastic(m_col, .24, seam=True), cr=8, seg=28, flat=1.15)
    n = len(S['objs'])
    lathe([(.0265, 0), (.029, .001), (.0285, .035), (.0265, .0385), (.0235, .0385), (.0225, .0372), (.0005, .0368)], cap, r=.001, seg=72, part='cap')
    for k in range(40):
        a = 2*pi*k/40
        box(.0018, .0014, .024, cap, b=.0005, loc=(.0290*cos(a), .0290*sin(a), .016), rot=(0, 0, math.degrees(a)+90), part='cap', inst='rib')
    place(S['objs'][n:], Matrix.Translation((-.032, 0, .2415)))
    pivot('cap', (-.032, 0, .2415))
    del H, hx
    return 'Laundry detergent bottle', 'detergent laundry liquid bottle washing cleaning supply', {}


def clothes_pegs():
    w, sp = wood('beech', rough=.6, rot=90, arch=.4), metal('#c4c6c8', .25)

    def peg(M, open_=4., part='body'):
        n = len(S['objs'])
        half = [(-.036, .0), (.036, .0), (.036, .0042), (.018, .0062), (.011, .0062), (.0065, .0046), (.002, .0062), (-.009, .0062), (-.0365, .0022)]
        for s in (-1, 1):
            o = prism(rnd2([(x, y) for x, y in half], .0011, True, 3), .0098, w, axis='y', b=.0007)
            # flat gripping faces meet at the front; the finger ends spread
            move(o, (0, 0, .0004), (0, 0, 0))
            if s < 0:
                o.V[:, 2] *= -1
                o.T, o.UV = o.T[:, ::-1], o.UV[:, ::-1]
            o.matrix_world = Matrix.Translation((.004, 0, 0))@Matrix.Rotation(math.radians(s*open_), 4, 'Y')@Matrix.Translation((-.004, 0, s*.0006))
        coil = [(.004+.0034*cos(a), -.0044+.0088*a/(2*pi*5), .0034*sin(a)) for a in np.linspace(0, 2*pi*5, 130)]
        tube(coil, .00085, sp, seg=8, inst='coil')
        for s in (-1, 1):
            tube([(.004, s*.0048, s*.0034), (-.006, s*.0053, s*.0058), (-.0072, s*.0046, s*.0072), (-.0074, -s*.0046, s*.0072)], .00085, sp, fil=.001, n=3, seg=8)
        place(S['objs'][n:], M)
    r = random.Random(3)
    spots = [(-.052, .012, 62, 0), (.012, .040, -28, 0), (.050, -.012, 80, 0), (-.018, -.034, 8, 0), (-.012, .004, 28, 0)]
    for x, y, a, _ in spots:
        M = Matrix.Translation((x, y, .0052))@Matrix.Rotation(math.radians(a), 4, 'Z')@Matrix.Rotation(math.radians(90), 4, 'X')
        peg(M, 3.5+r.random())
    return 'Wooden clothes pegs', 'clothes pegs pins clothespin wood spring laundry', dict(px=1024)


def utility_sink():
    p, st, ch = plastic('#e9ebea', .3), metal('#cfd1d3', .24, brush=(1, 1, .04)), metal()
    H, W, D = .87, .60, .52
    z = H
    R = [(z-.36, 0, 0, .19, .155, 6), (z-.345, 0, 0, .235, .195, 6), (z-.30, 0, 0, .262, .222, 7), (z-.03, 0, 0, .285, .245, 9), (z-.028, 0, 0, .298, .258, 10), (z-.004, 0, 0, .302, .262, 11), (z, 0, 0, .299, .259, 11), (z+.0005, 0, 0, .28, .24, 9), (z-.004, 0, -.02, .262, .198, 8),
         (z-.03, 0, -.02, .256, .192, 8), (z-.28, 0, -.02, .235, .172, 7), (z-.325, 0, -.02, .20, .14, 6), (z-.335, 0, -.02, .1, .07, 3), (z-.338, 0, -.02, .03, .03), (z-.3385, 0, -.02, .001, .001)]
    loft(R, p, seg=152, smooth=4, cap0=True, cap1=True)
    from fixtures import waste, tap
    waste((0, -.02, z-.336), .034, False)
    tap((0, .222, z), .10, .17, .02)
    for x in (-1, 1):
        for y in (-1, 1):
            tube([(x*.225, y*.185, z-.12), (x*.262, y*.222, .02)], .0165, enamel('#e4e6e7', .3), seg=28)
            cyl(.019, .025, rubber(), loc=(x*.2635, y*.2235, .0125), seg=28)
    box(.50, .012, .03, enamel('#e4e6e7', .3), b=.002, loc=(0, .206, .30))
    for s in (-1, 1):
        box(.012, .41, .03, enamel('#e4e6e7', .3), b=.002, loc=(s*.247, 0, .30))
    # trap
    pl = plastic('#f3f3f0', .35)
    tube([(0, -.02, z-.35), (0, -.02, z-.50), (0, .045, z-.55), (0, .11, z-.50), (0, .13, z-.46), (0, .26, z-.45)], .0185, pl, cr=9, seg=28)
    for q in (z-.385, z-.46):
        lathe([(.0205, -.014), (.027, -.012), (.027, .012), (.0205, .014)], pl, seg=12, loc=(0, -.02, q), angle=25)
    del st, ch, W, D
    return 'Utility sink', 'utility sink laundry tub deep plastic legs tap trap', {}


MODELS = [top_load_washer, coin_washer, ironing_board, steam_iron, drying_rack, laundry_basket, detergent_bottle, clothes_pegs, utility_sink]
