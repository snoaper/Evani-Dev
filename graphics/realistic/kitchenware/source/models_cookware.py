"""Pots, pans and ovenware."""
from surfaces import *

def pot_body(R, H, mat, th=.0016, base=.012, lip=.003, seg=144):
    """Straight-sided pot with a softly rounded base and a rolled lip."""
    return lathe(ring([(0, 0), (R - base * .7, 0, .002), (R, .004, base * .9), (R, H - .004, .002), (R + lip, H, .001), (R + lip - .0008, H + .0011, .0006), (R - th, H - .003, .004), (R - th, .006, base), (0, .0052)]), mat, seg)

def loop_handle(R, z, w, out, mat, side=1, d=.009, drop=.0, node='body', th=.6):
    x = R - .001; pts = [(x, -w, z), (x + out * .55, -w * .96, z + drop * .5), (x + out, -w * .6, z + drop), (x + out * 1.05, 0, z + drop), (x + out, w * .6, z + drop), (x + out * .55, w * .96, z + drop * .5), (x, w, z)]
    p = sweep(pts, ellipse(d, d * th, 18), mat, 56, [1.5, 1.05, 1, 1, 1, 1.05, 1.5], node=node)
    if side < 0: p.rot('Z', 180)
    return p

@model('Stainless saucepan with glass lid', 'saucepan pot pan steel lid glass cookware')
def steel_saucepan():
    R, H = .09, .098
    p = pot_body(R, H, 'steel_brushed'); p.set('heat', (1 - smooth(.004, .02, p.v[:, 2])) * .8)
    L = fillet([(0, -.0165, 0), (.03, -.0125, .02), (.15, -.0095, .06), (.182, -.0125, .012), (.182, .0125, .012), (.15, .0095, .06), (.03, .0125, .02), (0, .0165, 0)], 10)
    a = np.linspace(0, 2 * np.pi, 24, endpoint=False); h = plate(L, .0042, 'steel_flat', .0016, 4, [np.stack([.170 + .006 * np.cos(a), .0042 * np.sin(a)], 1)], sub=.005)
    h.warp(lambda v: v + np.stack([0 * v[:, 0], 0 * v[:, 0], .030 * smooth(.0, .13, v[:, 0]) - .06 * v[:, 1] ** 2 / .012 * (1 - smooth(0, .03, v[:, 0]))], 1)).move(R + .004, 0, .064)
    t = plate(rrect(.034, .040, .009, 6), .003, 'steel_flat', .001, 3, sub=.004); t.rot('Y', 90).warp(lambda v: v - np.stack([(v[:, 1] ** 2) / (2 * R), 0 * v[:, 0], 0 * v[:, 0]], 1)).move(R + .0012, 0, .066)
    for y, z in ((-.010, .076), (.010, .076), (0, .056)): rivet((R + .0024 - y * y / (2 * R), y, z), (1, y / R, 0), .0032)
    # lid: glass dome in a steel rim
    z = H + .001; rr = R + .001
    dome = [(r, z + .004 + .021 * (1 - (r / rr) ** 2)) for r in np.linspace(rr - .003, .004, 22)]
    lathe(np.vstack([dome, [(x, y - .0035) for x, y in dome[::-1]], dome[:1]]), 'clear_glass', 112, node='lid')
    lathe(ring([(rr - .0045, z + .001), (rr + .0018, z - .0002, .0012), (rr + .003, z + .0045, .001), (rr - .0045, z + .0078, .0008), (rr - .005, z + .001)]), 'steel_polished', 128, node='lid')
    k = z + .0245; lathe(ring([(0, k - .001), (.0125, k - .001, .0008), (.0125, k + .0015, .0008), (.0065, k + .003, .002), (.0062, k + .011, .004), (.0165, k + .016, .003), (.0175, k + .021, .0025), (.010, k + .0245, .006), (0, k + .025)], .003), 'black_plastic', 64, node='lid')
    lathe([(0, k - .0062), (.009, k - .0062), (.009, k - .0045), (0, k - .0045)][::1], 'steel_polished', 32, node='lid')
    a = math.radians(-60); rivet((.055 * math.cos(a), .055 * math.sin(a), z + .004 + .021 * (1 - (.055 / rr) ** 2) - .0004), (.35 * math.cos(a), .35 * math.sin(a), 1), .004, node='lid')
    return dict(size=2048, pivots={'lid': (0, 0, H)})

