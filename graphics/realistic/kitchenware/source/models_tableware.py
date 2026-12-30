"""Plates, cups, cutlery, glasses, bottles and jars."""
from surfaces import *
from models_utensils import blade

glass('olive_oil', '#b8a020', .9, .02, 1.47)
glass('water', '#eef6f7', .5, .01, 1.33)
glass('honey_amber', '#d98a1c', .95, .04, 1.49)

@material
def wine_red(n):
    x, y, z = n.xyz(n.lc); return dict(color=n.mix('#2c0208', '#8a0f1e', ((x * x + y * y) ** .5).step(.034, .0425) * z.step(.120, .127)), rough=.05)

@material
def jam_red(n):
    v = n.voro(130); s = (1 - n.voro(560).step(.10, .2)) * n.voro(560, out='Color').step(.6, .65); m = n.noise(60, 4, .6, 1.0)
    return dict(color=n.mix(n.ramp(m * .6 + v * .5, (.2, '#8c1212'), (.5, '#5b070c'), (.85, '#2e0308')), '#c98a4a', s * .8), rough=.18, height=m * .0004)

def gshell(out, inn, mat='clear_glass', seg=112, stem=False, **k):
    """Glass wall from an outside profile (bottom centre to lip) and an inside one (lip to bottom centre)."""
    if mat != 'clear_glass': return lathe(np.vstack([out, inn]), mat, seg, **k)
    P = np.vstack([out, inn]); top = P[:, 1].max(); n = len(P); rim = P[:, 1] > top - .0016; base = inn[:, 1].min(); low = (P[:, 1] < base * .45) & (np.arange(n) < len(out)) if not stem else (P[:, 1] < .002) & (P[:, 0] > P[:, 0].max() * .78)
    kind = np.where(rim, 1, np.where(low, 1, 0)); i = 0; last = None
    while i < n - 1:   # one ring of faces per run, welded again on export
        j = i
        while j < n - 1 and (kind[j] and kind[j + 1]) == (kind[i] and kind[i + 1]): j += 1
        last = lathe(P[i:j + 1], 'glass_edge' if kind[i] and kind[i + 1] else mat, seg, **k); i = j
    return last

@model('Porcelain dinner plate', 'plate dinner porcelain white tableware')
def dinner_plate():
    p = lathe(ring([(0, .0035), (.082, .0035, .001), (.0835, 0, .0008), (.087, 0, .0008), (.089, .0045, .003), (.112, .0135, .012), (.134, .0205, .0012), (.1352, .0224, .001), (.1335, .0232, .001), (.111, .0168, .012), (.092, .0085, .012), (0, .0078)], .006, 6), 'porcelain', 168); return dict(size=2048)

@model('Stoneware side plate', 'plate side stoneware blue handmade tableware')
def stoneware_plate():
    p = lathe(ring([(0, .004), (.055, .004, .001), (.0565, 0, .001), (.0605, 0, .001), (.063, .005, .004), (.095, .0145, .015), (.1025, .022, .002), (.1015, .0245, .0015), (.0985, .0235, .002), (.092, .0175, .014), (.065, .0095, .02), (0, .0088)], .0045, 6), 'stoneware_blue', 152)
    a = np.arctan2(p.v[:, 1], p.v[:, 0]); r = np.hypot(p.v[:, 0], p.v[:, 1]); k = smooth(.05, .1, r)
    p.v[:, :2] *= (1 + k * (.006 * np.cos(3 * a + 1) + .004 * np.cos(5 * a)))[:, None]; p.v[:, 2] += k * (.0011 * np.cos(2 * a) + .0007 * np.cos(5 * a + 2)); p.set('rim', smooth(.0995, .1015, r)); return dict(size=2048)

