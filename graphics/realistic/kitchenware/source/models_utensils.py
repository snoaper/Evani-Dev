"""Knives, hand tools and prep ware."""
from surfaces import *

@material
def blade_steel(n):
    x, y, z = n.xyz(n.lc); e = n.attr('edge')
    g = n.noise(2600, 3, .6, at=n.vec(x * .9, y * .04, z * .04), w=1.0); m = n.noise(26, 5, .7, w=4.0)
    return dict(color=n.mix('#cfcdc9', '#b7b4af', m.step(.4, .8) * .4), rough=.21 + (g - .5) * .16 * (1.0 - e) - e * .1 + m.step(.55, .8) * .07 + scuffs(n) * .08, metal=1.0, height=g * .000006 * (1.0 - e))

def blade(top, bot, th, tip=.15, edge=.012, nx=90, nz=16, mat='blade_steel', serr=0):
    """Ground blade along +x lying on edge. top/bot are lists of (x, z)."""
    from scipy.interpolate import PchipInterpolator
    T, B = np.array(top), np.array(bot); x0, x1 = T[0, 0], T[-1, 0]
    xs = x0 + (x1 - x0) * (1 - (1 - np.linspace(0, 1, nx)) ** 1.5); ft, fb = PchipInterpolator(*T.T)(xs), PchipInterpolator(*B.T)(xs)
    if serr: fb = fb + .0011 * np.abs(np.sin(np.pi * xs / serr)) * smooth(x0 + .012, x0 + .02, xs)
    s = np.r_[0, edge * .35, edge, np.linspace(edge, 1, nz - 2)[1:]]; V = []
    for side in (1, -1):
        for x, a, b in zip(xs, ft, fb):
            h = a - b; k = np.clip(s, 0, 1); t = th * (1 - (1 - tip) * smooth(x0, x1, x) ** 1.5) * np.minimum(1, .16 + .84 * k ** .8) * np.where(s <= 0, .05, 1) / 2 * np.where(s >= 1, .86, 1)
            V.append(np.stack([np.full(len(k), x), side * t, b + h * k], 1))
    m = len(s); V = np.vstack(V); F = grid_faces(m, nx, False, False); off = nx * m
    G = [tuple(off + i for i in f[::-1]) for f in F]; R = []
    for i in range(nx - 1):
        a, b = i * m, (i + 1) * m; R += [(a, b, off + b, off + a), (a + m - 1, off + a + m - 1, off + b + m - 1, b + m - 1)]
    e = (nx - 1) * m
    for j in range(m - 1): R += [(j, off + j, off + j + 1, j + 1), (e + j, e + j + 1, off + e + j + 1, off + e + j)]
    p = Part(V, F + G + R, mat, sharp=28); p.set('edge', np.tile((s <= edge * 1.01).astype(float), nx * 2)); return p

def scales(L, h, th, prof, mat, x0=0, z0=0, rivets=(), r=.0035):
    """Full-tang riveted handle: steel tang between two shaped scales. prof is (t, up, down) factors."""
    P = np.array(prof); from scipy.interpolate import PchipInterpolator
    x = np.linspace(0, 1, 40); up, dn = PchipInterpolator(P[:, 0], P[:, 1])(x) * h, PchipInterpolator(P[:, 0], P[:, 2])(x) * h
    o = np.r_[np.stack([x0 - x * L, z0 + up], 1), np.stack([x0 - x[::-1] * L, z0 - dn[::-1]], 1)]
    t = plate(o * (1, 1), .0026, 'steel_flat', .0003, 2, sub=.01); t.rot('X', 90)
    for s in (1, -1):
        q = plate(o, th, mat, .0038, 6, sub=.005); q.rot('X', 90); y = q.v[:, 1]; q.v[:, 1] = np.where(y * s > 0, y, 0) + s * .0013
        q.v[:, 1] = np.where(np.abs(q.v[:, 1]) < .00135, s * .0013, q.v[:, 1])
    for rx in rivets:
        zc = z0 + (np.interp(rx, x, up) - np.interp(rx, x, dn)) / 2
        for s in (1, -1): rivet((x0 - rx * L, s * (th / 2 + .0011), zc), (0, s, 0), r, 'steel_polished', h=.14)