@model('Stainless stockpot', 'stockpot pot steel lid soup cookware')
def stockpot():
    R, H = .13, .19
    p = pot_body(R, H, 'steel_brushed', .0018, .014, .0035, 168); p.set('heat', 1 - smooth(.004, .03, p.v[:, 2]))
    for s in (1, -1):
        loop_handle(R, H - .038, .043, .040, 'steel_polished', s, .0105, .006)
        for y in (-.043, .043):
            q = plate(rrect(.026, .022, .008, 6), .0026, 'steel_flat', .001, 3); q.rot('Y', 90).move(math.sqrt(R * R - y * y) + .0006, 0, H - .038); q.rot('Z', 0)
            a = math.degrees(math.asin(y / R)); q.v = q.v - (q.v.mean(0)) ; q.rot('Z', a).move(R * math.cos(math.radians(a)) + .0008 * math.cos(math.radians(a)), y, H - .038)
            if s < 0: q.rot('Z', 180)
    z = H + .001; rr = R + .004
    out = [(rr, z, .0008), (rr + .0005, z + .003, .001), (rr - .008, z + .0045, .003), (rr - .014, z + .012, .008), (.05, z + .021, .05), (0, z + .023)]
    inn = [(0, z + .0215), (.05, z + .0195, .05), (rr - .0145, z + .0105, .008), (rr - .0085, z + .0005, .002), (rr, z)]
    lathe(ring(out + inn), 'steel_brushed', 168, node='lid')
    pts = [(-.034, 0, z + .0215), (-.031, 0, z + .040), (-.016, 0, z + .051), (.016, 0, z + .051), (.031, 0, z + .040), (.034, 0, z + .0215)]
    sweep(pts, ellipse(.011, .0065, 18), 'steel_polished', 48, [1.5, 1.05, 1, 1, 1.05, 1.5], up=(0, 1, 0), node='lid')
    return dict(size=2048, pivots={'lid': (0, 0, H)})

@material
def enamel_red(n):
    h = n.attr('shade'); big = n.noise(14, 4)
    c = n.ramp(h + (big - .5) * .25, (.05, '#4d0906'), (.45, '#8f160d'), (.95, '#b3301a'))
    chip = (n.edge(.0018).clamp() * n.noise(60, 5, .7).step(.6, .66)); c = n.mix(c, '#241b18', chip)
    return dict(color=c, rough=.09 + n.noise(60, 4).step(.5, .75) * .06 + chip * .5, height=n.noise(90, 3) * .00018 - chip * .0002)

@material
def enamel_cream(n):
    st = n.attr('stain'); m = n.noise(22, 6, .7, 1.0)
    c = n.mix('#e2d8c2', '#d8ccb2', n.noise(20, 3)); c = n.mix(c, '#a57c4c', st * m.step(.42, .8) * .7); c = n.mix(c, '#6b4a2e', scuffs(n) * .2 * st)
    return dict(color=c, rough=.14 + st * m * .22, height=n.noise(80, 3) * .00012)

