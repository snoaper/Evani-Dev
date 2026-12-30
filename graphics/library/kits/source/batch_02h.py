"""Batch 2: firearms. Long guns point along -Y with the bore at z = 0; a shooter's right side is -X."""
from batch_02_kit import *  # noqa: F401,F403

GN = WAR+' battle-royale'
BLUED, PARK, BRIGHT = 'steel#3b4046', 'steel#4b4e52', 'silver#a9aeb4'


def turn(pr, x=0., z=0., m=BLUED, seg=18, sm=0, soft=35, flute=None):
    """Turned part along the bore from (radius, y) points listed front to back."""
    with at(x, 0, z, (-90, 0, 0)):
        return lathe(pr, m=m, seg=seg, sm=sm, soft=soft, flute=flute)


def carved(st, m, n=20, sub=5, x=0.):
    """Rounded solid lofted along Y from (y, top, bottom, half width, squareness) rows. Returns its surface as f(y, degrees)."""
    P = spline([r[:4] for r in st], sub)
    E_ = np.interp(P[:, 0], [r[0] for r in st], [r[4] for r in st])

    def pt(q, e, a):
        y, zt, zb, w = q
        c, s = np.cos(a), np.sin(a)
        return np.stack([x+w*np.sign(c)*np.abs(c)**(2/e), np.full(np.shape(a), y), (zt+zb)/2+(zt-zb)/2*np.sign(s)*np.abs(s)**(2/e)], -1)
    A = np.arange(n)*TAU/n+TAU/n/2
    loft([pt(q, e, A) for q, e in zip(P, E_)], m, soft=55, grain='y')

    def f(y, deg):
        q = np.array([np.interp(y, P[:, 0], P[:, k]) for k in range(4)])
        return pt(q, float(np.interp(y, P[:, 0], E_)), np.radians(np.asarray(deg, float)))
    return f


def cut(poly, rad, d, r, *tools, m=BLUED):
    """Carve a round-edged slab, easing its edge radius until the outline closes cleanly."""
    for k in (1, .7, .45, .25):
        try:
            return carve(lambda: rextr(roundpoly(poly, rad), d, r*k, m=m, plane='yz'), *tools, m=m)
        except Exception:
            if k == .25:
                raise


def checker(f, y0, y1, a0, a1, m, n=7, r=.00055):
    """Cut-checkered panel on both sides of a carved stock."""
    for s in sides():
        g = lambda u, v: f(y0+(y1-y0)*u, (90-(a0+(a1-a0)*v)) if s < 0 else (90+(a0+(a1-a0)*v)))
        for i in range(-n+1, n):
            for d in (1, -1):
                t = [(u, (u+i/n) if d > 0 else (1-u+i/n)) for u in np.linspace(0, 1, 9)]
                t = [(u, v) for u, v in t if -.001 <= v <= 1.001]
                if len(t) > 1:
                    tube([g(u, v) for u, v in t], r, m, 3, 0)
        tube([g(u, v) for u, v in ((0, 0), (.5, 0), (1, 0), (1, .5), (1, 1), (.5, 1), (0, 1), (0, .5), (0, 0))], r*1.6, m, 5, 0)


def pins(pts, r, hw, m=BRIGHT, slot=True):
    for y, z in pts:
        for s in sides():
            with at(s*hw, y, z, (0, s*90, rand(0, 180))):
                lathe([(r, -.001), (r, r*.2), (r*.8, r*.42), (0, r*.5)], m=m, seg=12)
                if slot:
                    box(r*1.5, r*.24, r*.12, (0, 0, r*.42), 'plastic~.35#1d1f22', b=0)


def trigger(y, z, m=BLUED, w=.0055, drop=.034, length=.062, guard=True, slim=.0022):
    """Guard and curved trigger hanging from z with the trigger at y."""
    if guard:
        tube([(0, y-length*.55, z+.003), (0, y-length*.5, z-drop*.5), (0, y-length*.3, z-drop), (0, y+length*.18, z-drop), (0, y+length*.42, z-drop*.6), (0, y+length*.5, z+.003)], slim, m, 10, 6, flat=2.6)
    p = spline([(y-.003, z+.004), (y-.0035, z-.008), (y-.0015, z-.018), (y-.006, z-.026)], 5)
    q = p+[[.006, 0]]
    q[:, 0] -= np.linspace(0, .0035, len(q))
    rextr(np.vstack([p, q[::-1]]), w, .001, m=BRIGHT, plane='yz', seg=2)


def bore(y, r, z=0., x=0., m=BLUED):
    """Crowned muzzle: ring, throat and a dark bore."""
    turn([(r*.5, y+.03), (r*.5, y+.002), (r*.62, y), (r*.9, y), (r, y+.0015), (r, y+.004)], x, z, m, 18)
    with at(x, y+.02, z, (90, 0, 0)):
        lathe([(0, 0), (r*.52, 0), (r*.52, .001), (0, .001)], m='plastic~.35#050506', seg=14)


def knurl(y0, y1, r, z=0., m=BLUED, n=22, x=0.):
    turn([(0, y0), (r*.94, y0), (r, y0+.0008), (r, y1-.0008), (r*.94, y1), (0, y1)], x, z, m, 24, soft=20, flute=(n, .035))


def rail(y0, y1, z, w=.02, m=PARK, step_=.0095):
    """Slotted accessory rail."""
    sec = [(-w*.38, 0), (w*.38, 0), (w*.38, .003), (w*.5, .0045), (w*.36, .0075), (-w*.36, .0075), (-w*.5, .0045), (-w*.38, .003)]
    extr(sec, y1-y0, (0, (y0+y1)/2, z), m, 'xz', b=0, soft=20)
    n = int((y1-y0)/step_)
    for i in range(n):
        extr(np.array(sec)[[3, 4, 5, 6]]*[1.04, 1]+[0, .0014], step_*.55, (0, y0+(i+.5)*(y1-y0)/n, z), m, 'xz', b=0, soft=20)


def grip_(y, z, m, w=.031, h=.1, rake=.035, d=.046, ribs=6, mr=None):
    """Moulded pistol grip with finger swells, back strap and side panels."""
    st = []
    for t in np.linspace(0, 1, 13):
        f = .0022*math.sin(t*TAU*2.5+1.2)*(t > .12)
        y0, y1 = y-d/2+rake*t+f, y+d/2+rake*t+.006*math.sin(math.pi*min(1, t*1.4))-.004*t
        st.append((z-h*t, y0, y1, w/2*(1-.12*math.sin(math.pi*t)+.04*t)))
    A = np.arange(20)*TAU/20
    e = 2/2.7
    loft([[(hw*np.sign(c)*abs(c)**e, (a+b)/2+(b-a)/2*np.sign(s)*abs(s)**e, q) for c, s in zip(np.cos(A), np.sin(A))] for q, a, b, hw in st][::-1], m, soft=55)
    for i in range(ribs):  # raised texture bars on both flanks
        t = .2+.6*i/max(1, ribs-1)
        for s in sides():
            rbox(.0022, d*.52, .0052, (s*w*.462*(1-.12*math.sin(math.pi*t)+.04*t), y+.002+rake*t, z-h*t), mr or m, r=.001, rot=(10, 0, 0), c=True, seg=1)
    rbox(w*.98, d*1.02, .006, (0, y+rake*1.0, z-h-.003), mr or m, r=.0025, rot=(4, 0, 0), seg=2)


def round_(p, l=.045, r=.0056, tip='silver#b9743e', case='gold', rot=(0, 0, 0)):
    """Cartridge along local -Y."""
    with at(*p, rot=rot):
        turn([(0, l*.5), (r*.8, l*.5), (r, l*.47), (r, l*.44), (r*.82, l*.42), (r*.98, l*.4), (r*.95, -.12*l), (r*.6, -.2*l), (r*.58, -.28*l)][::-1], m=case, seg=12)
        turn([(0, -.62*l), (r*.2, -.58*l), (r*.46, -.42*l), (r*.55, -.27*l), (0, -.27*l)], m=tip, seg=10)


def pad(y, zt, zb, w, m='tread~.4#1c1c1e'):
    """Ribbed recoil pad closing a stock."""
    for i in range(3):
        rbox(w*(1-.0*i), .0062, zt-zb-.002*i, (0, y+i*.0068, zb+.001*i), m if i != 1 else 'plastic~.35#1d1f22', r=min(w*.42, .012))