@model('Stoneware bowl', 'bowl cereal soup stoneware tableware')
def stoneware_bowl():
    p = lathe(ring([(0, .005), (.030, .005, .001), (.031, 0, .001), (.036, 0, .001), (.038, .006, .003), (.066, .026, .04), (.0765, .062, .02), (.0772, .0655, .0012), (.0745, .0665, .0012), (.0725, .061, .02), (.060, .028, .035), (.030, .0115, .02), (0, .0098)], .004, 8), 'stoneware_white', 144)
    a = np.arctan2(p.v[:, 1], p.v[:, 0]); p.v[:, :2] *= (1 + .005 * np.cos(2 * a + .5) * smooth(.01, .06, p.v[:, 2]))[:, None]; p.set('rim', smooth(.0635, .0655, p.v[:, 2])); return dict(size=2048)

def cup_handle(x, z0, z1, out, w, t, mat):
    m = (z0 + z1) / 2; h = z1 - z0
    return sweep([(x - .003, 0, z1 - .002), (x + out * .55, 0, z1 + h * .10), (x + out, 0, z1 - h * .18), (x + out * .93, 0, m - h * .10), (x + out * .5, 0, z0 + h * .06), (x - .003, 0, z0 - h * .04)], ellipse(w, t, 24), mat, 72, [(1.45, 1.35), (1.02, 1), (.95, 1), (.95, 1), (1, 1), (1.4, 1.35)], up=(0, 0, 1))

@model('Stoneware mug of coffee', 'mug coffee cup drink stoneware tableware')
def coffee_mug():
    p = lathe(ring([(0, .003), (.034, .003, .001), (.0355, 0, .001), (.038, 0, .0015), (.0418, .010, .007), (.0424, .090, .002), (.0418, .0945, .0014), (.0392, .0945, .0014), (.0385, .088, .002), (.0378, .012, .008), (0, .008)], .004), 'stoneware_blue', 128); p.set('rim', smooth(.0925, .0945, p.v[:, 2]))
    cup_handle(.0412, .024, .076, .031, .0135, .0085, 'stoneware_blue').set('rim', .15)
    lathe(ring([(0, .0765), (.0372, .0765), (.0384, .0778), (.0384, .0788), (.0376, .0780, .0004), (.0362, .0774), (0, .0773)], .003), 'coffee', 96); return dict(size=2048)

@material
def coffee(n):
    x, y, z = n.xyz(n.lc); r = (x * x + y * y) ** .5; f = r.step(.030, .0378); b = n.voro(900); b2 = n.voro(420); m = n.noise(80, 4, .6, 1.5)
    fo = (f * 1.1 + (m - .5) * 1.0 - .28).step(.2, .55); bub = (1 - b.step(.2, .5)) * fo
    c = n.mix('#1d0d05', n.ramp(m, (.3, '#6d3e1b'), (.7, '#a8723d')), fo); return dict(color=n.mix(c, '#4c2810', bub * .5), rough=.05 + fo * .25, height=fo * .0002 + bub * .00025 + (1 - b2.step(.1, .25)) * fo * .0004)

@model('Porcelain teacup and saucer', 'teacup saucer tea cup porcelain tableware')
def teacup_and_saucer():
    lathe(ring([(0, .003), (.030, .003, .0008), (.031, 0, .0008), (.034, 0, .0008), (.036, .004, .003), (.060, .0105, .014), (.0735, .0185, .001), (.0738, .0200, .0008), (.0725, .0200, .0008), (.058, .0128, .014), (.030, .0068, .006), (.026, .0058, .002), (0, .0056)], .004), 'porcelain_gold', 144).set('rim', 0)
    z = .0058; c = lathe(ring([(0, z + .003), (.0185, z + .003, .0006), (.0195, z, .0006), (.022, z, .0006), (.0225, z + .005, .003), (.034, z + .018, .018), (.0425, z + .052, .02), (.0455, z + .0605, .0006), (.0447, z + .0611, .0004), (.0410, z + .052, .02), (.032, z + .0195, .017), (.018, z + .0072, .006), (0, z + .0066)], .0035, 7), 'porcelain_gold', 128, node='cup')
    h = cup_handle(.0395, z + .020, z + .050, .024, .0062, .0046, 'porcelain_gold'); h.node = 'cup'
    t = lathe([(0, z + .0475), (.0392, z + .0475), (.0405, z + .0484), (.0403, z + .0487), (.039, z + .0480), (0, z + .0480)], 'tea', 96, node='cup')
    for p in PARTS: 
        r = np.hypot(p.v[:, 0], p.v[:, 1]); p.set('rim', ((p.v[:, 2] > z + .0602) & (r > .043)) * 1.0 + ((r > .0722) & (p.v[:, 2] > .0190) & (p.v[:, 2] < .0203)) * 1.0)
    return dict(size=2048, pivots={'cup': (0, 0, z)})