HAND = [(0, .5, .5), (.08, .5, .52), (.35, .56, .44), (.62, .52, .50), (.85, .46, .66), (.96, .36, .74), (1, .18, .60)]

def lay(deg=90, dz=0):
    """Rest the knife on its side."""
    for p in PARTS: p.rot('X', deg)

@model('Chef\u2019s knife', 'knife chef kitchen cook cutting steel')
def chefs_knife():
    blade([(0, .046), (.08, .0455), (.15, .037), (.19, .022), (.205, .0095)], [(0, 0), (.08, .0004), (.14, .0035), (.18, .0072), (.205, .0092)], .0024, edge=.05)
    b = sweep([(-.012, 0, .034), (.001, 0, .034)], rrect(.013, .0262, .004, 5), 'steel_polished', 14, [(1.38, 1), (1.3, 1), (.62, .97), (.28, .9)]); 
    scales(.118, .0262, .0165, HAND, 'dark_handle', -.011, .034, (.17, .48, .79)); lay(); return dict(size=2048)

@model('Bread knife', 'knife bread serrated kitchen steel')
def bread_knife():
    blade([(0, .034), (.12, .0335), (.19, .030), (.218, .017)], [(0, 0), (.12, .0005), (.19, .0045), (.218, .0165)], .0021, .4, .09, 260, serr=.0072)
    sweep([(-.010, 0, .022), (.001, 0, .022)], rrect(.013, .0242, .004, 5), 'steel_polished', 12, [(1.25, 1), (.6, .97), (.3, .9)])
    scales(.122, .0245, .0165, HAND, 'walnut', -.009, .022, (.17, .48, .79)); lay(); return dict(size=2048)

@model('Paring knife', 'knife paring small kitchen steel')
def paring_knife():
    blade([(0, .020), (.05, .0195), (.075, .013), (.088, .0045)], [(0, 0), (.05, .0002), (.075, .002), (.088, .0042)], .0016, .3, .06, 80)
    scales(.098, .0205, .014, HAND, 'olive_wood', 0, .0112, (.17, .48, .79), .0026); lay(); return dict(size=1024)

@model('Meat cleaver', 'cleaver knife butcher kitchen steel')
def meat_cleaver():
    b = blade([(0, .086), (.08, .087), (.165, .083)], [(0, .002), (.08, 0), (.165, .003)], .0042, .9, .10, 70, 20)
    scales(.128, .029, .020, HAND, 'walnut', .001, .068, (.17, .48, .79), .0042); lay(); return dict(size=2048)

def bowl_tool(L, W, depth, mat, handle, th=.004, slots=0):
    """Spoon shape: hollow oval bowl blended into a long handle along -x."""
    pass

def spoon(mat, bl, bw, depth, hl, hw, hth, th, bend=.0, tipw=1.2, egg=.12, nu=72, neck=.45, lift=0.0, rows=26, sc=None):
    """Spoon with a hollow bowl at x>0 and a swept handle toward -x."""
    a = np.linspace(0, 2 * np.pi, nu, endpoint=False); V = []
    R = np.r_[0.02, np.linspace(.12, 1, rows)]
    def pt(r, inner):
        x = np.cos(a); y = np.sin(a); w = 1 + egg * x; z = -depth * (1 - r ** 2.2)
        if inner: q = r * (1 - th * .55 / bw); return np.c_[bl / 2 * q * x, bw / 2 * q * y * w, np.full(nu, z + th * (1 - .55 * r ** 4))]
        return np.c_[bl / 2 * r * x, bw / 2 * r * y * w, np.full(nu, z)]
    rows_ = [pt(r, True) for r in R] + [pt(1.0, True) * (1.004, 1.004, 1) - (0, 0, th * .12)] + [pt(r, False) for r in R[::-1]]
    F = grid_faces(nu, len(rows_)); F.append(tuple(range(nu))[::-1]); F.append(tuple(range((len(rows_) - 1) * nu, len(rows_) * nu)))
    b = Part(np.vstack(rows_), F, mat, sharp=60)
    return b