def legs2(y, z, spread=.1, drop=.17, back=.03, m=PARK):
    """Bipod with telescoping legs, clamp and rubber feet."""
    rbox(.034, .022, .014, (0, y, z), m, r=.003, c=True)
    cyl(.0055, .046, (0, y, z-.004), BRIGHT, axis='x', seg=12)
    for s in sides():
        a, b = np.array([s*.018, y, z-.004]), np.array([s*spread, y-back, z-drop])
        d = b-a
        rod(a, a+d*.6, .0062, m, seg=14)
        rod(a+d*.55, b, .0042, BRIGHT, seg=12)
        rod(a+d*.555, a+d*.62, .0078, m, seg=16)
        rod(a+d*.94, b+d*.02, .0075, 'tread~.4#1c1c1e', .009, seg=14)
        tube(helix_pts(a+d*.06, a+d*.3, .0078, 7), .0008, BRIGHT, 4, 0)


def helix_pts(a, b, r, turns):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b-a)/np.linalg.norm(b-a)
    u = np.cross(d, [0, 1, .1])
    u /= np.linalg.norm(u)
    v = np.cross(d, u)
    t = np.linspace(0, 1, int(turns*9)+1)[:, None]
    return a+(b-a)*t+r*(np.cos(t*turns*TAU)*u+np.sin(t*turns*TAU)*v)


@asset('military', 'sniper-rifle-bolt', GN, 'weapon firearm gun marksman')
def _():
    w = 'wood#4f5238'
    f = carved([(-.335, -.006, -.026, .010, 2.4), (-.32, -.003, -.036, .017, 2.6), (-.2, -.002, -.043, .0215, 3), (-.06, -.002, -.05, .023, 3.2), (.07, -.002, -.05, .023, 3.2), (.115, -.006, -.05, .019, 2.6), (.15, -.024, -.075, .0165, 2.2),
                (.178, -.032, -.098, .0165, 2.2), (.2, -.026, -.09, .0165, 2.2), (.235, -.008, -.075, .018, 2.3), (.33, -.004, -.098, .0195, 2.4), (.43, -.01, -.122, .0195, 2.6)], w)
    checker(f, .135, .185, 50, 118, 'wood#2f3222')
    checker(f, -.27, -.14, 72, 140, 'wood#2f3222', 8)
    pad(.433, -.01, -.122, .038)
    # action
    turn([(.0, -.13), (.0165, -.13), (.0172, -.125), (.0172, .1), (.015, .108), (.0, .108)], m=BLUED, seg=24)
    rbox(.03, .235, .02, (0, -.012, -.018), BLUED, r=.004)
    rbox(.012, .078, .016, (-.0125, -.015, .0015), 'plastic~.35#0b0b0c', r=.003)  # port
    round_((-.0145, -.02, .002), .062, .005)
    turn([(.0, .1), (.0105, .1), (.0105, .125), (.0125, .13), (.0125, .148), (.007, .156), (0, .156)], m=BRIGHT, seg=18)
    tube([(-.01, .075, .002), (-.03, .078, -.008), (-.048, .086, -.028)], [.0062, .005, .0042], BRIGHT, 12, 5)
    ball(.0105, (-.054, .09, -.036), BLUED, seg=16)
    rbox(.004, .018, .006, (-.0155, .112, .006), BLUED, r=.0015, rot=(20, 0, 0))
    # barrel and brake
    turn([(0, -.70), (.0088, -.70), (.0092, -.5), (.0105, -.3), (.0125, -.17), (.0165, -.13), (0, -.13)], seg=20)
    carve(lambda: turn([(0, -.775), (.0135, -.775), (.0148, -.772), (.0148, -.708), (.0125, -.70), (0, -.70)], seg=20), lambda: [box(.05, .0085, .011, (0, -.757+i*.017, 0), 'plastic~.35#1d1f22', c=True, b=0) for i in range(3)],
          lambda: turn([(0, -.78), (.0052, -.78), (.0052, -.7), (0, -.7)], m='plastic~.35#1d1f22', seg=12), m=PARK)
    # scope
    z = .057
    turn([(0, -.178), (.0205, -.178), (.0245, -.182), (.0245, -.19), (.0262, -.188), (.0262, -.135), (.0245, -.13), (.0225, -.112), (.0135, -.075), (.0135, -.022), (.016, -.02), (.016, .02), (.0135, .022), (.0135, .072), (.0165, .082), (.0192, .1), (.0192, .118),
          (.0208, .12), (.0208, .146), (.018, .15), (.0165, .142), (0, .142)], z=z, m='plastic~.35#191b1e', seg=28, sm=0)
    knurl(.121, .137, .0214, z, 'plastic~.35#1d1f22')
    for y, a in ((-.178, 0), (.1425, 180)):
        with at(0, y, z, (90, 0, a)):
            ball(.0225 if a == 0 else .0165, (0, 0, -.0005), 'gloss#24406e', s=(1, 1, .2), lo=0, seg=22)
    for a, c in ((0, 1), (-90, 1)):  # elevation and windage turrets
        with at(0, 0, z, (0, a, 0)):
            lathe([(0, .012), (.0115, .012), (.0115, .021), (.0095, .022), (.0095, .024)], m='plastic~.35#191b1e', seg=20)
            lathe([(0, .024), (.0108, .024), (.0113, .0255), (.0113, .036), (.0104, .0375), (0, .0375)], m=BLUED, seg=24, flute=(24, .03), soft=20)
            for i in ring(12, .01175, 0):
                box(.0004, .0006, .004, (0, 0, .0135), 'white', b=0)
    for y in (-.055, .052):
        rbox(.022, .018, .03, (0, y, .012), BLUED, r=.004)
        pipe(.0172, .0128, .018, (0, y, z), BLUED, 22, axis='y')
        for s in sides():
            rbox(.007, .016, .007, (s*.0185, y, z), BLUED, r=.0015, c=True)
            screw((s*.0185, y, z+.0035), .0022, m=BRIGHT)
    # magazine, trigger, fittings
    rbox(.028, .075, .034, (0, -.018, -.079), BLUED, r=.004)
    rbox(.03, .082, .006, (0, -.018, -.083), PARK, r=.002)
    trigger(.088, -.05, w=.006, drop=.031, length=.07)
    pins([(-.075, -.03), (.055, -.03)], .0038, .0228)
    for y, zz in ((.375, -.112), (-.285, -.041)):
        torus(.011, .0018, (0, y, zz-.012), BRIGHT, axis='x', seg=18, seg2=6)
        cyl(.004, .008, (0, y, zz-.006), BRIGHT, seg=12)
    legs2(-.31, -.04, .105, .165)


@asset('military', 'shotgun-pump', GN, 'weapon firearm gun')
def _():
    w = 'walnut~.7'
    f = carved([(.092, .012, -.034, .0165, 3.0), (.12, .003, -.036, .0165, 2.6), (.155, -.014, -.05, .0155, 2.2), (.19, -.022, -.064, .0155, 2.1), (.225, -.02, -.066, .0165, 2.2), (.3, -.014, -.088, .019, 2.3), (.42, -.022, -.126, .0205, 2.5)], w)
    checker(f, .135, .2, 52, 122, 'wood#3a2316')
    pad(.423, -.022, -.126, .04)
    out = [(-.105, -.036), (-.09, -.041), (.075, -.041), (.098, -.034), (.1, .006), (.088, .017), (.06, .021), (-.1, .021), (-.105, .017)]
    cut(out, .008, .036, .006, lambda: rbox(.03, .07, .02, (-.018, -.02, -.006), 'plastic~.35#1d1f22', r=.004),
          lambda: rbox(.02, .085, .02, (0, -.045, -.05), 'plastic~.35#1d1f22', r=.004), m=BLUED)
    turn([(0, -.05), (.0098, -.05), (.0098, .012), (0, .012)], -.0045, .004, BRIGHT, 18)  # bolt in the port
    with at(-.003, -.048, -.031, (0, 0, 0)):  # a shell in the loading gate
        turn([(0, -.03), (.0092, -.03), (.0095, -.027), (.0095, .018), (0, .018)], m='gloss#b3261e', seg=18)
        turn([(0, .018), (.0099, .018), (.0099, .03), (.0106, .031), (.0106, .034), (0, .034)], m='gold', seg=18)
    turn([(0, -.62), (.0108, -.62), (.0112, -.3), (.0125, -.16), (.0142, -.12), (.0142, -.1), (0, -.1)], z=.004, seg=22)
    bore(-.632, .0112, .004)
    turn([(0, -.5), (.007, -.5), (.0128, -.497), (.0128, -.48), (.0115, -.478), (.0115, -.1), (0, -.1)], z=-.0255, seg=22)
    knurl(-.505, -.483, .0135, -.0255, BLUED, 20)
    rbox(.012, .016, .044, (0, -.47, -.033), BLUED, r=.004)
    for z, r in ((.004, .0135), (-.0255, .0138)):
        pipe(r, r-.003, .014, (0, -.47, z), BLUED, 22, axis='y')
    # forend with finger grooves
    y0, y1 = -.375, -.215
    st = []
    for i in range(41):
        t = i/40
        g = .0014*(.5-.5*math.cos(t*TAU*10))*(.06 < t < .94)
        e = 1-.35*(1-min(1, t/.04))-.35*(1-min(1, (1-t)/.04))
        st.append((y0+(y1-y0)*t, .0235*e-g*0, -.0215*e, .0205*e-g))
    A = np.arange(28)*TAU/28
    loft([[(hw*np.sign(c)*abs(c)**.75, y, -.0215+(zt if s > 0 else -zb)*np.sign(s)*abs(s)**.75*(.72 if s > 0 else 1)) for c, s in zip(np.cos(A), np.sin(A))] for y, zt, zb, hw in st], w, soft=40, grain='y')
    for s in sides():
        rbox(.003, .16, .009, (s*.0135, -.16, -.032), BRIGHT, r=.001)
    # sights and controls
    rbox(.0065, .50, .0035, (0, -.36, .0145), BLUED, r=.001)
    for i in range(12):
        box(.004, .006, .004, (0, -.59+i*.04, .0125), BLUED, b=0)
    ball(.0028, (0, -.612, .0205), 'gold', seg=12)
    trigger(.055, -.04, drop=.031, length=.07)
    pins([(.03, -.03), (.075, -.03)], .003, .0178)
    cyl(.004, .042, (0, .085, -.036), 'gloss#b3261e', axis='x', seg=12)
    torus(.011, .0018, (0, .37, -.122), BRIGHT, axis='x', seg=18, seg2=6)