@material
def tea(n):
    x, y, z = n.xyz(n.lc); r = (x * x + y * y) ** .5; return dict(color=n.ramp(r.step(.012, .041), (0, '#5a1c03'), (.7, '#84330a'), (1, '#c4691f')), rough=.04)

@material
def porcelain_gold(n):
    g = n.attr('rim').step(.35, .6)
    return dict(color=n.mix(n.mix('#efece6', '#e8e4dc', n.noise(16, 3)), '#c99a45', g), rough=.09 + g * .08 + n.noise(70, 4).step(.5, .75) * .05, metal=g, height=n.noise(40, 2) * .00015)

@model('Stoneware teapot', 'teapot tea pot stoneware tableware')
def teapot():
    b = lathe(ring([(0, .003), (.040, .003, .001), (.041, 0, .001), (.046, 0, .001), (.049, .006, .004), (.076, .040, .03), (.072, .080, .03), (.042, .101, .008), (.0385, .1035, .001), (.036, .1025, .001), (.035, .098)], .004, 10), 'stoneware_white', 152); 
    b.set('rim', smooth(.1015, .103, b.v[:, 2]))
    s = sweep([(-.060, 0, .040), (-.088, 0, .050), (-.103, 0, .075), (-.119, 0, .098)], .0125, 'stoneware_white', 60, [1.85, 1.25, .82, .72, .70]); x = s.v[:, 2]
    s.set('rim', smooth(.099, .102, s.v[:, 2])); q = lathe([(0, 0), (.0066, 0), (.0066, .0006), (0, .0006)], 'hole', 24); q.rot('Y', -35).move(-.1191, 0, .0985)
    sweep([(.060, 0, .083), (.092, 0, .094), (.114, 0, .080), (.111, 0, .050), (.088, 0, .031), (.066, 0, .030)], ellipse(.016, .0105, 24), 'stoneware_white', 80, [(1.4, 1.4), (1, 1), (.95, 1), (.95, 1), (.95, 1), (1.3, 1.4)])
    z = .1025; l = lathe(ring([(0, z - .001), (.0385, z - .001, .0008), (.0405, z + .001, .001), (.030, z + .011, .012), (.008, z + .0145, .004), (.0068, z + .019, .003), (.0125, z + .026, .004), (.0095, z + .034, .005), (0, z + .0355)], .003), 'stoneware_white', 112, node='lid'); l.set('rim', (np.hypot(l.v[:, 0], l.v[:, 1]) > .0395) * .8)
    return dict(size=2048, pivots={'lid': (0, 0, z)})

@material
def hole(n): return dict(color='#0a0705', rough=.9)

def cutlery_stem(L, w0, w1, tw, end, z=0, n=60):
    """Tapered handle toward -x, slim at the neck and wide at the end, with a gentle arch."""
    x = np.linspace(0, 1, 30); w = w0 + (w1 - w0) * smooth(.15, .92, x); w = w + .0085 * np.exp(-(x / .055) ** 2); w = w * np.sqrt(np.clip(1 - np.clip((x - .93) / .07, 0, 1) ** 2, .02, 1))
    return sweep([(-L * t, 0, z + .0125 * math.sin(math.pi * min(t * 1.02, 1)) * (1 - .25 * t)) for t in np.linspace(0, 1, 9)], ellipse(1, tw, 20), 'steel_mirror', n, np.stack([w, .75 + .45 * (1 - smooth(0, .3, x)) - .75 * np.exp(-(x / .04) ** 2)], 1))