@model('Wooden cooking spoon', 'spoon wooden cooking utensil beech')
def wooden_spoon():
    def f(p):
        x, y, z = p.T
        rx, ry, rz = .037, .026, .0105; cx = .0
        q = np.sqrt((x / rx) ** 2 + (y / ry) ** 2 + (z / rz) ** 2); bowl = (q - 1) * rz * .8
        t = np.clip((-.02 - x) / .22, 0, 1); hr = .0058 - .0008 * np.sin(np.pi * t) + .0012 * t
        zc = .004 + .010 * t; d = np.sqrt(y ** 2 + (z - zc) ** 2) - hr; cap = np.maximum(-.245 - x, x + .018); h = np.where(cap > 0, np.sqrt(np.maximum(d, 0) ** 2 + cap ** 2), d)
        s = smin(bowl, h, .010)
        q2 = np.sqrt((x / .031) ** 2 + (y / .0205) ** 2 + ((z - .0085) / .0125) ** 2); hol = (q2 - 1) * .0105
        top = z - .0082 - np.maximum(0, -x - .015) * 3
        return -smin(-np.maximum(s, top), hol, .0018) if True else s
    p = isosurf(f, (-.253, -.030, -.014), (.042, .030, .026), .00125, 'beech'); return dict(size=2048)

def flat_tool(outline, th, mat, slots=(), curve=0, z=0, sub=.005):
    p = plate(outline, th, mat, min(th * .35, .0008), 3, slots, sub=sub); return p

def tool_handle(x0, x1, z0, z1, w=.022, t=.015, mat='black_plastic', hole=True):
    sweep([(x0, 0, z0), ((x0 + x1) / 2, 0, (z0 + z1) / 2 + .003), (x1, 0, z1)], ellipse(w, t, 24), mat, 60, [(.6, .7), (.85, .95), (1, 1), (.96, 1), (1.05, 1), (1.1, .95), (.55, .5)])
    if hole: lathe([(.0036, -.0085), (.0048, -.0082), (.0048, .0082), (.0036, .0085), (.0030, .0075), (.0030, -.0075), (.0036, -.0085)], 'steel_polished', 24).move(x1 + .012 * np.sign(x0 - x1), 0, z1 - .0005)

@model('Slotted turner', 'spatula turner slotted utensil flipper')
def slotted_turner():
    o = fillet([(0, -.032, .004), (.092, -.041, .009), (.092, .041, .009), (0, .032, .004), (-.022, .008, .02), (-.022, -.008, .02)], 8)
    S = [rrect(.056, .0062, .003, 6) + (.049, y) for y in (-.0255, -.0128, 0, .0128, .0255)]
    p = plate(o, .0014, 'steel_flat', .0004, 2, S, sub=.004); p.warp(lambda v: v + np.stack([0 * v[:, 0], 0 * v[:, 0], .010 * (1 - smooth(-.03, .03, v[:, 0])) + .0015 * np.cos(v[:, 1] * 30)], 1))
    strap([(-.010, 0, .0095), (-.030, 0, .015), (-.07, 0, .031), (-.13, 0, .043)], .013, .0032, 'steel_flat', 40, [(1.1, .7), (.9, 1), (.8, 1.1), (1, 1)])
    tool_handle(-.115, -.255, .041, .056); return dict(size=2048)