@asset('military', 'shotgun-double-barrel', GN, 'weapon firearm gun hunting horror')
def _():
    w = 'mahogany~.7'
    f = carved([(.052, .013, -.031, .0205, 3.0), (.075, .008, -.031, .019, 2.6), (.115, -.009, -.04, .0155, 2.1), (.16, -.024, -.056, .0148, 2.0), (.2, -.028, -.064, .0155, 2.1), (.26, -.022, -.078, .018, 2.2), (.4, -.03, -.126, .0205, 2.4)], w)
    checker(f, .1, .172, 48, 125, 'wood#4a2015', 8)
    rextr(roundpoly([(.4, -.128), (.4, -.028), (.407, -.028), (.409, -.08), (.406, -.128)], .003), .038, .002, m=PARK, plane='yz')
    screw((0, .4085, -.05), .0035, (-90, 0, 0), BRIGHT)
    screw((0, .4085, -.105), .0035, (-90, 0, 0), BRIGHT)
    c = 'silver#8d9197'
    out = [(-.062, -.018), (-.05, -.03), (-.02, -.036), (.05, -.034), (.062, -.028), (.062, .008), (.045, .016), (.0, .018), (-.004, .0), (-.055, -.008)]
    rextr(roundpoly(out, .006), .043, .005, m=c, plane='yz')
    for s in sides():  # side locks with scrollwork, and external hammers
        rextr(roundpoly([(-.012, -.028), (.05, -.026), (.092, -.014), (.09, -.004), (.05, .008), (-.01, .006)], .008), .0032, .001, (s*.0215, 0, 0), c, 'yz')
        with at(s*.0235, .018, -.01, (0, 0, s*90)):
            for k, (u, v, r, q) in enumerate(((-.018, .003, .007, 1), (.004, -.005, .008, -1), (.026, .002, .0065, 1))):
                scroll((u*s, v), r, .0008, 'silver#c9cdd2', turns=1.6, s=q, y=0)
        pins([(.066, -.012), (-.004, -.021)], .0026, .0228)
        p = spline([(0, 0), (.009, -.002), (.012, .012), (.02, .024), (.03, .03), (.026, .034), (.012, .03), (.003, .022), (-.006, .024), (-.007, .019), (-.002, .012)], 4, True)
        rextr(p, .0075, .0018, (s*.0155, .036, .008), BLUED, 'yz')
        cyl(.006, .004, (s*.0232, .04, .008), BLUED, axis='x', seg=14)
    # barrels, rib, bead
    for x in (-.0135, .0135):
        turn([(0, -.62), (.0118, -.62), (.0122, -.35), (.0135, -.12), (.0155, -.02), (.0155, 0), (0, 0)], x, .004, seg=22)
        bore(-.632, .0118, .004, x)
        turn([(0, 0), (.0168, 0), (.0168, .003), (0, .003)], x, .004, BRIGHT, 20)
    for z, h in ((.0105, .005), (-.0075, .004)):
        extr([(-.0055, z), (.0055, z), (.0042, z+h), (-.0042, z+h)], .625, (0, -.318, 0), BLUED, 'xz', b=.0008)
    for i in range(34):
        box(.0066, .0016, .0008, (0, -.62+i*.018, .0157), BLUED, b=0)
    ball(.003, (0, -.622, .0175), 'gold', seg=12)
    g = carved([(-.262, -.008, -.016, .007, 2.2), (-.25, -.004, -.026, .015, 2.3), (-.16, -.002, -.036, .0205, 2.6), (-.075, -.002, -.036, .0215, 2.8), (-.062, -.002, -.034, .021, 3)], w)
    checker(g, -.215, -.095, 78, 150, 'wood#4a2015', 8)
    rextr(roundpoly([(-.008, 0), (0, -.012), (.008, 0), (0, .012)], .003), .002, .0006, (0, -.16, -.0362), c, 'xy')
    screw((0, -.16, -.0365), .003, (180, 0, 0), BRIGHT)
    cyl(.0055, .0455, (0, -.045, -.021), BRIGHT, axis='x', seg=16)
    tube([(0, .04, .018), (.004, .058, .0175), (.008, .074, .014)], [.0055, .0045, .005], c, 10, 5, flat=.5)
    for y in (.012, .034):
        trigger(y, -.033, guard=False, w=.0045)
    trigger(.022, -.033, c, drop=.033, length=.088, guard=True)
    torus(.012, .002, (0, .33, -.118), BRIGHT, axis='x', seg=18, seg2=6)