@model('Enamelled Dutch oven', 'dutch oven casserole enamel cast iron red cookware')
def dutch_oven():
    R, H = .122, .108
    p = lathe(ring([(0, .002), (.088, .002), (.090, 0, .0008), (.096, 0, .001), (.100, .003, .003), (R - .004, .022, .03), (R + .001, H - .004, .001), (R + .001, H, .001), (R - .0045, H, .001)]), 'enamel_red', 160); p.set('shade', .25 + .55 * smooth(.0, .09, p.v[:, 2]))
    q = lathe(ring([(R - .0045, H, 0), (R - .0055, H - .004, .001), (R - .009, .024, .03), (.09, .0065, .012), (0, .0058)]), 'enamel_cream', 160); q.set('stain', 1 - smooth(.01, .06, q.v[:, 2]))
    lathe(ring([(R - .0038, H - .0003), (R - .0025, H + .0016, .0008), (R - .0002, H + .0004, .0005), (R + .0006, H - .001)], .003), 'cast_iron_raw', 160)
    for s in (1, -1):
        a = loop_handle(R - .003, H - .020, .042, .030, 'enamel_red', s, .013, .004, th=.9); a.set('shade', .7)
    z = H + .0016
    d = [(R + .0015, z, .001), (R + .0025, z + .0035, .0015), (R - .006, z + .009, .006), (.085, z + .0215, .05), (.03, z + .029, .05), (0, z + .030)]
    e = [(0, z + .025), (.085, z + .017, .05), (R - .009, z + .004, .006), (R - .006, z, .001), (R + .0015, z)]
    l = lathe(ring(d + e), 'enamel_red', 160, node='lid'); rr = np.hypot(l.v[:, 0], l.v[:, 1]); l.set('shade', .85 - .5 * smooth(.09, .122, rr))
    for r0 in (.052, .078, .101):   # shallow cast rings
        l.v[:, 2] += .0011 * np.exp(-((np.hypot(l.v[:, 0], l.v[:, 1]) - r0) / .0022) ** 2) * (l.v[:, 2] > z + .008)
    k = z + .0295; lathe(ring([(.0125, k - .001), (.0115, k + .002, .001), (.0085, k + .006, .004), (.009, k + .012, .004), (.0215, k + .017, .003), (.0225, k + .021, .002), (.0145, k + .0255, .006), (0, k + .0265)], .003), 'steel_polished', 72, node='lid')
    return dict(size=2048, pivots={'lid': (0, 0, H)})

@material
def cast_iron_raw(n):
    g = n.noise(900, 4, .65)
    return dict(color=n.mix('#141211', '#2b2724', n.noise(60, 4)), rough=.62 + (g - .5) * .3, metal=.3, height=g * .0003)

@material
def hole_dark(n): return dict(color='#030303', rough=1.0)

@model('Non-stick frying pan', 'frying pan nonstick cookware')
def nonstick_frying_pan():
    R = .14
    lathe(ring([(.112, .0008), (.116, .003, .004), (R + .001, .044, .018), (R + .0012, .0455, .0005), (R - .0008, .0462, .0005)]), 'enamel_graphite', 160)
    lathe(ring([(0, 0), (.110, 0, .001), (.112, .0008)]), 'steel_brushed', 160).set('heat', .75)
    lathe(ring([(R - .0008, .0462, 0), (R - .0022, .0440, .001), (.112, .0065, .018), (0, .0050)]), 'nonstick', 160)
    sec = ellipse(.022, .015, 24)
    sweep([(R + .028, 0, .036), (R + .07, 0, .049), (R + .13, 0, .060), (R + .195, 0, .063)], sec, 'black_plastic', 64, [(.72, .8), (.9, 1), (1.05, 1.08), (1, 1), (1.12, 1.05), (1.18, .95), (.9, .6)])
    strap([(R - .012, 0, .029), (R + .006, 0, .032), (R + .034, 0, .0385)], .021, .010, 'steel_flat', 28, [(1.5, .55), (1.1, .9), (.85, 1.1)])
    lathe([(.0062, -.0083), (.0072, -.0079), (.0072, .0079), (.0062, .0083), (.0050, .0076), (.0050, -.0076), (.0062, -.0083)], 'steel_polished', 32).move(R + .176, 0, .0628)
    lathe([(0, -.0072), (.0052, -.0072), (.0052, .0072), (0, .0072)], 'hole_dark', 24).move(R + .176, 0, .0628)
    for y in (-.012, .012): rivet((R - .0165, y, .030), (-1, 0, .8), .0042, 'steel_flat')
    return dict(size=2048)

@material
def enamel_graphite(n):
    return dict(color=n.mix('#24272b', '#31353a', n.noise(16, 3)), rough=.30 + n.noise(50, 4) * .12, metal=.15, height=n.noise(1200, 2) * .00003)