@model('Soup ladle', 'ladle soup utensil steel')
def soup_ladle():
    R = .044; prof = [(R * math.sin(t), -R * .86 * math.cos(t)) for t in np.linspace(0, 1.5, 22)]; inn = [(max(r - .0011 * (r / R), 0), z + .0012) for r, z in prof[::-1]]
    b = lathe(np.vstack([prof, [(R + .0012, .0042), (R + .0008, .0056), (R - .0008, .0050)], inn]), 'steel_brushed', 96); b.v[:, 2] += .003 * np.cos(np.arctan2(b.v[:, 1], b.v[:, 0]) * 2) * smooth(-.01, .005, b.v[:, 2])
    strap([(-R + .0008, 0, -.010), (-R - .001, 0, .006), (-R - .006, 0, .05), (-R - .012, 0, .13), (-R - .018, 0, .20)], .015, .003, 'steel_flat', 60, [(1.2, .7), (1, 1), (.75, 1.2), (.75, 1.1), (1, 1)], up=(1, 0, 0))
    q = len(PARTS); sweep([(-R - .015, 0, .165), (-R - .021, 0, .24), (-R - .025, 0, .30)], ellipse(.021, .014, 24), 'black_plastic', 56, [(.6, .7), (.95, 1), (1, 1), (1.05, 1), (.55, .5)], up=(1, 0, 0))
    rivet((-R + .0016, .003, -.004), (1, 0, 0), .0024); rivet((-R + .0016, -.003, -.004), (1, 0, 0), .0024)
    for p in PARTS: p.rot('Y', -72)
    return dict(size=2048)

@model('Balloon whisk', 'whisk balloon utensil steel baking')
def balloon_whisk():
    for i in range(6):
        a = i * math.pi / 6; k = 1 - .012 * i; c, s = math.cos(a), math.sin(a); o = .0065
        P = [(x, y * k) for x, y in ((0, o * .9), (.02, .009), (.06, .021), (.105, .0305), (.135, .027), (.152, .014), (.157, 0))]; P = P + [(x, -y) for x, y in P[-2::-1]]
        sweep([(x - i * .0014 * (x > .15), y * c, y * s) for x, y in P], .00095, 'steel_mirror', 110)
    lathe(ring([(0, 0), (.0085, 0, .001), (.0095, .012, .003), (.0088, .020, .001), (.0088, .022), (.0105, .024, .001), (.0125, .060, .03), (.0105, .100, .03), (.0128, .128, .01), (.009, .140, .006), (0, .1405)], .004), 'steel_brushed', 56).rot('Y', -90).move(.006, 0, 0)
    a = np.linspace(0, 2 * np.pi, 40, endpoint=False); sweep(np.stack([-.1395 + -.009 * (1 + np.cos(a)) , .0065 * np.sin(a), 0 * a], 1), .0013, 'steel_mirror', closed=True); return dict(size=1024)

@model('Kitchen tongs', 'tongs utensil steel kitchen')
def kitchen_tongs():
    for s in (1, -1):
        u = [(-.135, 0, .003), (-.128, 0, .0095), (-.06, 0, .017), (.06, 0, .022), (.10, 0, .020), (.135, 0, .006)]
        c = fillet([(-.5, -.35), (-.5, .1, .06), (.5, .1, .06), (.5, -.35), (.44, -.35), (.44, .02, .04), (-.44, .02, .04), (-.44, -.35)], 4, True) * (.021, .017)
        p = sweep(u, c[::-1], 'steel_flat', 90, [(.8, .7), (.95, 1), (1, 1), (.85, .8), (1.0, .55), (1.75, .5), (1.65, .4)], sharp=50)
        x = p.v[:, 0]; k = smooth(.115, .137, x); p.v[:, 2] -= .0022 * k * np.cos(p.v[:, 1] / .0155 * np.pi * 3) * .6
        if s < 0: p.rot('X', 180)
    lathe([(0, -.012), (.0024, -.012), (.0024, .012), (0, .012)], 'steel_polished', 20).rot('X', 90).move(-.130, 0, 0)
    for s in (1, -1): rivet((-.130, s * .0105, 0), (0, s, 0), .0042)
    a = np.linspace(-.9, .9, 14); sweep([(-.133 - .017 * math.cos(t * 1.4), .0085 * math.sin(t * 1.7), 0) for t in a], .0013, 'steel_mirror', 40)
    for p in PARTS: p.rot('X', 90)
    return dict(size=2048)