@asset('military', 'submachine-gun-compact', GN, 'weapon firearm gun smg')
def _():
    m, p = PARK, 'plastic~.35#1e2023'
    up = [(-.125, -.012), (.115, -.012), (.12, -.008), (.12, .016), (.108, .024), (-.118, .024), (-.125, .017)]
    cut(up, .005, .034, .005, lambda: rbox(.03, .05, .018, (-.018, -.012, -.002), 'plastic~.35#1d1f22', r=.003), lambda: rbox(.02, .11, .006, (.018, -.065, .009), 'plastic~.35#1d1f22', r=.002),
          lambda: [rbox(.02, .008, .014, (s*.0195, .055+i*.013, -.001), 'plastic~.35#1d1f22', r=.002, rot=(20, 0, 0)) for i in range(4) for s in (-1, 1)], m=m)
    rbox(.018, .05, .013, (-.0065, -.012, 0), BRIGHT, r=.002)
    tube([(.012, -.08, .012), (.03, -.08, .012)], .0045, BRIGHT, 10, 0)
    knurl(-.0085, .0085, .006, 0, BRIGHT, 14) if False else cyl(.0065, .014, (.034, -.08, .012), 'plastic~.35#1d1f22', axis='x', seg=16)
    low = [(-.05, -.034), (-.075, -.045), (-.078, -.075), (-.028, -.075), (-.026, -.042), (.02, -.038), (.08, -.038), (.105, -.03), (.112, -.012), (-.115, -.012), (-.115, -.03)]
    rextr(roundpoly(low, .006), .031, .005, m=p, plane='yz')
    # forend, barrel and suppressor
    rextr(roundpoly([(-.215, -.022), (-.12, -.034), (-.12, .02), (-.21, .02), (-.218, .012)], .008), .038, .009, m=p, plane='yz')
    for s in sides():
        for i in range(5):
            rbox(.003, .009, .03, (s*.019, -.2+i*.016, -.018), 'plastic~.35#101113', r=.0012, rot=(14, 0, 0), seg=1)
    turn([(0, -.262), (.0095, -.262), (.0095, -.215), (0, -.215)], z=.002, m=BRIGHT)
    turn([(0, -.385), (.0125, -.385), (.0165, -.382), (.0172, -.376), (.0172, -.263), (.0155, -.258), (.0118, -.256), (.0118, -.24), (0, -.24)], z=.002, m='plastic~.35#141517', seg=26)
    for y in (-.37, -.355, -.34, -.275):
        torus(.0172, .0009, (0, y, .002), 'plastic~.35#26282b', axis='y', seg=24, seg2=5)
    turn([(0, -.3865), (.0055, -.3865), (.0068, -.385), (0, -.385)], z=.002, m='plastic~.35#050506', seg=14)
    # magazine
    with at(0, -.0525, -.066, (4, 0, 0)):
        rbox(.0215, .04, .165, (0, 0, -.165), BLUED, r=.004)
        for s in sides():
            for y in (-.009, .009):
                rbox(.002, .006, .135, (s*.0105, y, -.15), BLUED, r=.0008, seg=1)
            for i in range(5):
                cyl(.0018, .0225, (0, .0, -.04-i*.022), 'gold', axis='x', seg=8) if s > 0 else None
        rbox(.026, .048, .012, (0, 0, -.176), p, r=.004)
    rbox(.02, .012, .02, (0, -.022, -.062), p, r=.003)
    grip_(.062, -.034, p, .031, .098, .03)
    trigger(.02, -.037, p, drop=.034, length=.07, slim=.0026)
    # sights and rail
    rail(-.1, .06, .0235, .019, m)
    for s in sides():
        rbox(.003, .018, .02, (s*.008, .092, .023), m, r=.001)
    rbox(.019, .02, .005, (0, .092, .023), m, r=.0015)
    pipe(.0062, .0028, .004, (0, .092, .0365), m, 16, axis='y')
    rbox(.016, .014, .006, (0, -.185, .019), m, r=.0015)
    box(.0025, .005, .016, (0, -.185, .024), BLUED, b=.0004)
    for s in sides():
        tube([(s*.004, -.185, .025), (s*.009, -.185, .032), (s*.008, -.185, .04)], .0014, m, 6, 4)
    for s in sides():  # selector and marks
        cyl(.0055, .003, (s*.0165, .055, -.022), m, axis='x', seg=16)
        rbox(.003, .018, .0045, (s*.0185, .048, -.0235), m, r=.001, rot=(12, 0, 0))
        for i, c in enumerate(('white', 'gloss#d8321e', 'gloss#d8321e')):
            cyl(.0013, .0007, (s*.0156, .037+i*.0045, -.013-abs(i-1)*.002), c, axis='x', seg=8)
    pins([(-.105, -.02), (.095, -.022), (-.02, -.025)], .003, .0155)
    # wire stock
    rbox(.032, .014, .034, (0, .124, -.012), m, r=.003)
    for s in sides():
        tube([(s*.011, .125, .012), (s*.011, .2, .01), (s*.011, .3, .003), (s*.011, .328, -.004), (s*.011, .336, -.03), (s*.011, .336, -.095), (s*.008, .336, -.106), (0, .336, -.108)], .0038, BLUED, 10, 5)
    rbox(.034, .012, .11, (0, .341, -.106), 'tread~.4#1c1c1e', r=.005)
    rod((-.011, .31, .0), (.011, .31, .0), .003, BLUED)


@asset('military', 'tommy-gun-drum', GN, 'weapon firearm gun smg gangster 1920s')
def _():
    w = 'walnut~.7'
    up = [(-.13, -.014), (.125, -.014), (.132, -.004), (.128, .012), (.118, .018), (-.125, .018), (-.13, .012)]
    cut(up, .005, .036, .004, lambda: rbox(.03, .055, .016, (-.02, -.035, -.006), 'plastic~.35#1d1f22', r=.002), lambda: rbox(.009, .1, .02, (0, -.03, .012), 'plastic~.35#1d1f22', r=.002), m=BLUED)
    rbox(.014, .05, .012, (-.0095, -.036, -.004), BRIGHT, r=.002)
    ball(.0072, (0, -.055, .026), BLUED, s=(1, 1.2, .8), seg=16)
    rbox(.0055, .012, .012, (0, -.055, .012), BLUED, r=.001)
    low = [(-.032, -.03), (-.034, -.013), (.13, -.013), (.13, -.03), (.108, -.04), (.02, -.042)]
    rextr(roundpoly(low, .005), .032, .004, m=BLUED, plane='yz')
    # finned barrel and compensator
    pr = [(0, -.2)]
    for i in range(22):
        y = -.2+i*.0032
        r = .0118+.0045*i/21
        pr += [(r, y), (r, y+.0013), (.0095, y+.0015), (.0095, y+.003)]
    pr += [(.0165, -.1295), (0, -.1295)]
    turn(pr, seg=20)
    turn([(0, -.385), (.0085, -.385), (.0095, -.2), (0, -.2)], seg=18)
    carve(lambda: turn([(0, -.442), (.0112, -.442), (.0125, -.438), (.0125, -.394), (.0115, -.388), (.0098, -.384), (0, -.384)], seg=20), lambda: [box(.03, .0045, .02, (0, -.432+i*.0095, .012), 'plastic~.35#1d1f22', c=True, b=0) for i in range(4)],
          lambda: turn([(0, -.45), (.0056, -.45), (.0056, -.4), (0, -.4)], m='plastic~.35#1d1f22', seg=12), m=BLUED)
    rextr([(-.402, .01), (-.384, .01), (-.387, .032), (-.392, .034)], .004, .0008, m=BLUED, plane='yz')
    # vertical front grip
    rextr(roundpoly([(-.225, -.036), (-.14, -.036), (-.138, -.015), (-.225, -.013)], .006), .028, .008, m=w, plane='yz')
    st = []
    for t in np.linspace(0, 1, 17):
        q = .0022*math.sin(t*TAU*3.5)*(.08 < t < .95)
        st.append((-.034-.095*t, -.2+.012*t+q, -.166+.018*t+.004*math.sin(math.pi*t), .014*(1-.05*math.cos(t*6))))
    A = np.arange(18)*TAU/18
    loft([[(hw*c, (a+b)/2+(b-a)/2*s, z) for c, s in zip(np.cos(A), np.sin(A))] for z, a, b, hw in st][::-1], w, soft=60)
    # drum with pressed ribs and winding key
    with at(0, -.066, -.082):
        for s in sides():
            with at(rot=(0, s*90, 0)):
                lathe([(0, 0), (.062, 0), (.062, .023), (.0605, .0262), (.056, .0275), (.05, .0262), (.046, .0278), (.02, .0278), (.018, .0262), (0, .0262)], m=BLUED, seg=44, soft=30)
                for i in ring(8, 0, 11):
                    rbox(.024, .0045, .0028, (.034, 0, .0268), BLUED, r=.0012, seg=1)
                for i in ring(6, .0585, 30):
                    lathe([(.0024, .025), (.002, .0275), (0, .0282)], m=BRIGHT, seg=10)
        torus(.0622, .0016, (0, 0, 0), BLUED, axis='x', seg=44, seg2=6)
        with at(-.027, 0, 0, (0, -90, 0)):
            lathe([(0, 0), (.012, 0), (.012, .003), (.006, .004), (.005, .009), (0, .009)], m=BRIGHT, seg=20)
            rbox(.034, .003, .011, (0, 0, .006), BRIGHT, r=.0014, rot=(0, 0, 35))
    rbox(.03, .05, .03, (0, -.064, -.034), BLUED, r=.003)
    # grip, trigger, stock
    grip_(.07, -.036, w, .03, .098, .034, ribs=0)
    for s in sides():
        for i in range(7):
            rod((s*.0143, .062+i*.0052, -.06-i*.007), (s*.0143, .078+i*.0044, -.055-i*.0085), .0008, 'wood#3a2316', seg=4)
    trigger(.026, -.04, drop=.032, length=.068)
    f = carved([(.128, -.004, -.034, .0125, 3), (.16, -.006, -.036, .015, 2.6), (.22, -.012, -.056, .0165, 2.3), (.3, -.024, -.088, .0185, 2.3), (.395, -.04, -.13, .0195, 2.5)], w)
    rextr(roundpoly([(.395, -.132), (.395, -.038), (.402, -.037), (.405, -.085), (.402, -.132)], .003), .038, .002, m=BLUED, plane='yz')
    for z in (-.055, -.115):
        screw((0, .4045, z), .0034, (-90, 0, 0), BRIGHT)
    # sights, controls
    rbox(.02, .035, .005, (0, .09, .017), BLUED, r=.001)
    extr([(-.009, 0), (.009, 0), (.009, .022), (.003, .024), (.0022, .017), (-.0022, .017), (-.003, .024), (-.009, .022)], .003, (0, .103, .022), BLUED, 'xz', b=.0005, rot=(-8, 0, 0))
    for s in sides():
        rextr(roundpoly([(.078, 0), (.118, 0), (.112, .017), (.098, .02)], .003), .002, .0006, (s*.0105, 0, .017), BLUED, 'yz')
        cyl(.005, .003, (s*.0165, .055, -.028), BRIGHT, axis='x', seg=14)
        rbox(.0028, .02, .004, (s*.0182, .047, -.03), BRIGHT, r=.001, rot=(14, 0, 0))
    pins([(-.02, -.024), (.105, -.026), (.09, -.026)], .0028, .0162)
    torus(.011, .0018, (0, .33, -.118), BRIGHT, axis='x', seg=18, seg2=6)