@material
def carbon_steel(n):
    h = n.attr('heat'); m = n.noise(15, 6, .65, 1.2); f = n.noise(90, 5, .7); ham = n.voro(58, 'SMOOTH_F1')
    t = h * 1.0 + (m - .5) * 1.1 + (f - .5) * .3
    c = n.ramp(t, (.1, '#8f8a84'), (.32, '#7d5b34'), (.46, '#4d2f22'), (.6, '#30313c'), (.85, '#121110'))
    return dict(color=c, rough=.30 + t.clamp() * .22 + (f - .5) * .2, metal=n.ramp(t, (.35, '#ffffff'), (1, '#606060')), height=ham * .0011 + f * .00005 - scuffs(n) * .00003)

@model('Carbon-steel wok', 'wok pan carbon steel stir fry cookware')
def carbon_steel_wok():
    R, D = .165, .095
    a = np.linspace(.0, 1.0, 40); r = R * a; z = D * (.62 * a ** 2 + .38 * a ** 4); z = np.maximum(z, 0) + .0
    flat = .0; o = np.stack([r, z], 1); i = np.stack([r[::-1] - .0004, z[::-1] + .0017], 1)
    o[-1] = (R + .0012, D - .0012); lip = np.array([(R + .0022, D), (R + .0018, D + .0016), (R + .0002, D + .0020)])
    p = lathe(np.vstack([o, lip, i[1:-1], [(0, .0017)]]), 'carbon_steel', 176); rr = np.hypot(p.v[:, 0], p.v[:, 1]); p.set('heat', 1.0 - .78 * smooth(.05, .165, rr))
    p.v[:, 2] = np.maximum(p.v[:, 2], .0016 * 0 + .004 * (1 - smooth(.03, .05, rr)) + p.v[:, 2] * smooth(.03, .05, rr)) if False else p.v[:, 2]
    h = sweep([(R + .018, 0, D - .012), (R + .06, 0, D + .008), (R + .12, 0, D + .032), (R + .19, 0, D + .055)], ellipse(.029, .024, 26), 'beech', 72, [(.62, .68), (.82, .88), (.95, 1), (1, 1), (1.02, 1.04), (.98, 1), (.6, .62)])
    sweep([(R - .010, 0, D - .022), (R + .008, 0, D - .017), (R + .05, 0, D + .003)], ellipse(.021, .017, 22), 'steel_flat', 30, [(1.55, .35), (1.05, .95), (1.15, 1.2)])
    for y in (-.010, .010): rivet((R - .0135, y, D - .0195), (-.8, 0, .8), .0038, 'steel_flat')
    loop_handle(R - .001, D - .012, .032, .032, 'steel_flat', -1, .008, .012, th=1)
    return dict(size=2048)

@model('Copper saucepan', 'copper saucepan pot brass handle cookware')
def copper_saucepan():
    R, H = .08, .088
    lathe(ring([(0, 0), (R - .008, 0, .003), (R, .008, .007), (R, H - .004, .003), (R + .004, H, .001), (R + .0034, H + .0015, .0007), (R - .0015, H - .0015, .003)]), 'copper', 144)
    q = lathe(ring([(R - .0015, H - .0015), (R - .0022, H - .006, .002), (R - .0022, .009, .009), (0, .0035)]), 'steel_brushed', 144); q.set('heat', .3)
    L = fillet([(0, -.0115, 0), (.012, -.0100, .012), (.03, -.0080, .02), (.12, -.0075, .05), (.165, -.012, .02), (.178, -.004, .01), (.178, .004, .01), (.165, .012, .02), (.12, .0075, .05), (.03, .0080, .02), (.012, .0100, .012), (0, .0115, 0)], 9)
    a = np.linspace(0, 2 * np.pi, 24, endpoint=False); h = plate(L, .0052, 'brass', .002, 4, [np.stack([.163 + .0055 * np.cos(a), .0055 * np.sin(a)], 1)], sub=.004)
    h.warp(lambda v: np.c_[v[:, 0], v[:, 1], v[:, 2] + .030 * smooth(.012, .15, v[:, 0]) - .004 * (1 - smooth(.0, .02, v[:, 0]))]).move(R + .0035, 0, .066)
    # cast bracket curved to the wall, carrying the handle on three copper rivets
    q = plate(fillet([(-.024, -.012, .009), (0, -.023, .012), (.024, -.012, .009), (.027, .008, .008), (-.027, .008, .008)], 8), .0042, 'brass', .0014, 4, sub=.003); v = q.v.copy(); a = v[:, 0] / R; rr = R + .0022 + v[:, 2]; q.v = np.c_[rr * np.cos(a), rr * np.sin(a), v[:, 1] + .067]
    sweep([(R + .003, 0, .0605), (R + .010, 0, .0615), (R + .024, 0, .0655)], ellipse(.030, .010, 24), 'brass', 24, [(1.15, 1.7), (.85, 1.1), (.45, .5)])
    for y, z in ((-.0165, .0665), (.0165, .0665), (0, .0505)): a = y / R; rivet(((R + .0042) * math.cos(a), (R + .0042) * math.sin(a), z), (math.cos(a), math.sin(a), 0), .0038, 'copper', h=.6)
    return dict(size=2048)