@model('Box grater', 'grater box cheese steel utensil')
def box_grater():
    H = .20; a, b = .047, .034; k = .66
    def wall(w0, w1, d0, d1, kind, rotz):
        """One tapered side with real holes and raised teeth."""
        w = (w0 + w1); holes = []; teeth = []
        for r in range(40):
            pitch, hr = {'big': (.0145, .0042), 'small': (.0082, .0020), 'slice': (.034, 0), 'zest': (.0072, .0014)}[kind]; y = .030 + r * pitch * .87
            if y > .168: break
            hw = (w0 + (w1 - w0) * y / H) - .007
            if kind == 'slice': holes.append(fillet([(-hw + .003, y), (hw - .003, y), (hw - .003, y + .0055), (-hw + .003, y + .0055)], 1, True)); teeth.append((0, y, hw - .003)); continue
            n = int(hw * 2 / pitch); 
            for i in range(n + (r % 2 == 0)):
                x = (i - (n - (r % 2 == 1)) / 2) * pitch
                if abs(x) > hw - hr: continue
                t = np.linspace(0, 2 * np.pi, 14 if hr > .003 else 9, endpoint=False); holes.append(np.stack([x + hr * np.cos(t), y + hr * .72 * np.sin(t)], 1)); teeth.append((x, y, hr))
        o = [(-w0, .012), (w0, .012), (w1, H - .010), (-w1, H - .010)]; tilt = math.degrees(math.atan2(d0 - d1, H))
        ps = [plate(o, .0011, 'steel_flat', .0002, 1, holes, sharp=30)]
        for x, y, hr in teeth:
            if kind == 'slice': q = strap([(x - hr, y - .0008, .0014), (x + hr, y - .0008, .0014)], .0062, .0008, 'steel_flat', 6, up=(0, 0, 1)); q.rot('X', -18, (x, y, 0)); ps.append(q); continue
            t = np.linspace(np.pi, 2 * np.pi, 8); arc = np.stack([hr * np.cos(t), hr * .72 * np.sin(t)], 1); lift = np.sin(t - np.pi) * hr * .62
            V = np.vstack([np.c_[x + arc[:, 0], y + arc[:, 1], np.full(8, .0002)], np.c_[x + arc[:, 0] * .85, y + arc[:, 1] * .15 - hr * .05, .0005 + lift], np.c_[x + arc[:, 0] * .8, y + arc[:, 1] * .1 + hr * .06, .0001 + lift]])
            F = grid_faces(8, 3, False); ps.append(Part(V, F + [f[::-1] for f in F], 'steel_flat', sharp=40))
        for p in ps: p.rot('X', 90).rot('X', -tilt if False else 0); p.v[:, 1] = p.v[:, 1] - d0 + (d0 - d1) * p.v[:, 2] / H; p.rot('Z', rotz)
    wall(a, a * k, b, b * k, 'big', 0); wall(a, a * k, b, b * k, 'small', 180); wall(b, b * k, a, a * k, 'slice', 90); wall(b, b * k, a, a * k, 'zest', -90)
    for sx in (1, -1):
        for sy in (1, -1): sweep([(sx * a, sy * b, .010), (sx * a * (1 + k) / 2, sy * b * (1 + k) / 2, H / 2), (sx * a * k, sy * b * k, H - .008)], .0016, 'steel_flat', 12)
    def loop(w, d, r, z, h, mat):
        o = subdivide(rrect(w, d, r, 6), .006, True); th = .0032; prof = [(0, 0), (th, .0006), (th, h - .0006), (0, h), (-th * .7, h - .0006), (-th * .7, .0006)]
        c = o / np.linalg.norm(o, axis=1)[:, None]; V = np.vstack([np.c_[o + c * a_, np.full(len(o), z + b_)] for a_, b_ in prof]); Part(V, grid_faces(len(o), len(prof), True, True), mat, sharp=50)
    loop(2 * a + .001, 2 * b + .001, .004, 0, .015, 'black_plastic'); loop(2 * a * k + .003, 2 * b * k + .003, .004, H - .014, .010, 'black_plastic')
    box(2 * a * k + .004, 2 * b * k + .004, .006, 'black_plastic', .002, sub=.008).move(z=H - .002)
    sweep([(-.022, 0, H), (-.024, 0, H + .022), (-.012, 0, H + .033), (.012, 0, H + .033), (.024, 0, H + .022), (.022, 0, H)], ellipse(.019, .010, 18), 'black_plastic', 50, up=(0, 1, 0)); return dict(size=2048)