@asset('military', 'light-machine-gun', GN, 'weapon firearm gun lmg heavy')
def _():
    m, p = PARK, 'plastic~.35#3f4335'
    out = [(-.165, -.03), (.15, -.034), (.165, -.028), (.165, .022), (-.16, .022), (-.165, .016)]
    cut(out, .005, .05, .004, lambda: rbox(.02, .1, .016, (-.026, -.04, -.028), 'plastic~.35#1d1f22', r=.003), lambda: rbox(.02, .16, .006, (-.026, .05, .004), 'plastic~.35#1d1f22', r=.002), m=m)
    # feed cover, latch and rail
    rextr(roundpoly([(-.125, 0), (.12, 0), (.12, .02), (.09, .03), (-.09, .03), (-.125, .016)], .006), .052, .005, (0, 0, .0215), m, 'yz')
    for s in sides():
        rbox(.0035, .17, .006, (s*.0262, -.0, .03), m, r=.0015)
        rbox(.0035, .10, .006, (s*.0262, -.03, .041), m, r=.0015)
    cyl(.005, .058, (0, -.128, .026), BRIGHT, axis='x', seg=14)
    rail(-.08, .075, .0512, .021, m)
    rbox(.03, .018, .012, (0, .124, .028), m, r=.003)
    # belt feeding from the box
    with at(.0, -.045, -.0):
        n = 12
        pts = spline([(.002, 0, .013), (.026, 0, .017), (.05, 0, .01), (.066, 0, -.012), (.064, 0, -.04), (.05, 0, -.062)], 6)
        d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
        for i in range(n):
            q = [np.interp(d[-1]*(i+.3)/n, d, pts[:, k]) for k in range(3)]
            round_((q[0], -.005, q[2]), .066, .0052)
            pipe(.0062, .0053, .014, (q[0], .004, q[2]), BLUED, 12, axis='y')
        rbox(.052, .1, .082, (.03, 0, -.142), p, r=.006)
        rbox(.055, .104, .008, (.03, 0, -.064), p, r=.003)
        for y in (-.032, 0, .032):
            rbox(.003, .008, .062, (.0565, y, -.132), p, r=.001, seg=1)
        rbox(.004, .02, .022, (.058, 0, -.076), m, r=.0015)
        text('200', .016, (.0, -.0505, -.108), 'white', t=.001)
        rbox(.03, .06, .025, (0, 0, -.062), m, r=.004)
    # barrel, gas system, heat shield, carry handle
    turn([(0, -.62), (.0105, -.62), (.011, -.45), (.0125, -.4), (.0125, -.22), (.018, -.215), (.018, -.165), (0, -.165)], m=BLUED, seg=22)
    turn([(0, -.62), (.0112, -.62), (.0125, -.618), (.0125, -.61), (0, -.61)], seg=18)
    carve(lambda: turn([(0, -.69), (.0125, -.69), (.0142, -.686), (.0142, -.632), (.0118, -.62), (0, -.62)], seg=20), lambda: [box(.0045, .042, .05, (0, 0, 0), 'plastic~.35#1d1f22', (0, a, 0), c=True, b=0).V.__iadd__(np.array([0, -.662, 0])) for a in (0, 60, 120)],
          lambda: turn([(0, -.7), (.0055, -.7), (.0055, -.64), (0, -.64)], m='plastic~.35#1d1f22', seg=12), m=BLUED)
    turn([(0, -.47), (.0062, -.47), (.0085, -.462), (.0085, -.43), (.0068, -.425), (.0068, -.165), (0, -.165)], z=-.027, m=BLUED, seg=16)
    rbox(.022, .03, .05, (0, -.452, -.038), m, r=.004)
    top = lambda u, v: (.0265*math.sin(math.radians(-100+200*u)), -.385+.21*v, .001+.0265*math.cos(math.radians(-100+200*u)))
    sheet(top, 14, 1, m, .0016, soft=60)
    for i in range(7):
        for a in (-62, -31, 0, 31, 62):
            with at(0, -.37+i*.03, .001, (0, a, 0)):
                rbox(.0055, .018, .0012, (0, 0, .0263), 'plastic~.35#08080a', r=.0005, seg=1)
    rextr(roundpoly([(-.375, -.05), (-.175, -.054), (-.172, -.018), (-.375, -.014)], .008), .046, .01, m=p, plane='yz')
    for s in sides():
        for i in range(8):
            rbox(.003, .01, .024, (s*.0225, -.355+i*.023, -.046), p, r=.0012, seg=1)
    tube([(0, -.2, .026), (.012, -.198, .05), (.02, -.19, .075), (.02, -.17, .084)], [.0045, .0045, .0045, .005], BLUED, 10, 5)
    turn([(0, -.18), (.0098, -.18), (.0115, -.175), (.0105, -.13), (.0115, -.085), (.0098, -.08), (0, -.08)], .02, .084, 'plastic~.35#1e2023', 18)
    # sights
    rbox(.014, .018, .02, (0, -.575, .008), m, r=.002)
    box(.0026, .006, .024, (0, -.575, .027), BLUED, b=.0004)
    for s in sides():
        tube([(s*.005, -.575, .027), (s*.011, -.575, .037), (s*.0095, -.575, .05)], .0016, m, 6, 4)
    rbox(.026, .02, .008, (0, .1, .05), m, r=.002)
    extr(circ(.011, 18, 0, .012), .003, (0, .1, .057), m, 'xz', b=.0005, holes=[circ(.0035, 12, 0, .013)])
    cyl(.0055, .02, (.02, .1, .056), BLUED, axis='x', seg=14)
    # grip, stock, handle
    grip_(.105, -.03, 'plastic~.35#1e2023', .034, .102, .032)
    trigger(.06, -.033, drop=.036, length=.08, slim=.0026)
    f = carved([(.162, .018, -.03, .021, 4), (.2, .016, -.034, .021, 3.6), (.235, .014, -.05, .019, 3.2), (.3, .014, -.092, .019, 3.2), (.385, .014, -.104, .019, 3.4)], p, 24)
    rbox(.026, .11, .008, (0, .315, .012), 'plastic~.35#2c2f26', r=.003)
    for s in sides():
        for i in range(4):
            rbox(.003, .09-.012*i, .005, (s*.0185, .318+.004*i, -.02-i*.014), 'plastic~.35#2c2f26', r=.001, seg=1)
    pad(.387, .014, -.104, .038)
    tube([(-.03, .02, .006), (-.046, .02, .006)], .005, BRIGHT, 10, 0)
    cyl(.0075, .022, (-.055, .02, .006), 'plastic~.35#1d1f22', axis='x', seg=16)
    pins([(-.14, -.02), (.14, -.022), (.02, -.026)], .0036, .0252)
    legs2(-.41, -.03, .115, .175)