@material
def tin_baked(n):
    d = grime(n, .02); m = n.noise(18, 6, .7, 1.0); f = n.noise(120, 5, .7); s = n.attr('stain')
    c = n.mix('#8f8b85', '#6f6b66', n.noise(12, 4)); c = n.mix(c, '#3b2616', (d * .8 + s * .5) * m.step(.40, .72)); drip = n.voro(38); c = n.mix(c, '#5a3a1f', (1 - drip.step(.12, .3)) * m.step(.5, .6) * s * .7)
    sc = scuffs(n, 70, .010); c = n.mix(c, '#b5b1ab', sc * .6)
    return dict(color=c, rough=.42 + d * .2 + (f - .5) * .3 - sc * .1, metal=.85, height=f * .00004 - sc * .00003)

def tray(w, d, h, slope, mat, th=.0009, rim=.004, r=.022, floor=.0):
    """Pressed sheet tray: rows of rounded rectangles from floor to rolled rim and back."""
    def loop(gw, gd, z, rr, n=14): 
        o = fillet([(-gw / 2, -gd / 2, rr), (gw / 2, -gd / 2, rr), (gw / 2, gd / 2, rr), (-gw / 2, gd / 2, rr)], n, True); return o, z
    prof = [(-.94, 0), (-.5, 0), (-.012, 0), (-.004, .0008), (-.0005, .004)] ; rows = []
    base = [(-min(w, d) * k, 0.0) for k in (.40, .30, .20, .10, .045)] + [(-.010, 0), (-.004, .0011), (-.0008, .0038)]
    wall = [(slope * t, .0038 + (h - .0038) * t) for t in (.25, .5, .75, .97)]
    a = np.linspace(-np.pi / 2, np.pi * .95, 9); roll = [(slope + rim / 2 + rim / 2 * math.cos(t) , h - 0 + rim / 2 * math.sin(t)) for t in a[::1]]
    path = base + wall + [(slope + rim * .9, h - .0012), (slope + rim, h + .0006), (slope + rim * .6, h + .0019), (slope + .0004, h + .0012)] + [(x - th, z + th * .6) for x, z in wall[::-1]] + [(x - th * .4, z + th) for x, z in base[::-1]]
    V = []; m = None
    for off, z in path:
        g = r + off; o, _ = loop(w + 2 * off, d + 2 * off, z, max(g, .001) if off > -r * .7 else max(r * .3 , .002)); s = subdivide(o, 9, True); V.append(np.c_[s, np.full(len(s), z)]); m = len(s)
    def side(poly, k=10):   # points along the straight runs
        return poly
    F = grid_faces(m, len(V)); F.append(tuple(range(m))[::-1]); F.append(tuple(range((len(V) - 1) * m, len(V) * m)))
    return Part(np.vstack(V), F, mat)