@model('Dinner fork', 'fork cutlery silverware tableware steel')
def dinner_fork():
    from scipy.interpolate import PchipInterpolator as Pc
    zc = Pc([-.145, -.10, -.06, -.030, -.008, .012, .035, .054], [.0030, .0088, .0125, .0118, .0062, .0026, .0030, .0078])
    wd = Pc([-.145, -.1435, -.139, -.125, -.09, -.05, -.030, -.020, -.008, .004, .008], [.002, .0095, .0165, .0200, .0140, .0082, .0074, .0100, .0218, .0252, .0252])
    tk = Pc([-.145, -.139, -.11, -.05, -.03, -.01, .008, .035, .054], [.0014, .0024, .0030, .0040, .0040, .0026, .0021, .0020, .0012]); W = .0126; g = .0020; t = (2 * W - 3 * g) / 4
    x = np.r_[np.linspace(-.145, -.139, 10)[:-1], np.linspace(-.139, .0065, 74)]; a = np.linspace(0, 2 * np.pi, 40, endpoint=False); c, q = np.sign(np.cos(a)) * np.abs(np.cos(a)) ** .75, np.sign(np.sin(a)) * np.abs(np.sin(a)) ** .75
    dish = lambda X, Y: 9 * Y ** 2 * smooth(-.024, -.002, X) * (1 - smooth(.012, .04, X))
    def station(X, y0, w): Y = y0 + c * w / 2; return np.c_[np.full(40, X), Y, zc(X) + q * tk(X) / 2 + dish(np.full(40, X), Y)]
    def skin(rows): return Part(np.vstack(rows), grid_faces(40, len(rows)) + [tuple(range(40))[::-1], tuple(range((len(rows) - 1) * 40, len(rows) * 40))], 'steel_mirror', sharp=60)
    skin([station(X, 0, wd(X)) for X in x])
    for i in range(4):
        y0 = -W + t / 2 + i * (t + g); L = .052 + (.0012 if i in (1, 2) else 0); xs = np.r_[np.linspace(.002, L - .006, 26), L - .006 + .006 * np.sin(np.linspace(.12, 1, 14) * np.pi / 2)]
        skin([station(X, y0, max(t * (1 + .35 * (1 - smooth(.003, .010, X))) * (1 - .22 * smooth(.01, .046, X)) * math.sqrt(max(1 - max((X - L + .006) / .006, 0) ** 2, .012)), .0003)) for X in xs])
    for p in PARTS:
        if (p.normals() * (p.v - p.v.mean(0)) * (0, 1, 1)).sum(1).mean() < 0: p.f = [f[::-1] for f in p.f]
    return dict(size=1024, smooth=True)

def small_bowl(bl, bw, dep, th, z):
    nu = 84; a = np.linspace(0, 2 * np.pi, nu, endpoint=False); rows = []; w = 1 - .16 * np.cos(a)
    R = np.r_[.03, np.linspace(.12, 1, 18)]
    for r in R: rows.append(np.c_[bl / 2 * r * np.cos(a), bw / 2 * r * np.sin(a) * (1 - .16 * np.cos(a) * r), np.full(nu, z - dep * (1 - r ** 2.1))])
    rim = rows[-1]; ins = [q * (.985, .975, 1) + (0, 0, th) for q in rows[::-1]]; ins[0] = rim * (.985, .97, 1) + (0, 0, th * .8); rows += [rim * (1.004, 1.006, 1) + (0, 0, th * .45)] + ins
    F = grid_faces(nu, len(rows)); F += [tuple(range(nu))[::-1], tuple(range((len(rows) - 1) * nu, len(rows) * nu))]
    return Part(np.vstack(rows), F, 'steel_mirror', sharp=70)

@model('Tablespoon', 'spoon tablespoon cutlery silverware tableware steel')
def tablespoon():
    p = small_bowl(.066, .043, .0088, .0013, .0088); s = cutlery_stem(.140, .0072, .0200, .0036, 0); s.move(-.0315, 0, .0098); return dict(size=1024, smooth=True)