@asset('military', 'assault-rifle-wood', GN, 'weapon firearm gun')
def _():
    w, m = 'wood#8a4f2a', PARK
    out = [(-.135, -.036), (.115, -.036), (.135, -.026), (.135, .002), (-.13, .002), (-.135, -.004)]
    cut(out, .004, .032, .003, lambda: rbox(.012, .05, .02, (-.017, -.055, -.022), 'plastic~.35#1d1f22', r=.002), m=m)
    rbox(.006, .048, .018, (-.0125, -.055, -.021), m, r=.002)
    # dust cover with pressed ribs, bolt and handle
    A = np.radians(np.linspace(-6, 186, 15))
    loft([[(.0155*math.cos(a), y, .0+.0215*max(0, math.sin(a))**.8*(1 if -.028 < y < .11 else .93)) for a in A] for y in (-.03, -.027, .112, .13)], m, soft=40)
    for y in (.0, .026, .052, .078, .1):
        tube([(.0162*math.cos(a), y, .001+.0222*max(0, math.sin(a))**.8) for a in A[1:-1]], .0016, m, 6, 0)
    turn([(0, -.125), (.0095, -.125), (.0095, -.03), (0, -.03)], z=.0075, m=BRIGHT, seg=18)
    tube([(-.008, -.058, .006), (-.024, -.058, .006), (-.04, -.06, .009)], [.005, .0042, .0052], BRIGHT, 10, 4)
    rbox(.003, .1, .008, (-.0165, .05, -.006), 'plastic~.35#0c0c0e', r=.001)
    rextr(roundpoly([(-.01, -.012), (.06, -.022), (.092, -.014), (.092, -.004), (.06, -.008), (-.01, -.004)], .003), .003, .001, (-.0178, 0, 0), BLUED, 'yz')
    # barrel, gas tube, front sight, slant brake
    turn([(0, -.52), (.0078, -.52), (.0078, -.42), (.0095, -.4), (.0095, -.2), (.0125, -.18), (.0125, -.13), (0, -.13)], z=-.012, m=BLUED, seg=20)
    turn([(0, -.36), (.0082, -.36), (.0092, -.355), (.0092, -.13), (0, -.13)], z=.016, m=BLUED, seg=18)
    rextr(roundpoly([(-.395, -.024), (-.365, -.024), (-.348, .004), (-.348, .028), (-.375, .028), (-.392, .0)], .004), .022, .004, m=BLUED, plane='yz')
    rextr(roundpoly([(-.505, -.024), (-.475, -.024), (-.472, .0), (-.482, .03), (-.5, .03), (-.507, .0)], .004), .018, .003, m=BLUED, plane='yz')
    for s in sides():
        rextr(roundpoly([(-.5, .028), (-.48, .028), (-.484, .056), (-.496, .056)], .003), .0028, .0008, (s*.0072, 0, 0), BLUED, 'yz')
    cyl(.0018, .02, (0, -.49, .03), BRIGHT, seg=10)
    carve(lambda: turn([(0, -.557), (.0118, -.557), (.0125, -.555), (.0125, -.522), (.0105, -.519), (0, -.519)], z=-.012, seg=18), lambda: box(.05, .03, .03, (0, -.557, .0065), 'plastic~.35#1d1f22', (-32, 0, 0), c=True, b=0),
          lambda: turn([(0, -.57), (.0062, -.57), (.0062, -.53), (0, -.53)], z=-.012, m='plastic~.35#1d1f22', seg=12), m=BLUED)
    turn([(0, -.45), (.0028, -.45), (.0028, -.33), (0, -.33)], z=-.028, m=BRIGHT, seg=10)
    # wooden handguards
    f = carved([(-.33, -.006, -.034, .016, 2.6), (-.322, -.004, -.04, .0195, 2.7), (-.25, -.003, -.048, .0235, 2.6), (-.17, -.003, -.045, .0215, 2.7), (-.142, -.004, -.04, .018, 2.8)], w)
    for s in sides():
        rbox(.003, .09, .007, (s*.0232, -.235, -.031), 'plastic~.35#141210', r=.0014, seg=1)
    carved([(-.33, .028, .004, .013, 2.5), (-.322, .031, .002, .0155, 2.5), (-.24, .032, .001, .017, 2.5), (-.15, .031, .002, .0155, 2.5), (-.143, .029, .004, .014, 2.5)], w, 16)
    for y in (-.337, -.139):
        rbox(.036, .009, .05, (0, y, -.037), BLUED, r=.006)
    # rear sight block with leaf
    rextr(roundpoly([(-.14, 0), (-.085, 0), (-.09, .02), (-.135, .026)], .004), .024, .003, (0, 0, .002), m, 'yz')
    rbox(.013, .062, .0035, (0, -.095, .0275), BLUED, r=.001, rot=(5, 0, 0))
    rbox(.02, .01, .006, (0, -.1, .029), BLUED, r=.0015, rot=(5, 0, 0))
    for s in sides():
        box(.0045, .003, .006, (s*.0038, -.066, .033), BLUED, b=.0004)
    # curved ribbed magazine
    c = np.array([-.34, -.055])
    R = .285
    rings_ = []
    for a in np.linspace(2, -39, 18):
        q = math.radians(a)
        u, v = np.array([math.cos(q), math.sin(q)]), 0
        k = .0
        rings_.append([(x, *(c+u*(R+o))) for x, o in ((-.0115, -.026), (-.0125, -.024), (-.0125, .026), (-.0115, .029), (.0115, .029), (.0125, .026), (.0125, -.024), (.0115, -.026))])
    loft(rings_, BLUED, soft=30)
    for s in sides():
        for o in (-.014, .001, .016):
            tube([(s*.0125, *(c+np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])*(R+o))) for a in np.linspace(-6, -36, 9)], .0021, BLUED, 6, 0)
    q = math.radians(-39.5)
    rbox(.029, .062, .006, (0, *(c+np.array([math.cos(q), math.sin(q)])*(R+.001))), BLUED, r=.002, rot=(-39.5, 0, 0), c=True)
    rextr(roundpoly([(-.018, -.036), (.0, -.036), (-.002, -.058), (-.01, -.062)], .003), .012, .002, m=BLUED, plane='yz')
    # grip, stock
    grip_(.068, -.036, w, .029, .096, .036, d=.04, ribs=0)
    for s in sides():
        for i in range(8):
            rod((s*.0138, .064+i*.0048, -.058-i*.0075), (s*.0138, .084+i*.0042, -.058-i*.0085), .0008, 'wood#5e3218', seg=4)
    trigger(.032, -.036, drop=.034, length=.074)
    carved([(.13, -.004, -.03, .0125, 3), (.15, -.004, -.034, .0145, 2.7), (.2, -.008, -.05, .0165, 2.4), (.28, -.018, -.083, .0185, 2.4), (.365, -.03, -.118, .0195, 2.6)], w)
    rextr(roundpoly([(.364, -.12), (.364, -.028), (.371, -.027), (.373, -.075), (.37, -.12)], .003), .037, .002, m=BLUED, plane='yz')
    pins([(-.105, -.026), (.0, -.028), (.055, -.026), (.118, -.02), (-.12, -.006)], .003, .0162)
    torus(.011, .0018, (.0, .31, -.108), BRIGHT, axis='x', seg=18, seg2=6)
    torus(.009, .0016, (.0165, -.345, -.018), BRIGHT, axis='x', seg=16, seg2=6)