@model('Roasting tin', 'roasting tin pan oven tray cookware')
def roasting_tin():
    p = tray(.33, .235, .058, .014, 'tin_baked', .0012, .006, .034); p.set('stain', 1 - smooth(.0, .05, p.v[:, 2]) * .7)
    for s in (1, -1):
        h = sweep([(.176, -.052, .055), (.186, -.050, .072), (.189, -.036, .080), (.189, .036, .080), (.186, .050, .072), (.176, .052, .055)], .0036, 'steel_flat', 60)
        if s < 0: h.rot('Z', 180)
        for y in (-.052, .052):
            c = box(.0022, .020, .024, 'steel_flat', .0007).move(.1785, y, .046)
            if s < 0: c.rot('Z', 180)
    return dict(size=2048)

@model('Baking sheet', 'baking sheet tray oven cookie cookware')
def baking_sheet():
    p = tray(.40, .275, .018, .007, 'tin_baked', .0009, .0045, .020); p.set('stain', .75 - .4 * smooth(.0, .02, p.v[:, 2])); return dict(size=2048)

@material
def cast_aluminium(n):
    g = n.noise(1300, 3); d = grime(n, .006); m = n.noise(20, 5, .65)
    c = n.mix('#c4c3c1', '#9d9b98', m.step(.3, .75)); c = n.mix(c, '#4b3a2b', d * .55); ht = n.attr('heat'); c = n.mix(c, '#6d5137', ht * m.step(.3, .7) * .7)
    return dict(color=c, rough=.30 + (g - .5) * .12 + d * .25 + m.step(.5, .8) * .1, metal=1.0, height=g * .00003 - scuffs(n) * .00003)

@model('Moka coffee pot', 'moka pot coffee espresso maker stovetop')
def moka_pot():
    def octa(p, k=8, lo=.6):
        def w(v):
            a = np.arctan2(v[:, 1], v[:, 0]) + np.pi / k; s = 2 * np.pi / k; b = (a % s) - s / 2; f = np.cos(s / 2) / np.cos(b) / ((1 + np.cos(s / 2)) / 2)
            v[:, :2] *= f[:, None]; return v
        p.warp(w); p.sharp = 22; return p
    b = octa(lathe(ring([(0, .0006), (.041, 0, .002), (.0455, .003, .003), (.0365, .060, .004), (.037, .066, .002), (.0, .066)], .005), 'cast_aluminium', 128)); b.set('heat', (1 - smooth(.0, .03, b.v[:, 2])))
    lathe(ring([(.030, .064), (.0385, .065, .001), (.0392, .0695, .001), (.0385, .0745, .001), (.030, .0755)], .003), 'cast_aluminium', 96)
    t = octa(lathe(ring([(.030, .074), (.035, .075, .002), (.0345, .082, .005), (.0445, .148, .002), (.0432, .1485, .0006), (.034, .086, .004), (0, .084)], .005), 'cast_aluminium', 128))
    def spout(v):
        a = np.arctan2(v[:, 1], v[:, 0]); k = np.exp(-(np.abs(np.abs(a) - np.pi) / .30) ** 2) * smooth(.100, .150, v[:, 2]) * (np.hypot(v[:, 0], v[:, 1]) > .03); v[:, 0] -= .017 * k; v[:, 2] += .004 * k; return v
    t.warp(spout)
    lathe(ring([(0, .082), (.007, .083), (.0045, .120, .002), (.004, .132, .001), (0, .133)], .004), 'cast_aluminium', 32)
    z = .1492; l = octa(lathe(ring([(0, z), (.0435, z, .0006), (.045, z + .0015, .001), (.040, z + .005, .004), (.008, z + .015, .006), (0, z + .0155)], .004), 'cast_aluminium', 128, node='lid')); l.warp(lambda v: spout(v))
    lathe(ring([(.0055, z + .0135), (.0052, z + .018, .002), (.0085, z + .022, .002), (.0095, z + .033, .004), (.005, z + .037, .003), (0, z + .0375)], .002), 'black_plastic', 40, node='lid')
    sweep([(.042, 0, .143), (.058, 0, .1445), (.069, 0, .137), (.0705, 0, .110), (.0665, 0, .083)], rrect(.015, .0098, .004, 5), 'black_plastic', 60, [(.8, .9), (.95, 1), (1, 1.1), (1.05, 1), (.95, .9), (.7, .6)], up=(1, 0, 0))
    for y in (-.006, .006): sweep([(.040, y, .1492), (.047, y, .1492)], .0025, 'cast_aluminium', 4)
    sweep([(.0455, -.008, .1505), (.0455, .008, .1505)], .0016, 'steel_flat', 6)
    p = lathe(ring([(.0052, 0), (.005, .003, .0008), (.0028, .0045, .001), (.0026, .0075, .001), (0, .008)], .001), 'brass', 24); p.rot('Y', 90).rot('Z', -67.5).move(.0385 * math.cos(math.radians(-67.5)), .0385 * math.sin(math.radians(-67.5)), .040)
    return dict(size=2048, pivots={'lid': (.0455, 0, .1505)})