@model('Dinner knife', 'knife table cutlery silverware tableware steel')
def dinner_knife():
    b = blade([(0, .0150), (.03, .0178), (.08, .0182), (.108, .0140), (.114, .0085)], [(0, .0045), (.03, .0006), (.08, 0), (.108, .0034), (.114, .0080)], .0021, .5, .10, 80, 14, 'steel_mirror')
    sweep([(.003, 0, .0098), (-.03, 0, .0095), (-.07, 0, .0095), (-.108, 0, .0095)], rrect(.0085, .019, .0036, 6), 'steel_mirror', 70, [(.35, .55), (.75, .62), (.9, .82), (1, .98), (1.02, 1.04), (.8, .82)]); 
    for p in PARTS: p.rot('X', 90)
    return dict(size=2048)

@model('Wine glass of red wine', 'wine glass red drink stemware tableware')
def wine_glass():
    o = ring([(0, 0), (.036, 0, .0004), (.0363, .0009, .0004), (.012, .0036, .02), (.0040, .012, .008), (.0036, .060, .03), (.0046, .084, .006), (.022, .094, .02), (.0435, .125, .03), (.040, .165, .05), (.0325, .211, .02)], .003, 10)
    i = ring([(.0322, .2114), (.0316, .211), (.0390, .165, .05), (.0424, .125, .03), (.021, .0953, .019), (0, .0905)], .003, 10); gshell(o, i, seg=112, stem=True)
    def at(z): return np.interp(z, i[::-1][:, 1], i[::-1][:, 0])
    zs = np.linspace(.0909, .128, 20); w = [(0, .0907)] + [(at(z) - .00025, z) for z in zs]; w += [(at(.128) - .0008, .1274), (at(.128) - .003, .1270), (0, .1270)]; lathe(w, 'wine_red', 96); return {}

@model('Water tumbler', 'tumbler glass water drink tableware')
def water_tumbler():
    gshell(ring([(0, .0012), (.024, .0010, .003), (.029, 0, .002), (.032, .002, .003), (.0385, .107, .002), (.0383, .108, .0008)], .003), ring([(.0372, .108, .0008), (.0368, .107), (.0308, .016, .008), (0, .0145)], .003), seg=112)
    lathe(ring([(0, .0147), (.0305, .0162, .008), (.0353, .080), (.0350, .0790, .0006), (.033, .0785), (0, .0785)], .004), 'water', 96); return {}

@material
def cork(n):
    v = n.voro(420, 'F1', out='Color'); m = n.noise(160, 5, .7); p = 1 - n.voro(230).step(.05, .16)
    c = n.ramp(v * .5 + m * .5, (.25, '#8f6740'), (.6, '#bd9566'), (.85, '#cfae80')); return dict(color=n.mix(c, '#3d2616', p * n.noise(60, 3).step(.45, .6)), rough=.85, height=m * .0004 - p * .0006)

@material
def paper_label(n):
    f = n.noise(900, 4, .7); k = n.attr('ink'); c = n.mix('#e8e0cd', '#dcd2ba', n.noise(20, 4)); c = n.tint(c, .94 + f * .12); c = n.mix(c, '#3b2a22', k.step(.4, .6) * (.8 + f * .2))
    return dict(color=c, rough=.78, height=f * .00003 + k.step(.4, .6) * .00003)

def label(R, z0, z1, deg, lines, node='body'):
    """Curved paper label with printed bars and rules, no lettering or brand."""
    nu, nv = 116, 70; a = np.radians(np.linspace(-deg / 2, deg / 2, nu)); z = np.linspace(z0, z1, nv); A, Z = np.meshgrid(a, z); P = np.stack([R * np.sin(A), -R * np.cos(A), Z], -1).reshape(-1, 3)
    p = Part(P, grid_faces(nu, nv, False), 'paper_label', node=node); u = np.abs(A / a[-1]).ravel(); v = ((Z - z0) / (z1 - z0)).ravel(); s = (A / a[-1]).ravel(); ink = np.zeros(len(u))
    fr = np.maximum(np.abs(u), np.abs(v * 2 - 1)); ink = np.maximum(ink, (fr > .86) & (fr < .89))
    for y, h, w in lines: ink = np.maximum(ink, (np.abs(v - y) < h) & (u < w))
    d = np.hypot(s * 1.0, (v - .70) * 2 * 1.0); ink = np.maximum(ink, (d < .24) & (d > .19)); ink = np.maximum(ink, (np.abs(s) < .10 * (1 - np.clip((v - .62) / .16, 0, 1))) & (v > .62) & (v < .78))
    return p.set('ink', ink)