@model('Rolling pin', 'rolling pin baking wood utensil')
def rolling_pin():
    a = lathe(ring([(0, -.125), (.024, -.125, .003), (.0265, -.122, .003), (.0265, .122, .003), (.024, .125, .003), (0, .125)], .008), 'maple', 96); a.rot('Y', 90).relocal()
    for s in (1, -1):
        h = lathe(ring([(0, 0), (.0062, 0), (.0062, .004), (.0095, .005, .002), (.0088, .012, .004), (.0135, .045, .02), (.0128, .075, .02), (.0085, .090, .006), (0, .0915)], .004), 'maple', 48); h.rot('Y', 90).relocal().move(.1255)
        if s < 0: h.rot('Z', 180)
    return dict(size=2048)

@material
def board_wood(n):
    p = n.lc; x, y, z = n.xyz(p); strip = n.attr('strip'); q = n.vec(x + strip * 3.7, y + strip * .9, z + strip * .37)
    fib = n.noise(1300, 4, .65, at=n.stretch(q, .022, 1, 1)); wob = n.noise(7, 3, at=n.stretch(q, .4, 1, 1)); band = ((y * 1.0 + wob * .022 + strip) * 620.0).sin() * .5 + .5
    t = band * .35 + (fib - .5) * .7 + (strip * 9.7).sin() * .28 + .42; c = n.ramp(t, (.05, '#d3a673'), (.5, '#a8713f'), (.95, '#6d4122'))
    top = n.attr('top'); a = n.noise(260, 1.5, .5, .4, at=n.stretch(p, .06, 1, 1), w=2.0); b = n.noise(230, 1.5, .5, .4, at=n.stretch(p, 1, .09, 1), w=8.0); cut = ((1 - (a - .5).abs().step(0.0, .012)) * n.noise(16, 3).step(.45, .65) + (1 - (b - .5).abs().step(0.0, .012)) * n.noise(16, 3, w=6.0).step(.42, .62)).clamp() * top
    c = n.mix(c, '#e0bd90', cut * .45); c = n.tint(c, 1 - grime(n, .006) * .35)
    return dict(color=c, rough=.50 + (fib - .5) * .2 + cut * .15, height=fib * .00008 - cut * .00016)

@model('Wooden chopping board', 'chopping board cutting wood kitchen')
def chopping_board():
    W, D, T = .38, .25, .024; n = 7
    p = plate(rrect(W, D, .016, 8), T, 'board_wood', .003, 5, sub=.0048)
    v = p.v; e = np.maximum(np.abs(v[:, 0]) - (W / 2 - .020), np.abs(v[:, 1]) - (D / 2 - .020)); up = v[:, 2] > T / 2 - .0005
    v[:, 2] -= up * .0032 * np.exp(-(e / .0033) ** 2); p.set('top', up); w = D / n
    # strips are resolved per vertex row, so shift each glued strip by its index
    p.set('strip', np.floor((v[:, 1] + D / 2) / w) * .137)
    return dict(size=2048)