@model('Stovetop kettle', 'kettle tea stovetop whistling enamel')
def stovetop_kettle():
    p = lathe(ring([(0, 0), (.098, 0, .003), (.107, .008, .008), (.104, .060, .05), (.080, .112, .045), (.046, .128, .006), (.043, .131, .001), (.041, .130, .001), (.041, .126)]), 'enamel_teal', 160); p.set('shade', .3 + .5 * smooth(0, .12, p.v[:, 2]))
    lathe(ring([(0, -.0002), (.0985, -.0002, .001), (.1005, .0025)]), 'steel_brushed', 128).set('heat', .8)
    sweep([(-.078, 0, .062), (-.108, 0, .082), (-.126, 0, .112), (-.139, 0, .128)], .015, 'enamel_teal', 56, [1.65, 1.25, .95, .82, .78]).set('shade', .7)
    c = lathe(ring([(.0105, -.004), (.0132, -.003, .001), (.0132, .010, .003), (.007, .014, .002), (.0035, .0142), (.0035, .010), (0, .010)], .002), 'steel_polished', 40); c.rot('Y', -42).move(-.141, 0, .1295)
    z = .1305; lathe(ring([(0, z), (.0435, z, .0006), (.0445, z + .002, .001), (.036, z + .008, .012), (0, z + .013)], .004), 'enamel_teal', 112, node='lid').set('shade', .85)
    lathe(ring([(.006, z + .011), (.0055, z + .018, .003), (.012, z + .0225, .003), (.0125, z + .027, .002), (.006, z + .0305, .004), (0, z + .031)], .002), 'steel_polished', 48, node='lid')
    sweep([(-.066, 0, .118), (-.076, 0, .165), (-.055, 0, .208), (0, 0, .224), (.055, 0, .208), (.076, 0, .165), (.066, 0, .118)], ellipse(.0085, .006, 16), 'steel_polished', 96, up=(0, 1, 0))
    sweep([(-.046, 0, .2145), (-.02, 0, .2235), (.02, 0, .2235), (.046, 0, .2145)], ellipse(.026, .021, 26), 'beech', 48, [.62, .92, 1, 1, .92, .62], up=(0, 0, 1))
    for s in (-1, 1):   # oval lugs lying on the shoulder, each with a rivet either side of the bail
        q = plate(ellipse(.021, .034, 40), .0030, 'steel_polished', .0012, 4, sub=.004); q.rot('Y', 41 * s).move(.0675 * s, 0, .1190)
        for y in (-.0115, .0115): rivet((.0688 * s, y, .1200), (.66 * s, 0, .75), .0030, 'steel_polished', h=.5)
    return dict(size=2048, pivots={'lid': (0, 0, z)})

@material
def enamel_teal(n):
    c = n.ramp(n.attr('shade') + (n.noise(14, 4) - .5) * .25, (.05, '#173b3b'), (.5, '#2d6462'), (1, '#4b8580'))
    chip = n.edge(.0016).clamp() * n.noise(70, 5, .7).step(.62, .68); c = n.mix(c, '#1c1715', chip)
    return dict(color=c, rough=.10 + n.noise(50, 4).step(.5, .75) * .08 + chip * .5, height=n.noise(80, 3) * .00016 - chip * .0002)