LINES = [(.45, .030, .58), (.35, .010, .40), (.29, .010, .46), (.20, .010, .30)]

@model('Wine bottle', 'wine bottle red glass cork drink')
def wine_bottle():
    R = .0375; H = .298
    o = ring([(0, .018), (.014, .014, .01), (.028, .001, .004), (.034, 0, .003), (R, .005, .004), (R, .186, .06), (.0315, .214, .03), (.0148, .240, .05), (.0140, .285), (.0156, .2855, .0008), (.0156, H - .003, .001), (.0140, H, .001)], .005, 10)
    i = ring([(.0100, H, .001), (.0095, .240, .05), (.0282, .213, .03), (R - .003, .184, .06), (R - .003, .010, .006), (.014, .017, .01), (0, .021)], .005, 10); gshell(o, i, 'green_glass', 88)
    lathe(ring([(0, .0215), (.014, .0175, .01), (R - .0034, .0105, .006), (R - .0034, .183, .06), (.0278, .2125, .03), (.0215, .2235), (0, .2235)], .006, 8), 'wine_dark', 64)
    lathe(ring([(0, H - .034), (.0093, H - .034, .0008), (.0095, H - .0005, .001), (0, H - .0003)], .003), 'cork', 48)
    label(R + .00025, .062, .148, 150, LINES); return dict(size=2048)

@material
def wine_dark(n): return dict(color='#160308', rough=.1)

@model('Olive oil bottle', 'olive oil bottle glass cooking pantry')
def olive_oil_bottle():
    s = .0285; Q = lambda v: None
    def sq(p):
        a = np.arctan2(p.v[:, 1], p.v[:, 0]); k = 1 - smooth(.150, .185, p.v[:, 2]); e = (np.abs(np.cos(a)) ** 5 + np.abs(np.sin(a)) ** 5) ** (-1 / 5); p.v[:, :2] *= (1 + (e - 1) * k)[:, None]; return p
    o = ring([(0, .004), (.018, .003, .004), (.0265, 0, .003), (s, .004, .003), (s, .150, .02), (.0125, .186, .02), (.0118, .222), (.0140, .2225, .0008), (.0140, .230, .001), (.0125, .2315, .001)], .005, 10)
    i = ring([(.0088, .2315, .001), (.0086, .186, .02), (s - .0028, .149, .02), (s - .0028, .009, .005), (0, .009)], .005, 10); sq(gshell(o, i, seg=128))
    sq(lathe(ring([(0, .0093), (s - .0031, .0093, .005), (s - .0031, .1485, .02), (.0100, .180), (.0092, .180), (0, .180)], .006, 8), 'olive_oil', 112))
    lathe(ring([(0, .210), (.0084, .210), (.0087, .2318), (.0122, .2320, .0005), (.0125, .2425, .002), (0, .2435)], .003), 'cork', 48)
    nu = 60; X, Z = np.meshgrid(np.linspace(-.0215, .0215, nu), np.linspace(.045, .118, 90)); a = np.arctan2(-s, X); r = s * (np.abs(np.cos(a)) ** 5 + np.abs(np.sin(a)) ** 5) ** (-1 / 5)
    y = -(np.clip(s ** 5 - np.abs(X) ** 5, 0, None) ** .2) - .0003; p = Part(np.stack([X, y, Z], -1).reshape(-1, 3), grid_faces(nu, 90, False), 'paper_label'); u = np.abs(X / .0215).ravel(); v = ((Z - .045) / .073).ravel(); ink = np.zeros(len(u)); fr = np.maximum(u, np.abs(v * 2 - 1)); ink[(fr > .86) & (fr < .90)] = 1
    for yy, h, w in LINES: ink[(np.abs(v - yy) < h) & (u < w)] = 1
    q = ((X / .0215).ravel() / .22) ** 2 + ((v - .70) / .12) ** 2; ink[q < 1] = 1; p.set('ink', ink); return dict(size=1024)