@asset('military', 'pistol-service', GN+' stealth-action', 'weapon handgun sidearm')
def _():
    p, sl = 'plastic~.35#1c1e21', 'steel~.35#3a3e43'
    out = [(-.095, .0), (.084, .0), (.091, .006), (.091, .022), (.086, .028), (-.088, .028), (-.095, .021)]
    cut(out, .003, .0262, .0035, lambda: rbox(.02, .034, .02, (-.01, -.012, .012), 'plastic~.35#1d1f22', r=.0015),
          lambda: [box(.004, .0024, .021, (s*.0136, y, .004), 'plastic~.35#1d1f22', (-14, 0, 0), b=0) for s in (-1, 1) for y in [.05+i*.0052 for i in range(7)]+[-.082+i*.0052 for i in range(4)]],
          lambda: turn([(0, -.11), (.0078, -.11), (.0078, -.085), (0, -.085)], z=.0165, m='plastic~.35#1d1f22', seg=18), m=sl)
    rbox(.0175, .032, .012, (-.002, -.012, .0135), BRIGHT, r=.0015)
    turn([(.0046, -.075), (.0046, -.096), (.0056, -.0975), (.0068, -.0975), (.0074, -.096), (.0074, -.075)], z=.0165, m=BRIGHT, seg=22)
    turn([(0, -.088), (.0047, -.088), (.0047, -.086), (0, -.086)], z=.0165, m='plastic~.35#050506', seg=14)
    turn([(0, -.0945), (.0034, -.0945), (.0038, -.093), (.0038, -.08), (0, -.08)], z=.0045, m=BLUED, seg=14)
    # frame with accessory rail
    fr = [(-.09, -.016), (-.03, -.017), (-.026, -.012), (.034, -.012), (.05, -.014), (.092, -.004), (.094, .0005), (-.09, .0005)]
    rextr(roundpoly(fr, .003), .0252, .003, m=p, plane='yz')
    for i in range(3):
        box(.0262, .0035, .004, (0, -.08+i*.012, -.0145), 'plastic~.35#0c0d0e', b=0)
    for s in sides():
        rbox(.0022, .045, .003, (s*.0125, -.063, -.0085), p, r=.0008, seg=1)
        rbox(.0025, .026, .0055, (s*.013, .024, -.0065), BLUED, r=.001)
        for i in range(4):
            box(.0008, .0012, .0045, (s*.0144, .017+i*.0035, -.006), BRIGHT, b=0)
        rbox(.0022, .008, .008, (s*.0128, -.008, -.0095), BLUED, r=.001)
        cyl(.0014, .0008, (s*.0133, .068, .016), 'gloss#d8321e', axis='x', seg=8)
    # grip: stippled panels, straps, magazine base
    st = []
    for t in np.linspace(0, 1, 15):
        g = .0016*math.sin(t*TAU*2.6+.6)*(.1 < t < .92)
        st.append((-.006-.098*t, .036+.022*t+g, .087+.0165*t+.005*math.sin(math.pi*t*1.1)-.006*(1-t)**3, .0148-.001*math.sin(math.pi*t)))
    A = np.arange(24)*TAU/24
    e = 2/3.
    sk = lambda t, a: None
    loft([[(hw*np.sign(c)*abs(c)**e, (a+b)/2+(b-a)/2*np.sign(s)*abs(s)**e, z) for c, s in zip(np.cos(A), np.sin(A))] for z, a, b, hw in st][::-1], p, soft=55)
    for s in sides():
        rextr(roundpoly([(.046, -.026), (.081, -.03), (.1, -.09), (.064, -.092)], .006), .0016, .0006, (s*.0143, 0, 0), 'plastic~.35#121315', 'yz', rot=(0, 0, 0))
        for i in range(8):
            for j in range(5):
                y, z = .052+j*.0066+i*.0024, -.034-i*.0072
                with at(s*.0149, y, z, (0, s*90, 0)):
                    lathe([(.0016, 0), (.0009, .0008), (0, .001)], m='plastic~.35#121315', seg=5, soft=20)
    for i in range(9):
        t = .2+.075*i
        rbox(.016, .0024, .0026, (0, .0885+.0165*t+.005*math.sin(math.pi*t*1.1), -.006-.098*t), p, r=.0008, seg=1, c=True, rot=(-10, 0, 0))
    rbox(.029, .056, .0075, (0, .0815, -.1125), p, r=.0028, rot=(3, 0, 0))
    tube([(0, -.028, -.014), (0, -.029, -.034), (0, -.024, -.045), (0, .0, -.0465), (0, .024, -.043), (0, .036, -.028)], .0026, p, 10, 5, flat=2.4)
    trigger(.012, -.0135, guard=False, w=.0068)
    # sights and hammer
    rextr([(-.087, 0), (-.079, 0), (-.0795, .0055), (-.084, .006)], .004, .0006, (0, 0, .0278), BLUED, 'yz')
    extr([(-.0105, 0), (.0105, 0), (.0095, .0065), (.0022, .0065), (.0022, .0028), (-.0022, .0028), (-.0022, .0065), (-.0095, .0065)], .008, (0, .078, .0278), BLUED, 'xz', b=.0004)
    for x, y, z in ((-.0056, .0822, .0318), (.0056, .0822, .0318), (0, -.0793, .0312)):
        cyl(.0011, .0006, (x, y, z), 'white', axis='y', seg=10)
    rextr(spline([(.088, .002), (.096, .006), (.101, .016), (.099, .021), (.093, .018), (.088, .014)], 4, True), .006, .0012, m=BLUED, plane='yz')
    pins([(.002, -.008), (.05, -.009)], .0019, .0128)


@asset('military', 'revolver-frontier', 'open-world-crime-sandbox rail-shooter military-fps', 'weapon handgun western cowboy')
def _():
    m, c = BLUED, 'silver#6d655c'
    turn([(0, -.172), (.0078, -.172), (.0082, -.1), (.0088, -.032), (0, -.032)], z=.0185, m=m, seg=24)
    bore(-.1755, .0079, .0185, m=m)
    turn([(0, -.128), (.0046, -.128), (.0052, -.126), (.0052, -.032), (0, -.032)], -.0045, .0035, m, 14)  # ejector housing
    rbox(.003, .014, .0085, (-.0105, -.112, .0), BRIGHT, r=.0014)
    turn([(0, -.135), (.002, -.135), (.002, -.125), (0, -.125)], -.0045, .0035, BRIGHT, 10)
    # frame open around the cylinder
    out = [(-.034, -.0145), (.034, -.0145), (.05, -.008), (.055, .004), (.052, .022), (.044, .034), (.02, .0365), (-.034, .035)]
    cut(out, .004, .0205, .003, lambda: box(.05, .0455, .0375, (0, -.004, -.0068), 'plastic~.35#1d1f22', b=0), lambda: box(.0022, .09, .006, (0, 0, .034), 'plastic~.35#1d1f22', b=0), m=c)
    with node('cylinder', 0, -.004, .012):
        with at(0, 0, 0):
            R = .0187
            a = np.arange(72)*TAU/72
            k = np.cos(6*(a-math.pi/6*0))
            rows = []
            for y, dp in ((-.0215, .92), (-.0205, 1), (.004, 1), (.012, .35), (.014, 0), (.0195, 0), (.0215, 0)):
                r = R*(1 if y < .0195 else .97)-(.0032*np.clip((k-.55)/.45, 0, 1)**.6)*dp*(y < .013)
                rows.append(np.c_[r*np.cos(a), np.full(72, y), r*np.sin(a)])
            loft(rows, m, soft=30)
            for i in ring(6, .0112, 30, 'y'):
                cyl(.0046, .001, (0, -.0216, 0), 'plastic~.35#070708', axis='y', seg=16, b=0)
                turn([(0, -.021), (.0018, -.0222), (.0038, -.0213), (0, -.0213)], m='silver#8d7f73', seg=12)
                turn([(0, .0212), (.0052, .0212), (.0052, .0224), (.0046, .0228), (0, .0228)], m='gold', seg=16)
                cyl(.0018, .0004, (0, .0229, 0), BRIGHT, axis='y', seg=10)
            for i in ring(6, .0186, 12, 'y'):
                rbox(.0016, .0055, .0035, (0, .0165, 0), 'plastic~.35#0d0e10', r=.0006, c=True, seg=1)
            turn([(0, -.026), (.004, -.026), (.004, -.0215), (0, -.0215)], m=BRIGHT, seg=14)
    turn([(0, -.045), (.0026, -.045), (.0034, -.043), (.0034, -.03), (0, -.03)], z=.012-.0, m=BRIGHT, seg=12)
    cyl(.0165, .004, (.0055, .024, .013), c, axis='y', seg=26)  # recoil shield and gate
    rextr(spline([(.019, .002), (.028, .0), (.032, .012), (.028, .024), (.019, .022)], 4, True), .004, .0014, (-.0125, 0, 0), c, 'yz')
    # grip: brass straps with walnut panels
    prof = [(.03, -.013), (.05, -.006), (.058, .008), (.064, .008), (.069, -.004), (.078, -.028), (.094, -.06), (.103, -.085), (.1, -.0975), (.084, -.101), (.066, -.097), (.062, -.086), (.058, -.06), (.047, -.036), (.036, -.02)]
    q = spline(prof, 3, True)
    rextr(q, .0115, .0012, m='brass', plane='yz')
    for s in sides():
        g = np.array(q)
        cen = g.mean(0)
        inn = cen+(g-cen)*[.9, .95]+[0, -.002]
        inn = inn[inn[:, 1] < -.004]
        k = len(inn)
        lv = [(1, .0055), (1, .0085), (.93, .0112), (.75, .0132), (.45, .0143), (.1, .0147)]
        c2 = inn.mean(0)
        ax = lambda p, f: (c2[0]+(p[0]-c2[0])*f, c2[1]+(p[1]-c2[1])*(f if f == 1 else f*.6+.4*f))
        r_ = [[(s*x, *ax(p, f)) for p in inn] for f, x in lv]
        loft(r_ if s < 0 else [x[::-1] for x in r_], 'walnut~.5', soft=70, grain='z')
        lathe([(.0052, 0), (.0052, .0012), (.004, .0018), (0, .0021)], (s*.0143, .071, -.044), 'brass', 20, rot=(0, s*90, 0))
        extr(star(5, .0034, .0015), .0008, (s*.0167, .071, -.044), 'silver', 'yz', b=0)
    tube([(0, -.012, -.013), (0, -.012, -.029), (0, -.004, -.04), (0, .012, -.043), (0, .03, -.038), (0, .042, -.024)], .0024, 'brass', 10, 5, flat=2.3)
    p = spline([(.012, -.012), (.01, -.02), (.0135, -.03), (.009, -.0365), (.0065, -.036), (.0085, -.03), (.004, -.02), (.004, -.012)], 4, True)
    rextr(p, .0055, .001, m=BRIGHT, plane='yz')
    # hammer with chequered spur
    h = spline([(.044, .004), (.056, .008), (.058, .022), (.066, .034), (.077, .0385), (.0765, .0425), (.063, .041), (.053, .036), (.047, .0305), (.044, .018)], 4, True)
    rextr(h, .0068, .0014, m=BRIGHT, plane='yz')
    for i in range(4):
        box(.006, .0008, .0008, (0, .066+i*.003, .0418+i*.0003), 'plastic~.35#1d1f22', b=0)
    rextr(roundpoly([(-.17, 0), (-.153, 0), (-.158, .009), (-.166, .0095)], .002), .0024, .0007, (0, 0, .0255), BRIGHT, 'yz')
    for y, z in ((-.028, -.009), (.041, -.002), (.03, -.0095)):
        pins([(y, z)], .0021, .0103)
    for s in sides():  # light engraving
        with at(s*.0104, .037, .015, (0, 0, s*90)):
            scroll((0, .006), .005, .0005, 'silver#a39a8c', s=s, y=0)
            scroll((-s*.002, -.006), .004, .0005, 'silver#a39a8c', s=-s, y=0)