@model('Pepper mill', 'pepper mill grinder spice wood')
def pepper_mill():
    a = lathe(ring([(0, 0), (.027, 0, .002), (.0285, .006, .003), (.0255, .020, .006), (.0195, .070, .04), (.0225, .112, .01), (.0235, .118, .002), (.021, .1225, .001), (0, .1225)], .004), 'walnut', 88); a.rot('Y', 90).relocal().rot('Y', -90)
    b = lathe(ring([(0, .1235), (.021, .1235, .001), (.0238, .128, .003), (.0165, .140, .006), (.0215, .158, .014), (.0175, .176, .010), (.008, .1815, .004), (0, .182)], .004), 'walnut', 88, node='top'); b.rot('Y', 90).relocal().rot('Y', -90)
    lathe([(0, .122), (.0195, .122), (.0195, .124), (0, .124)], 'steel_polished', 64); lathe(ring([(0, .181), (.0062, .181, .0006), (.0066, .1845, .001), (.0055, .191, .003), (0, .1925)], .002), 'steel_polished', 36, node='top')
    return dict(size=1024, pivots={'top': (0, 0, .123)})

@model('Stainless colander', 'colander strainer drain steel')
def colander():
    R, H = .115, .092; seg = 288
    prof = ring([(0, 0), (.055, 0, .02), (.090, .024, .05), (R, H - .004, .02)], .0035, 8)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]
    p = lathe(np.vstack([prof, [(R + .009, H - .002), (R + .010, H), (R + .008, H + .001), (R, H - .0015)], [(max(r - .0010, 0), z + .0010) for r, z in prof[::-1]]]), 'steel_perforated', 144); 
    r = np.hypot(p.v[:, 0], p.v[:, 1]); a = np.arctan2(p.v[:, 1], p.v[:, 0])
    for s in (1, -1): loop_h(R + .005, H - .002, .040, .026, s)
    lathe(ring([(.050, .0035), (.052, -.010, .001), (.0535, -.0105, .0004), (.0545, -.010, .0004), (.0525, .0045)], .004), 'steel_flat', 96); return dict(size=2048)

def loop_h(R, z, w, out, s):
    p = sweep([(R - .003, -w, z), (R + out * .6, -w * .93, z + .002), (R + out, -w * .55, z + .003), (R + out, w * .55, z + .003), (R + out * .6, w * .93, z + .002), (R - .003, w, z)], .0036, 'steel_polished', 54)
    if s < 0: p.rot('Z', 180)

@material
def steel_perforated(n):
    x, y, z = n.xyz(n.lc); th = n.math('ARCTAN2', y, x); r = (x * x + y * y) ** .5
    k = 0.0
    # rings of holes, painted dark and recessed
    s = r + z * .62; row = s / .0095; f = (n.math('FRACT', row) - .5) * .0095; ri = n.math('FLOOR', row); cnt = n.math('ROUND', ri * .0095 * 6.283 * .78 / .0098).max(1.0)
    ang = n.math('FRACT', th / 6.28318 * cnt + n.math('FLOOR', ri * .5) * .0 + (ri * .5 - n.math('FLOOR', ri * .5))) - .5; dx = ang * 6.28318 * r / cnt
    d = (dx * dx + f * f) ** .5; zone = (r.step(.012, .013)) * (1 - z.step(.074, .0745)); h = (1 - d.step(.0021, .0025)) * zone; lip = (1 - d.step(.0025, .0034)) * zone
    g = turned(n)
    return dict(color=n.mix('#cfccc7', '#0b0b0b', h), rough=.2 + (g - .5) * .14 + h * .6, metal=1.0 - h, height=lip * -.0003 - h * .0009 + g * .000005)

@model('Mixing bowl', 'mixing bowl ceramic baking prep')
def mixing_bowl():
    p = lathe(ring([(0, .004), (.052, .004, .001), (.054, 0, .001), (.060, 0, .001), (.062, .006, .004), (.118, .085, .10), (.128, .118, .01), (.1335, .121, .002), (.1335, .131, .003), (.1275, .133, .003), (.123, .121, .01), (.108, .078, .09), (.055, .0125, .04), (0, .009)], .005, 8), 'stoneware_white', 176); p.set('rim', (p.v[:, 2] > .1325) * .6); return dict(size=2048)