def jar(R=.040, H=.128):
    o = ring([(0, .003), (.026, .002, .004), (.034, 0, .003), (R, .006, .006), (R, H - .034, .010), (.0335, H - .020, .006), (.0335, H)], .005, 7); i = ring([(.0312, H), (.0312, H - .020, .006), (R - .0026, H - .035, .010), (R - .0026, .010, .007), (0, .0085)], .005, 7); return gshell(o, i, seg=112)

def screw_lid(R, z, h, mat):
    p = lathe(ring([(R - .0008, z), (R + .0006, z, .0005), (R + .0004, z + .0025, .0008), (R - .0002, z + .003), (R - .0002, z + h - .0015, .0015), (R - .003, z + h, .001), (R - .005, z + h - .0008, .001), (0, z + h - .0008)], .0025), mat, 180, node='lid'); a = np.arctan2(p.v[:, 1], p.v[:, 0]); k = (np.hypot(p.v[:, 0], p.v[:, 1]) > R - .0006) & (p.v[:, 2] > z + .003); p.v[:, :2] *= (1 + k * .008 * np.cos(a * 60))[:, None]
    return p

metal('lid_gold', '#cfa65a', '#a9803a', .24, .1, .1, .000004)

@material
def pasta(n):
    f = n.noise(600, 3, at=n.stretch(n.lc, .05, 1, 1)); return dict(color=n.ramp(f + (n.var - .5) * .5, (.2, '#d9a748'), (.8, '#ecc877')), rough=.55, height=f * .0001)

@model('Glass jar of penne', 'jar pasta penne glass pantry storage food')
def pasta_jar():
    jar(.045, .155); screw_lid(.0355, .134, .0215, 'steel_brushed'); g = rng(5); n = 0; z = .0125
    while z < .112:
        k = 13; off = g.random() * 6
        for i in range(k):
            r = .0285 if i < 9 else .011; a = off + (i * 2 * np.pi / 9 if i < 9 else i * np.pi / 2); L = .030; ro, ri = .0042, .0030
            p = lathe([(ri, -L / 2), (ro, -L / 2), (ro, L / 2), (ri, L / 2), (ri, -L / 2)], 'pasta', 14, sharp=50); t = np.arctan2(p.v[:, 1], p.v[:, 0]); p.v[:, 2] += p.v[:, 0] * .8; p.rot('Y', 90).relocal(); p.rot('Z', g.random() * 360)
            p.rot('X', g.normal() * 13).rot('Y', g.normal() * 13); q = np.degrees(a) + 90 + g.normal() * 22; p.rot('Z', 0)
            d = (g.random() * 360) if i >= 9 else None
            v = p.v; ang = np.arctan2(v[:, 1].mean(), v[:, 0].mean()); 
            axis = v[:14].mean(0) - v[28:42].mean(0); cur = math.degrees(math.atan2(axis[1], axis[0])); p.rot('Z', (q if d is None else d) - cur); p.move(r * math.cos(a), r * math.sin(a), z + g.normal() * .0018); rr = np.hypot(p.v[:, 0], p.v[:, 1]).max()
            if rr > .0420: s = .0420 / rr; c = p.v.mean(0); p.v[:, :2] -= c[:2] * (1 - s) * 1.6
            n += 1
        z += .0078
    return dict(size=2048, pivots={'lid': (0, 0, .134)})

@model('Jar of honey', 'jar honey glass pantry food')
def honey_jar():
    jar(.036, .094); lathe(ring([(0, .0088), (.0330, .0100, .007), (.0330, .0592, .010), (.0308, .0690), (.0300, .0690), (0, .0690)], .004), 'honey_amber', 96); screw_lid(.0355, .076, .0190, 'lid_gold'); label(.0363, .016, .052, 130, LINES); return dict(size=1024, pivots={'lid': (0, 0, .076)})