@asset('military', 'rocket-launcher', GN+' vehicular-combat', 'weapon explosive heavy')
def _():
    g, r = 'paint#59603c', 'paint#4c5334'
    turn([(.0365, -.5), (.0365, .5), (.041, .5), (.0425, .498), (.0425, .2), (.044, .195), (.044, .12), (.0425, .115), (.0425, -.46), (.0455, -.465), (.0455, -.498), (.044, -.5), (.0365, -.5)], m=g, seg=30, soft=30)
    # flared rear cone with a bolted collar
    turn([(.0385, .49), (.0385, .53), (.056, .6), (.0585, .6), (.0585, .594), (.0435, .528), (.0435, .505), (.047, .503), (.047, .488), (.0385, .488)][::-1], m=PARK, seg=30, soft=30)
    for i in ring(8, .0465, 0, 'y'):
        cyl(.003, .004, (0, .496, 0), BRIGHT, axis='x', seg=6, b=0)
    # rocket: warhead, fuze, driving bands
    w = 'paint#6b3a28'
    turn([(0, -.79), (.004, -.79), (.0062, -.786), (.0068, -.772), (.0068, -.762), (.0105, -.76), (.0125, -.74), (0, -.74)], m=BRIGHT, seg=20)
    turn([(.012, -.742), (.022, -.715), (.036, -.675), (.047, -.632), (.0515, -.6), (.052, -.585), (.0505, -.572), (.043, -.55), (.034, -.525), (.03, -.505), (.03, -.46), (0, -.46)], m=w, seg=32, soft=40)
    turn([(.0522, -.603), (.0532, -.602), (.0532, -.588), (.0522, -.587)], m='gloss#e3b52c', seg=32)
    turn([(.0305, -.518), (.0325, -.517), (.0325, -.51), (.0305, -.509)], m=BRIGHT, seg=28)
    for i in ring(4, .0418, 45, 'y'):
        rbox(.0016, .03, .006, (0, -.655, 0), 'gloss#e3b52c', r=.0005, seg=1, rot=(0, 0, 0), c=True)
    # rings and carrying points
    for y in (-.33, -.05, .2):
        pipe(.0465, .042, .016, (0, y, 0), PARK, 30, axis='y')
        rbox(.014, .016, .012, (0, y, -.056), PARK, r=.002)
        screw((0, y, -.0565), .003, (180, 0, 0), BRIGHT)
    # trigger group and grips
    rextr(roundpoly([(-.045, -.066), (.115, -.066), (.125, -.055), (.12, -.04), (-.05, -.04)], .006), .032, .005, m=PARK, plane='yz')
    grip_(.082, -.062, 'plastic~.35#1e2023', .032, .1, .03)
    grip_(-.13, -.052, 'plastic~.35#1e2023', .032, .1, .012)
    rbox(.03, .06, .014, (0, -.128, -.056), PARK, r=.004)
    trigger(.035, -.064, drop=.036, length=.08, slim=.0026)
    rextr(spline([(.118, -.052), (.132, -.047), (.142, -.034), (.138, -.03), (.126, -.036), (.116, -.042)], 4, True), .008, .0016, m=BRIGHT, plane='yz')
    pins([(-.03, -.053), (.02, -.053), (.1, -.053)], .003, .0162)
    # shoulder rest and heat shroud
    f = carved([(.21, -.04, -.062, .02, 2.6), (.24, -.036, -.072, .032, 2.6), (.3, -.034, -.07, .037, 2.6), (.37, -.036, -.074, .034, 2.6), (.405, -.04, -.062, .02, 2.6)], 'tread~.4#26282a')
    top = lambda u, v: (.0462*math.sin(math.radians(-150+300*u)), .255+.2*v, .0462*math.cos(math.radians(-150+300*u)))
    sheet(top, 22, 1, 'wood#6b4427', .004, soft=60)
    for y in (.262, .448):
        pipe(.0491, .046, .007, (0, y, 0), BRIGHT, 30, axis='y')
    # optical sight on its bracket
    with at(-.012, 0, 0):
        rextr(roundpoly([(-.1, .035), (-.02, .035), (-.03, .062), (-.09, .062)], .005), .012, .002, (-.035, 0, 0), PARK, 'yz')
        rbox(.03, .1, .042, (-.036, -.06, .06), 'plastic~.35#23262a', r=.006)
        turn([(0, -.135), (.0155, -.135), (.0165, -.132), (.0165, -.112), (0, -.112)], -.036, .081, 'plastic~.35#1d1f22', 22)
        with at(-.036, -.1345, .081, (90, 0, 0)):
            ball(.014, (0, 0, -.001), 'gloss#28508c', s=(1, 1, .2), lo=0, seg=20)
        turn([(0, -.012), (.013, -.012), (.014, .006), (.0165, .012), (.0175, .034), (.015, .036), (.012, .03), (0, .03)], -.036, .081, 'tread~.4#1c1c1e', 22)
        with at(-.036, -.06, .102):
            lathe([(0, 0), (.0095, 0), (.0095, .009), (.0085, .01), (0, .01)], m='plastic~.35#1d1f22', seg=20, flute=(16, .04))
        with at(-.051, -.075, .081, (0, -90, 0)):
            lathe([(0, 0), (.0085, 0), (.0085, .009), (.0075, .01), (0, .01)], m='plastic~.35#1d1f22', seg=20, flute=(16, .04))
    # iron sights, stencil, sling
    rextr(roundpoly([(-.42, .04), (-.4, .04), (-.404, .08), (-.416, .08)], .003), .004, .0008, m=PARK, plane='yz')
    extr(circ(.011, 20, 0, .083), .003, (.0, .13, .0), PARK, 'xz', b=.0005, holes=[circ(.0045, 12, 0, .084)])
    rbox(.008, .012, .035, (0, .13, .041), PARK, r=.0015)
    for s in (1,):
        with at(s*.0428, -.24, 0, (0, 0, 90)):
            text('ROCKET 84', .018, (0, 0, -.008), 'gloss#e3b52c', t=.0012) if False else text('FRONT', .018, (0, 0, -.008), 'gloss#e3b52c', t=.0012)
    p0, p1 = np.array([.03, -.33, -.05]), np.array([.03, .2, -.05])
    t = np.linspace(0, 1, 26)
    line = np.c_[.03+.012*np.sin(t*9), p0[1]+(p1[1]-p0[1])*t, -.05-.15*4*t*(1-t)*(.9+.1*np.sin(t*5))]
    w2 = .0125
    sheet(lambda u, v: (np.interp(u, t, line[:, 0])+w2*(v-.5)*2*math.cos(u*5+.4), np.interp(u, t, line[:, 1]), np.interp(u, t, line[:, 2])+w2*(v-.5)*2*math.sin(u*5+.4)), 40, 2, 'cloth#6d6a45', .002)
    for p in (p0, p1):
        torus(.012, .002, tuple(p+[-.012, 0, .0]), BRIGHT, axis='y', seg=16, seg2=6)