@material
def gingham(n):
    x, y, z = n.xyz(n.lc); f = 700.0; a = (x * f).sin().step(-.1, .1); b = (y * f).sin().step(-.1, .1); w = ((x * 9000.0).sin() * (y * 9000.0).sin()) * .5 + .5
    c = n.mix('#ece6da', '#b3262a', (a + b) * .46); return dict(color=n.tint(c, .86 + w * .16), rough=.92, height=w * .00012)

@material
def twine(n):
    x, y, z = n.xyz(n.lc); t = (x * 2600.0 + n.math('ARCTAN2', z, y) * 2.0).sin() * .5 + .5; t = t * .75 + n.noise(4000, 2) * .3; return dict(color=n.ramp(t, (.0, '#6f5230'), (1, '#b8955f')), rough=.95, height=t * .0004)

@model('Jar of strawberry jam', 'jar jam strawberry preserve cloth lid food')
def jam_jar():
    jar(.038, .100); lathe(ring([(0, .0088), (.0350, .0100, .007), (.0350, .0650, .010), (.0308, .0760), (.0300, .0755), (0, .0757)], .004), 'jam_red', 96)
    n = 80; X, Y = np.meshgrid(np.linspace(-.063, .063, n), np.linspace(-.063, .063, n)); r = np.hypot(X, Y); a = np.arctan2(Y, X); R0, zt = .0350, .1012
    # cloth square draped over the lid, gathered under a tie, then flaring out
    s = np.maximum(r - R0, 0); L1 = .014; t = np.clip(s / L1, 0, 1); f = np.maximum(s - L1, 0); pl = np.cos(a * 17 + 1.3 * np.sin(a * 3)) ; pl2 = np.cos(a * 9 + 1)
    rad = np.where(r < R0, r, R0 + .0012 + .0008 * pl * t + f * (.62 + .10 * pl2) + pl * (.16 * f + .0004)); z = np.where(r < R0, zt + .0012 * (1 - (r / R0) ** 2) + 0, zt - s * .98 * (s < L1) - (L1 * .98 + f * .74 + pl2 * f * .10) * (s >= L1)); z = np.where((r > R0 * .93) & (r < R0 + .003), z - .0004, z)
    c = np.maximum(r, 1e-6); p = Part(np.stack([X / c * rad, Y / c * rad, z], -1).reshape(-1, 3), grid_faces(n, n, False), 'gingham', node='lid', sharp=180); p.lc = np.stack([X, Y, 0 * X], -1).reshape(-1, 3)
    q = Part(p.v - p.normals() * .0006, [f_[::-1] for f_ in p.f], 'gingham', node='lid', sharp=180); q.lc = p.lc.copy(); q.var = p.var = .3
    lathe([(0, .0995), (.0345, .0995), (.0345, .0800), (.0325, .0800), (.0325, .098), (0, .098)][::-1], 'lid_gold', 64, node='lid')
    u = np.linspace(0, 2 * np.pi, 120, endpoint=False)
    for dz in (0, .0016): sweep(np.stack([(R0 + .0022) * np.cos(u), (R0 + .0022) * np.sin(u), .0880 + dz + .0003 * np.sin(5 * u)], 1), .0010, 'twine', closed=True, node='lid')
    for sg in (1, -1):
        sweep([(0, -R0 - .003, .0888), (sg * .008, -R0 - .007, .0935), (sg * .0155, -R0 - .010, .0905), (sg * .010, -R0 - .008, .0855), (0, -R0 - .0035, .0885)], .0009, 'twine', 40, node='lid'); sweep([(0, -R0 - .0035, .0885), (sg * .006, -R0 - .011, .078), (sg * .009, -R0 - .018, .064)], .0009, 'twine', 30, node='lid')
    label(.0383, .018, .058, 120, LINES); return dict(size=2048, pivots={'lid': (0, 0, .08)})
