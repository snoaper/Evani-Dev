"""Fruit, vegetables, bread and other food."""
from surfaces import *
import models_first

def fruit(rx, zf, mat, lob=None, nu=150, nv=104):
    """Closed fruit body: radius rx(h) and height zf(h) over the polar angle, lob(t, h) scales the radius."""
    def f(t, h):
        r = rx(h) * (lob(t, h) if lob else 1); return np.stack([r * np.cos(t), r * np.sin(t), zf(h)], 1)
    return blob(f, mat, nu, nv)

def ang(p): return np.arctan2(p.v[:, 1], p.v[:, 0])
def rad(p): return np.hypot(p.v[:, 0], p.v[:, 1])

@material
def citrus_orange(n):
    v = n.voro(620, 'SMOOTH_F1'); pore = 1 - n.voro(820).step(.08, .55); big = n.noise(26, 4); g = n.attr('green')
    c = n.mix('#c95a04', '#dc7208', big.step(.3, .7)); c = n.mix(c, '#a34a04', pore * .4); c = n.mix(c, '#7f8a2c', g * n.noise(60, 4).step(.35, .6) * .7); c = n.mix(c, '#8a5a2a', n.noise(30, 5, .7, w=8.0).step(.70, .73) * .5)
    return dict(color=c, rough=.34 + pore * .16 + n.noise(200, 3) * .06, height=pore * -.00015 + v * .0002 + big * .0006)

@material
def calyx(n): 
    f = n.noise(500, 4, .7); return dict(color=n.ramp(f, (.3, '#4b5a24'), (.7, '#8a8a4a')), rough=.8, height=f * .0003)

@model('Orange', 'orange citrus fruit food fresh')
def orange():
    R = .0385
    p = fruit(lambda h: R * np.sin(h) * (1 + .01 * np.cos(h)), lambda h: R * .95 * np.cos(h) - .0028 * np.exp(-(h / .2) ** 2) + .0012 * np.exp(-((np.pi - h) / .10) ** 2), 'citrus_orange', lambda t, h: 1 + .010 * np.cos(2 * t + 1) + .007 * np.cos(3 * t) + .012 * np.cos(9 * t) * np.exp(-((h - .22) / .14) ** 2), 160, 110)
    p.set('green', np.exp(-(rad(p) / .010) ** 2) * (p.v[:, 2] > 0)); z = p.v[:, 2].max()
    lathe([(.0033, .0322), (.0036, .0335), (.0026, .0342), (.0016, .0336), (0, .0337)], 'calyx', 20).warp(lambda v: v * (1, 1, 1) + np.stack([0 * v[:, 0], 0 * v[:, 0], .0007 + .0004 * np.cos(5 * np.arctan2(v[:, 1], v[:, 0]))], 1)); return dict(size=1024)

@material
def lemon_skin(n):
    pore = 1 - n.voro(900).step(.05, .6); big = n.noise(28, 4); tip = n.attr('tip')
    c = n.mix('#d6a406', '#e6bc14', big.step(.3, .7)); c = n.mix(c, '#c0930f', pore * .4); c = n.mix(c, '#9ea63a', tip * .55); c = n.mix(c, '#9a7030', n.noise(34, 5, .7, w=8.0).step(.69, .72) * .45)
    return dict(color=c, rough=.33 + pore * .16, height=pore * -.00013 + n.voro(330, 'SMOOTH_F1') * .0003 + big * .0009)

@model('Lemon', 'lemon citrus fruit food fresh')
def lemon():
    def f(h): return .0275 * np.sin(h) ** .95
    p = fruit(f, lambda h: .034 * np.cos(h) + .0085 * np.exp(-(h / .24) ** 2) - .0055 * np.exp(-((np.pi - h) / .22) ** 2), 'lemon_skin', lambda t, h: 1 + .012 * np.cos(2 * t) + .012 * np.cos(3 * t + 1) + .015 * np.cos(5 * t + h * 2) * np.sin(h))
    p.set('tip', np.exp(-(rad(p) / .008) ** 2)); lathe([(0, 0), (.0024, .0002), (.0028, .001), (.0014, .0016), (0, .0014)], 'calyx', 14).rot('X', 180).move(0, 0, -.0388); 
    for q in PARTS: q.rot('Y', 84).rot('Z', 25)
    return dict(size=1024)

@material
def pear_skin(n):
    p = n.lc; big = n.noise(22, 4); v = n.voro(640); dots = (1 - v.step(.06, .32)) * n.voro(640, out='Color').step(.3, .7); rus = (n.attr('russet') + (n.noise(60, 5, .7) - .5) * 1.3).step(.4, .8); bl = (n.attr('blush') + (big - .5) * 1.8 + (n.noise(120, 4, .7) - .5) * .8).step(.35, 1.0)
    c = n.mix('#8c9626', '#ada436', big.step(.3, .7)); c = n.mix(c, '#9a4a20', bl * .5); c = n.mix(c, '#75602a', dots * .75); c = n.mix(c, '#8d6a38', rus * .8); c = n.mix(c, '#4c3417', n.noise(20, 5, .7, w=8.0).step(.72, .75) * .6)
    return dict(color=c, rough=.38 + rus * .25 + dots * .1, height=big * .0008 + rus * n.noise(500, 3) * .0002 + dots * .00005)

@model('Pear', 'pear fruit food fresh')
def pear():
    from scipy.interpolate import PchipInterpolator
    H = np.array([0, .12, .3, .55, .85, 1.2, 1.6, 2.0, 2.4, 2.8, 3.0, 3.1416]); R = np.array([0, .006, .0125, .0175, .0225, .0295, .0350, .0362, .0300, .0165, .0080, 0]); Z = np.array([.0930, .0950, .0935, .0865, .0755, .0610, .0420, .0235, .0085, .0015, .0022, .0060])
    p = fruit(PchipInterpolator(H, R), PchipInterpolator(H, Z), 'pear_skin', lambda t, h: 1 + .018 * np.cos(2 * t + h) + .014 * np.cos(3 * t + 2) + .012 * np.cos(5 * t) * smooth(1.8, 2.8, h), 150, 116)
    p.warp(lambda v: v + np.stack([.006 * smooth(.04, .1, v[:, 2]), 0 * v[:, 0], .0015 * np.cos(np.arctan2(v[:, 1], v[:, 0]))], 1)); p.set('russet', np.exp(-(rad(p) / .012) ** 2) * .95).set('blush', .35 + .55 * np.cos(ang(p) + 1.3))
    sweep([(.0055, 0, .090), (.007, .001, .100), (.011, .002, .112), (.017, .002, .121)], .0016, 'twig', 26, [1.5, 1, .9, 1.1, 1.6]); return dict(size=1024)

@material
def tomato_skin(n):
    big = n.noise(20, 4); g = n.attr('green'); st = n.noise(90, 3, at=n.stretch(n.lc, 1, 1, .15)); d = (1 - n.voro(900).step(.05, .2)) * .4
    c = n.mix('#a5140c', '#c42a14', big.step(.3, .7)); c = n.mix(c, '#d2622a', (g + (st - .5) * .8).step(.35, 1.0) * .7); c = n.mix(c, '#d98a55', d * .3)
    return dict(color=c, rough=.15 + n.noise(150, 3) * .1, height=big * .0007 + n.noise(800, 2) * .000015)

@material
def green_leaf(n):
    f = n.noise(260, 4, .6); return dict(color=n.ramp(f, (.25, '#27431a'), (.75, '#5c8036')), rough=.62, height=f * .0003)

def sepals(k, L, w, z, mat, droop=.4, r0=.002, seed=1, up=.004):
    g = rng(seed)
    for i in range(k):
        a = i * 2 * np.pi / k + g.normal() * .12; l = L * (1 + g.normal() * .12); c, s = math.cos(a), math.sin(a); b = g.normal() * .15; q = up * (1 + g.normal() * .6)
        pts = [(r0 * c, r0 * s, z), (l * .45 * c, l * .45 * s, z + q), (l * .8 * math.cos(a + b), l * .8 * math.sin(a + b), z + q * .3), (l * math.cos(a + 1.8 * b), l * math.sin(a + 1.8 * b), z - droop * l + q)]
        sweep(pts, ellipse(w, w * .17, 14), mat, 24, [(.45, 2.2), (.95, 1.3), (1.05, 1), (.70, .9), (.32, .8), (.04, .5)])

@model('Tomato', 'tomato vegetable fruit salad food fresh')
def tomato():
    R = .036
    p = fruit(lambda h: R * np.sin(h) ** .9, lambda h: R * .82 * np.cos(h) - .0075 * np.exp(-(h / .34) ** 2) + .002 * np.exp(-((np.pi - h) / .2) ** 2), 'tomato_skin', lambda t, h: 1 + (.022 * np.cos(5 * t) + .015 * np.cos(3 * t + 1) + .01 * np.cos(8 * t)) * (.4 + .9 * np.exp(-((h - .6) / .5) ** 2)))
    p.set('green', np.exp(-(rad(p) / .013) ** 2) * (p.v[:, 2] > 0)); sepals(6, .021, .0052, .0232, 'green_leaf', .10, .0015, 4, .0065); sweep([(0, 0, .021), (.0008, .0004, .027), (.003, .001, .033)], .0019, 'green_leaf', 16, [1.5, 1, 1.3]); return dict(size=1024)

@material
def pepper_skin(n):
    big = n.noise(18, 4); c = n.mix('#b0120c', '#c9260f', big.step(.3, .7)); c = n.mix(c, '#c8501a', (n.attr('green') + (n.noise(50, 4) - .5)).step(.5, 1.1) * .6)
    return dict(color=c, rough=.12 + n.noise(90, 4) * .12, height=big * .0011 + n.noise(120, 3) * .00015)

@model('Red bell pepper', 'bell pepper capsicum red vegetable food fresh')
def bell_pepper():
    def rx(h): return .038 * np.sin(h) ** .55 * (1 - .13 * smooth(1.2, 3.0, h))
    p = fruit(rx, lambda h: .046 * np.sign(np.cos(h)) * np.abs(np.cos(h)) ** .85 - .015 * np.exp(-(h / .42) ** 2) + .010 * np.exp(-((np.pi - h) / .42) ** 2), 'pepper_skin', lambda t, h: 1 - .13 * np.abs(np.cos(2 * t + .15 * np.sin(h * 2))) ** 5 * (.55 + .6 * np.cos(h) ** 2) + .03 * np.cos(t + 1), 176, 120)
    a = ang(p); r = rad(p); p.v[:, 2] += -.0045 * np.abs(np.cos(2 * a)) ** 5 * smooth(.008, .025, r) * smooth(.004, .036, np.abs(p.v[:, 2])) * np.sign(p.v[:, 2]) + .003 * np.cos(a + 2) * smooth(.01, .03, r)
    p.v[:, 0] += .003 * np.sin(p.v[:, 2] * 40); p.set('green', np.exp(-(r / .013) ** 2) * (p.v[:, 2] > 0))
    c = lathe(ring([(.013, .0320), (.0125, .0335, .001), (.0065, .0350, .003), (.0046, .044, .004), (.0052, .060, .003), (.0062, .0635, .0008), (.0055, .0645, .0005), (0, .0638)], .002), 'green_leaf', 40); c.warp(lambda v: np.stack([v[:, 0] * (1 + .10 * np.cos(5 * np.arctan2(v[:, 1], v[:, 0]))) + 6 * np.maximum(v[:, 2] - .036, 0) ** 2, v[:, 1] * (1 + .10 * np.cos(5 * np.arctan2(v[:, 1], v[:, 0]))), v[:, 2]], 1)); return dict(size=1024)

@material
def carrot_skin(n):
    x, y, z = n.xyz(n.lc); f = n.noise(260, 4, .65, at=n.vec(x * 1.0, y * .2, z * .2)); b = n.noise(30, 4); cr = n.attr('crease'); s = (f - .55).step(0.0, .14)
    c = n.mix('#bf4c06', '#d2640e', b.step(.3, .7)); c = n.mix(c, '#8a3d10', (s * .45 + cr * .6).clamp()); c = n.mix(c, '#6e7a34', n.attr('top') * .8); c = n.mix(c, '#5a3a1c', (n.noise(70, 5, .7, w=7.0) + cr * .12).step(.60, .72) * .55)
    return dict(color=c, rough=.52 + f * .12, height=(f - .5) * -.0005 - cr * .0005)

@model('Carrot', 'carrot vegetable root food fresh')
def carrot():
    p = sweep([(0, 0, 0), (.05, .002, .0005), (.11, -.002, 0), (.165, .003, -.001), (.20, .009, -.001)], ellipse(1, 1, 40), 'carrot_skin', 170, [.012, .0305, .0315, .0285, .0245, .0200, .0140, .0070, .0022]); x = p.lc[:, 0]; g = rng(2); cr = np.zeros(len(x)); t = np.arctan2(p.lc[:, 2], p.lc[:, 1])
    for i in range(34): cr = np.maximum(cr, np.exp(-((x - g.random() * .185) / .0007) ** 2) * smooth(.25, .75, np.cos((t - g.random() * 6.28) * .5) ** 2))
    p.set('crease', cr); p.set('top', np.exp(-(x / .004) ** 2)); p.push(-cr * .0006 + fbm(p.v, 60, 3) * .0012 + fbm(p.v * (1, .3, .3), 24, 2, 5) * .0022)
    for i in range(9): r = .0045 * g.random() ** .5; a = i * 2.4; l = .012 + g.random() * .016; sweep([(.002, r * math.cos(a), r * math.sin(a)), (-l * .5, 1.4 * r * math.cos(a), 1.4 * r * math.sin(a) + .001), (-l, 2.4 * r * math.cos(a), 2.4 * r * math.sin(a))], .0015, 'green_leaf', 12, [1.3, 1, .9])
    for i in range(7): x0 = .03 + g.random() * .13; a = g.random() * 6.28; r = .0120 * (1 - x0 / .24); sweep([(x0, r * math.cos(a), r * math.sin(a)), (x0 + .004, 1.35 * r * math.cos(a), 1.35 * r * math.sin(a)), (x0 + .010, 1.6 * r * math.cos(a + .3), 1.6 * r * math.sin(a + .3))], .00035, 'carrot_skin', 10, [1.4, .8, .2])
    return dict(size=1024)

@material
def potato_skin(n):
    f = n.noise(240, 5, .7); b = n.noise(26, 5, .65); e = n.attr('eye'); net = (1 - n.voro(150, 'DISTANCE_TO_EDGE').step(0.0, .10)) * n.noise(40, 3).step(.5, .7); d = n.noise(50, 5, .7, w=5.0).step(.55, .75)
    sk = (n.noise(420, 4, .75) - .5) * .9 + (b - .5) * 1.6 + (f - .5) * .5 + .5; c = n.ramp(sk, (.1, '#73542e'), (.5, '#9a7441'), (.9, '#b8945c')); c = n.mix(c, '#4a3218', (1 - n.voro(330).step(.05, .16)) * n.voro(330, out='Color').step(.55, .6) * .7); c = n.mix(c, '#5e4326', (e * .8 + d * .35 + net * .15).clamp()); return dict(color=c, rough=.72 + f * .15, height=f * .00028 + net * .0002 + b * .0008)

@model('Potato', 'potato vegetable root food')
def potato():
    p = fruit(lambda h: .030 * np.sin(h) ** .85, lambda h: .046 * np.cos(h), 'potato_skin'); q = p.v.copy(); g = rng(8); e = np.zeros(len(q)); n0 = p.normals(); p.push(fbm(q, 24, 3, 3) * .0062)
    for i in range(12):
        d = g.normal(size=3); d /= np.linalg.norm(d); c = d * (.030, .030, .046); w = (q - c); u = np.cross(d, (0, 0, 1)); u /= np.linalg.norm(u); a = w @ u; b = w[:, 2]; k = np.exp(-(a / .0045) ** 2 - (b / .0020) ** 2) * (np.linalg.norm(w, axis=1) < .02); e = np.maximum(e, k); p.v = p.v + n0 * (.0010 * np.exp(-(a / .006) ** 2 - ((b - .0030) / .0016) ** 2) * (np.linalg.norm(w, axis=1) < .02))[:, None]
    p.v -= n0 * (e * .0020)[:, None]; p.set('eye', e); p.v[:, 1] *= .86; p.rot('Y', 88); return dict(size=1024)

@material
def onion_skin(n):
    t = n.attr('t'); h = n.attr('h'); fib = n.noise(26, 4, .65, at=n.vec(n.math('COSINE', t) * 1.0, t.sin(), h * .12)); fine = n.noise(120, 3, .6, at=n.vec(n.math('COSINE', t), t.sin(), h * .05)); b = n.noise(30, 5, .65); top = n.attr('neck'); p = n.noise(38, 5, .6, 1.2, w=6.0).step(.66, .70)
    c = n.ramp(fib * .5 + fine * .3 + b * .35, (.3, '#6a2f0b'), (.55, '#a05a1c'), (.8, '#c4853a')); c = n.mix(c, '#d8b27a', p * .65); c = n.mix(c, '#8a6a40', top * .7)
    return dict(color=c, rough=.30 + p * .2 + top * .3 + b * .1, height=fine * .0005 + fib * .0004 - p * .00025)

@model('Brown onion', 'onion vegetable food cooking')
def onion():
    from scipy.interpolate import PchipInterpolator
    H = [0, .15, .35, .6, 1.0, 1.5708, 2.2, 2.75, 3.0, 3.1416]; Rr = [0, .0040, .0052, .0110, .0265, .0385, .0315, .0130, .0050, 0]; Z = [.066, .064, .050, .0385, .0265, 0, -.0265, -.0355, -.0365, -.0362]
    p = fruit(PchipInterpolator(H, Rr), PchipInterpolator(H, Z), 'onion_skin', lambda t, h: 1 + .010 * np.cos(9 * t) * smooth(.3, 1, h) + .012 * np.cos(2 * t) + .16 * np.cos(4 * t + h * 6) * (1 - smooth(.3, .55, h)), 170, 120)
    p.warp(lambda v: v + np.stack([.010 * smooth(.036, .066, v[:, 2]) ** 1.5, .004 * smooth(.04, .066, v[:, 2]), 0 * v[:, 0]], 1)); p.set('neck', smooth(.036, .052, p.v[:, 2])); p.set('t', ang(p)); p.set('h', p.v[:, 2] / .04); g = rng(1)
    for i in range(46): a = g.random() * 6.28; r = .0048 * g.random() ** .5; l = .006 + g.random() * .006; sweep([(r * math.cos(a), r * math.sin(a), -.0355), (1.6 * r * math.cos(a) , 1.6 * r * math.sin(a), -.0385), ((r + l) * math.cos(a), (r + l) * math.sin(a), -.0392 + g.random() * .002)], .00028, 'root', 8, [1.2, 1, .5])
    for i in range(5):   # torn papery flaps at the neck
        a = i * 1.26 + .3; c, s = math.cos(a), math.sin(a); sweep([(.0042 * c, .0042 * s, .046), (.0052 * c + .003, .0052 * s, .056), (.0075 * c + .009, .0075 * s + .003, .067 + .004 * g.random()), (.012 * c + .012, .011 * s + .004, .071)], ellipse(.0060, .0006, 10), 'root', 18, [(1, 1), (1, 1), (.7, 1), (.15, .8)], up=(c, s, .2))
    return dict(size=1024)

@material
def root(n): f = n.noise(300, 4, .6); return dict(color=n.ramp(f, (.3, '#8d6c41'), (.7, '#c9a873')), rough=.85, height=f * .0002)

@material
def garlic_skin(n):
    t = n.attr('t'); h = n.attr('h'); fib = n.noise(22, 4, .6, at=n.vec(n.math('COSINE', t), t.sin(), h * .10)); b = n.noise(40, 5, .65); pu = (n.attr('valley') * .6 + (fib - .5) * 1.4).step(.15, .7)
    c = n.mix('#e6ddcd', '#d5c7b2', b.step(.35, .7)); c = n.mix(c, '#94647c', pu * .6); c = n.mix(c, '#f2ebdf', n.noise(34, 5, .7, 1.4, w=9.0).step(.6, .63) * .7); c = n.mix(c, '#b39a75', n.attr('neck') * .6); return dict(color=c, rough=.48 + b * .15, height=fib * .0006 + b * .0002)

@model('Garlic bulb', 'garlic bulb vegetable cooking food')
def garlic():
    from scipy.interpolate import PchipInterpolator
    H = [0, .12, .3, .5, .85, 1.35, 1.8, 2.4, 2.8, 3.0, 3.1416]; Rr = [0, .0034, .0040, .0062, .0150, .0252, .0275, .0215, .0105, .0055, 0]; Z = [.050, .0495, .040, .031, .0225, .0085, -.0025, -.0135, -.0155, -.0145, -.0140]
    cl = lambda t: np.abs(np.cos(t * 4.5 + .35 * np.sin(t)))
    p = fruit(PchipInterpolator(H, Rr), PchipInterpolator(H, Z), 'garlic_skin', lambda t, h: 1 + (.15 * cl(t) ** .7 - .10) * smooth(.45, 1.1, h) * (1 - .4 * smooth(2.6, 3.1, h)) + .09 * np.cos(5 * t + h * 8) * (1 - smooth(.3, .6, h)), 200, 116)
    a = ang(p); p.set('valley', 1 - cl(a) ** .6); p.set('t', a); p.set('h', p.v[:, 2] / .03); p.set('neck', smooth(.028, .045, p.v[:, 2])); p.warp(lambda v: v + np.stack([.004 * smooth(.025, .05, v[:, 2]), 0 * v[:, 0], 0 * v[:, 0]], 1)); g = rng(3)
    for i in range(34): q = g.random() * 6.28; r = .0055 * g.random() ** .5; sweep([(r * math.cos(q), r * math.sin(q), -.0140), (1.3 * r * math.cos(q), 1.3 * r * math.sin(q), -.0175)], .0005, 'root', 4)
    return dict(size=1024)

@material
def banana_skin(n):
    x, y, z = n.xyz(n.lc); b = n.noise(28, 4); r = n.attr('ridge'); e = n.attr('end'); sp = (n.noise(140, 4, .7, at=n.stretch(n.lc, .35, 1, 1), w=2.0) + (n.noise(24, 3) - .5) * .55).step(.66, .70); br = (r * .7 + (n.noise(60, 4, .7, at=n.stretch(n.lc, .2, 1, 1)) - .5) * 1.3).step(.55, .85)
    c = n.mix('#d09206', '#e3b21c', ((b - .5) * 1.5 + (n.noise(12, 3) - .5) * 1.5 + .5).clamp()); c = n.mix(c, '#9aa03a', e.step(.15, .8) * .55); c = n.mix(c, '#5a3814', (sp * .8 + br * .42).clamp()); c = n.mix(c, '#2a1a0c', e.step(.88, .98)); return dict(color=c, rough=.44 + b * .1 + sp * .1, height=n.noise(90, 3, at=n.stretch(n.lc, .2, 1, 1)) * .0004)

@model('Bunch of bananas', 'banana bunch fruit food tropical')
def bananas():
    a = np.linspace(0, 2 * np.pi, 40, endpoint=False); r5 = 1 - .065 * np.abs(np.cos(a * 2.5)) ** .8 + .03 * np.exp(-((a - np.pi / 2) / .15) ** 2); sec = np.stack([np.cos(a) * r5, np.sin(a) * r5], 1)
    for i, f in enumerate((-29, -10, 9, 27)):
        L = 1 - .05 * abs(i - 1.4); Rr = .115 * L; T = np.linspace(-.20, 1.50, 9); pts = [(0, -Rr * math.sin(t), .118 - .0 + Rr * (math.cos(t) - 1) * 1.0) for t in T]
        s = [.0075, .0072, .0125, .0168, .0182, .0184, .0176, .0135, .0068, .0045]; p = sweep(pts, sec, 'banana_skin', 120, s, up=(0, 0, 1)); u = p.lc[:, 0] / p.lc[:, 0].max(); th = np.tile(a, 120)
        p.set('ridge', np.exp(-(((np.abs(np.cos(th * 2.5))) - 0) / .22) ** 2) * smooth(.12, .3, u)); p.set('end', np.maximum(smooth(.955, .985, u), (1 - smooth(.0, .22, u)) * .8)); p.push(fbm(p.v, 30, 2, i) * .0008)
        p.rot('X', 6 * math.sin(i * 2)).rot('Z', f, (0, .030, 0)).move(0, 0, .002 * (i % 2))
    lathe(ring([(0, 0), (.014, 0, .003), (.0165, .008, .004), (.012, .021, .005), (.0105, .028, .001), (0, .029)], .003), 'banana_stem', 48).warp(lambda v: v * (1.35, .85, 1)).rot('X', -40).move(0, .0215, .104)
    lo = min(p.v[:, 2].min() for p in PARTS); return dict(size=2048)

@material
def banana_stem(n): f = n.noise(200, 5, .7); return dict(color=n.ramp(f, (.3, '#3b2a14'), (.55, '#7a6a30'), (.8, '#a59a4a')), rough=.75, height=f * .0007)

@material
def strawberry_skin(n):
    t = n.attr('t'); d = n.attr('seed'); sd = n.attr('kern'); b = n.noise(60, 4); top = n.attr('top')
    c = n.mix('#a80d0e', '#c81a14', b.step(.3, .7)); c = n.mix(c, '#7d0508', d * .55); c = n.mix(c, '#e8b7a0', top * .8); c = n.mix(c, '#d6a840', sd); return dict(color=c, rough=.20 + sd * .25 + b * .06, height=b * .0002)

@model('Strawberry', 'strawberry berry fruit food fresh')
def strawberry():
    H0 = np.array([0, .2, .5, .95, 1.5, 2.1, 2.7, 3.1416]); Rr = np.array([0, .0050, .0125, .0172, .0165, .0118, .0062, 0]); Z = np.array([.0165, .0180, .0168, .0105, .0000, -.0125, -.0205, -.0228])
    from scipy.interpolate import PchipInterpolator
    p = fruit(PchipInterpolator(H0, Rr), PchipInterpolator(H0, Z), 'strawberry_skin', lambda t, h: 1 + .025 * np.cos(2 * t + 1) + .02 * np.cos(3 * t), 230, 150); v = p.v; nr = p.normals(); S = []
    hh = np.linspace(.62, 3.02, 400); pr = np.c_[PchipInterpolator(H0, Rr)(hh), PchipInterpolator(H0, Z)(hh)]; al = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pr, axis=0), axis=1))]
    for j, q in enumerate(np.arange(0, al[-1], .0037)):   # rows evenly spaced along the skin
        r, z = np.interp(q, al, pr[:, 0]), np.interp(q, al, pr[:, 1]); k = max(3, int(2 * np.pi * r / .0050)); S += [(r * math.cos(2 * np.pi * (i + .5 * (j % 2)) / k), r * math.sin(2 * np.pi * (i + .5 * (j % 2)) / k), z) for i in range(k)]
    from scipy.spatial import cKDTree
    d, _ = cKDTree(np.array(S)).query(v); pit = np.exp(-(d / .00125) ** 2); p.v = v - nr * (pit * .00075)[:, None]; w = v - np.array(S)[_]; e = np.hypot(np.hypot(w[:, 0], w[:, 1]) / .00055, w[:, 2] / .00095); kern = 1 - smooth(.75, 1.05, e); p.v += nr * (kern * .0005)[:, None]; p.set('seed', np.exp(-(d / .0011) ** 2)); p.set('kern', kern); p.set('top', np.exp(-(rad(p) / .0065) ** 2) * (v[:, 2] > 0))
    sepals(9, .0125, .0038, .0178, 'green_leaf', .10, .0008, 6, .0026); sepals(6, .0085, .0030, .0186, 'green_leaf', .0, .0006, 9, .0036); sweep([(0, 0, .0175), (.001, 0, .023), (.004, .001, .029)], .0009, 'green_leaf', 14, [1.6, 1, 1.1])
    for q in PARTS: q.rot('X', 101).rot('Z', 118)
    return dict(size=1024)

@material
def grape_skin(n):
    bl = n.noise(110, 5, .65); s = n.noise(18, 3); c = n.mix('#2a0d1f', '#4d1430', n.var.step(.2, .9)); c = n.mix(c, '#6b2a35', s.step(.55, .8) * .5); w = (bl + (s - .5) * .5).step(.42, .78)
    return dict(color=n.mix(c, '#7d7a95', w * .42), rough=.16 + w * .38, height=bl * .00004)

@model('Bunch of red grapes', 'grapes bunch red fruit food')
def grapes():
    g = rng(11); C = []; t = 0
    while len(C) < 64 and t < 60000:
        t += 1; x = g.random(); L = .115; w = .040 * max(math.sin(math.pi * min(x * 1.05 + .20, 1)), .30) ** .7 * (1 - .30 * x); a = g.random() * 6.28; r = w * g.random() ** .35; c = np.array([x * L, r * math.cos(a), abs(r * math.sin(a)) * .95 + .009])
        if all(np.linalg.norm(c - q) > .0158 for q in C): C.append(c)
    for i, c in enumerate(C):
        s = .0092 * (1 + g.normal() * .05); p = fruit(lambda h: s * np.sin(h), lambda h: s * 1.12 * np.cos(h), 'grape_skin', None, 26, 18); p.var = g.random(); R = np.array(Matrix.Rotation(g.random() * 6.28, 3, 'X') @ Matrix.Rotation(1.0 + g.random(), 3, 'Y')); p.v = p.v @ R.T + c; p.lc = p.v.copy()
        ax = np.array([c[0] - .008, 0, .017]); d = (ax - c); n0 = d / np.linalg.norm(d); sweep([c + n0 * s * .95, c + d * .6 + (0, 0, .001), ax], .00075, 'twig_green', 6, [1.7, 1, 1.2])
    sweep([(-.030, .004, .030), (-.012, 0, .024), (.02, 0, .018), (.07, 0, .016), (.125, 0, .012)], .0019, 'twig_green', 50, [1.5, 1.1, 1, .8, .5]); sweep([(-.030, -.012, .032), (-.030, .004, .030), (-.028, .020, .029)], .0018, 'twig_green', 20, [1.2, 1.3, 1.1]); return dict(size=2048)

@material
def twig_green(n): f = n.noise(400, 4, .6, at=n.stretch(n.lc, .2, 1, 1)); return dict(color=n.ramp(f, (.3, '#5b5a26'), (.7, '#93884a')), rough=.7, height=f * .0002)

@material
def avocado_cut(n):
    x, y, z = n.xyz(n.lc); e = n.attr('rim'); f = n.noise(130, 4, .6); c = n.ramp(e + (f - .5) * .10, (.0, '#d9cf78'), (.45, '#cdca68'), (.80, '#8fa83c'), (.97, '#4f7424')); return dict(color=c, rough=.34 + f * .1, height=f * .0002 + n.noise(500, 2) * .00003)
@material
def avocado_skin(n):
    v = n.voro(300, 'SMOOTH_F1'); b = n.noise(30, 4); return dict(color=n.ramp(v * .8 + b * .4, (.2, '#3c4a1e'), (.5, '#232c14'), (.8, '#17160e')), rough=.46 + v * .2, height=(1 - v.step(0.0, .6)) * .0011)
@material
def avocado_stone(n):
    f = n.noise(40, 5, .65, .8); v = n.noise(120, 4, at=n.stretch(n.lc, 1, .25, 1)); return dict(color=n.ramp(f * .6 + v * .4, (.3, '#4d2411'), (.55, '#7e4522'), (.8, '#a56a3b')), rough=.36 + f * .15, height=f * .0004 + v * .0002)

@model('Avocado half', 'avocado half fruit food fresh stone')
def avocado_half():
    a = np.linspace(0, 2 * np.pi, 128, endpoint=False); out = np.stack([np.cos(a) * .050 + .004 * np.cos(2 * a) - .004, np.sin(a) * .0345 * (1 - .20 * np.cos(a) - .06 * np.cos(2 * a))], 1); V = []; R = np.linspace(.05, 1, 28)
    def row(r, z): return np.c_[out * r, np.full(128, z)]
    V = [row(math.sin(t), -.030 * math.cos(t)) for t in np.linspace(.06, np.pi / 2, 34)]; F = grid_faces(128, len(V)); F.append(tuple(range(128))[::-1]); s = Part(np.vstack(V), F, 'avocado_skin', sharp=60); s.lc = s.v.copy()
    # cut face with a stone hollow
    X = []; c0 = np.array([-.012, 0]); rs = .0172
    dr = out - c0; ln = np.hypot(*dr.T); un = dr / ln[:, None]; RR = np.r_[1, .985, .96, np.linspace(.92, 0.02, 40)]
    for k, r in enumerate(np.r_[0, .02, .05, np.linspace(.1, 1, 16)]): X.append(np.c_[c0 + un * (ln * (1 - r) + rs * r)[:, None], np.full(128, .0003 * (k > 1)) - .0006 * smooth(.93, 1, r)])   # from the skin in to the hollow
    for t in np.linspace(.08, np.pi / 2 - .02, 24): X.append(np.c_[c0 + un * rs * math.cos(t), np.full(128, -.0004 - rs * .92 * math.sin(t))])
    F = grid_faces(128, len(X), flip=False); F.append(tuple(range((len(X) - 1) * 128, len(X) * 128))); p = Part(np.vstack(X), F, 'avocado_cut', sharp=60); p.set('rim', np.r_[np.repeat(1 - np.r_[0, .02, .05, np.linspace(.1, 1, 16)], 128) ** 1.4, np.zeros(24 * 128)])
    st = fruit(lambda h: .0166 * np.sin(h), lambda h: .0172 * np.cos(h), 'avocado_stone', lambda t, h: 1 + .02 * np.cos(2 * t), 96, 64); st.push(fbm(st.v, 90, 3) * .0004); st.move(-.012, 0, .0012); st.node = 'stone'
    return dict(size=1024, pivots={'stone': (-.012, 0, 0)})

@material
def egg_shell(n):
    b = n.noise(22, 4); s = (1 - n.voro(300).step(.05, .2)) * n.voro(300, out='Color').step(.72, .8); p = n.noise(1300, 2); c = n.mix(n.mix('#c48f66', '#d8ac84', n.var), '#cf9f78', b.step(.3, .7)); s2 = (1 - n.voro(900).step(.05, .22)) * n.voro(900, out='Color').step(.6, .9); return dict(color=n.mix(c, '#7d4c2e', (s * .6 + s2 * .4).clamp()), rough=.55 + p * .08, height=p * .00005)
@material
def pulp(n):
    f = n.noise(420, 5, .75); b = n.noise(36, 4); fl = n.noise(700, 2, .5, 2.0, w=4.0).step(.66, .70); return dict(color=n.mix(n.ramp(f * .5 + b * .5, (.3, '#7f7a73'), (.7, '#a8a29a')), '#6a7f92', fl * .5), rough=.93, height=f * .0006)

@model('Eggs in a carton', 'eggs carton box food breakfast')
def egg_carton():
    P = .046; nx, ny = 3, 2; W, D = nx * P + .010, ny * P + .010; m = 20
    X, Y = np.meshgrid(np.linspace(-W / 2, W / 2, 130), np.linspace(-D / 2, D / 2, 92)); u = (X / P + (nx % 2) / 2) % 1 - .5; v = (Y / P + (ny % 2) / 2) % 1 - .5; ins = (np.abs(X) < nx * P / 2) & (np.abs(Y) < ny * P / 2)
    r = (np.abs(u) ** 2.6 + np.abs(v) ** 2.6) ** (1 / 2.6); z = np.where(ins, -.036 * (1 - smooth(.20, .47, r)), 0); post = ((X / P) % 1 - .0); cx = np.abs((X / P + .5 + (nx % 2) / 2) % 1 - .5); cy = np.abs((Y / P + .5 + (ny % 2) / 2) % 1 - .5); inner = (np.abs(X) < (nx - .6) * P / 2) & (np.abs(Y) < (ny - .6) * P / 2); z = z + inner * .016 * (1 - smooth(.06, .24, np.hypot(cx, cy)))
    V = np.stack([X, Y, z], -1).reshape(-1, 3); p = Part(V, grid_faces(130, 92, False), 'pulp', sharp=180); p.lc = p.v.copy(); p.v[:, 2] += fbm(V, 60, 3) * .0008; n0 = p.normals(); q = Part(p.v - n0 * .0019, [f[::-1] for f in p.f], 'pulp', sharp=180); q.lc = q.v.copy()
    def skirt(w, d, r): return subdivide(rrect(w, d, r, 5), .003, True)
    o = skirt(W, D, .005); rows = [(0, .0004), (.0022, .0002), (.0030, -.0030), (.0026, -.0100), (.0012, -.0105), (.0010, -.0030), (0, -.0018)]; c = o / np.linalg.norm(o, axis=1)[:, None]; Part(np.vstack([np.c_[o + c * a, np.full(len(o), b)] for a, b in rows]), grid_faces(len(o), len(rows), True, True, flip=True), 'pulp', sharp=60)
    # open lid behind, hinged on the back edge
    H = .034; rows = [(0, 0), (-.001, H * .5), (-.004, H * .92), (-.010, H), (-.03, H + .0004), (-.045, H)]; rows2 = [(a - .0018, b - (.0018 if b > H * .9 else 0)) for a, b in rows[::-1]]
    V = [np.c_[skirt(W + 2 * a, D + 2 * a, max(.012 + a * .5, .003))[:0] if False else np.zeros((0, 2)), np.zeros(0)] for a, b in []]
    def lp(a, b):
        w, d = W + 2 * a, D + 2 * a; k = fillet([(-w / 2, -d / 2, .009), (w / 2, -d / 2, .009), (w / 2, d / 2, .009), (-w / 2, d / 2, .009)], 6, True); return np.c_[k, np.full(len(k), b)]
    L = [lp(a, b) for a, b in rows + rows2]; mm = len(L[0]); F = grid_faces(mm, len(L), True, False); n1 = len(rows); F = F + [tuple(range((n1 - 1) * mm, n1 * mm)), tuple(range(n1 * mm, (n1 + 1) * mm))[::-1]]; F += grid_faces(mm, 2, True)[:0]
    F = [f for f in F if not ((n1 - 1) * mm <= min(f) and max(f) < (n1 + 1) * mm and len(f) == 4)]; e = (len(L) - 1) * mm; F += [(i, (i + 1) % mm, e + (i + 1) % mm, e + i)[::-1] for i in range(mm)]
    l = Part(np.vstack(L), F, 'pulp', node='lid', sharp=50); l.lc = l.v + .3; l.rot('X', -112, (0, D / 2, 0)).move(0, .002, .001)
    g = rng(4); k = 0
    for i in range(nx):
        for j in range(ny):
            if (i, j) == (2, 0): continue
            s = 1 + g.normal() * .02; e = fruit(lambda h: .0218 * s * np.sin(h) * (1 - .10 * np.cos(h)), lambda h: .0290 * s * np.cos(h), 'egg_shell', None, 60, 44); e.var = g.random(); e.node = f'egg_{k + 1}'; k += 1; e.rot('X', g.normal() * 6).rot('Y', g.normal() * 6).move((i - 1) * P, (j - .5) * P, -.0045)
    return dict(size=2048, pivots={'lid': (0, D / 2, 0)})

@material
def pastry(n):
    b = n.attr('burn'); f = n.noise(60, 5, .65); g = n.noise(420, 4, .7); st = n.attr('layer'); fl = n.noise(46, 4, .6, .6, at=n.vec(n.attr('u') * 9.0, n.attr('v') * .25, 0.0)); flk = fl.step(.5, .53) * .6 + (fl * 3.0 - n.math('FLOOR', fl * 3.0)) * .2; c = n.ramp(b * .75 + (f - .5) * .8 + (g - .5) * .25 + .06 + flk * .16, (.05, '#d9a458'), (.3, '#bd7629'), (.6, '#8a4714'), (.95, '#46200a')); c = n.mix(c, '#efd09a', st * .55); return dict(color=c, rough=.36 + g * .2 + st * .25, height=flk * .0006 + f * .0009 + g * .0002 + n.noise(26, 5, .7, 1.6, w=4.0).step(.55, .57) * .00025)

@model('Croissant', 'croissant pastry bakery breakfast bread food')
def croissant():
    nt, na = 420, 60; T = np.linspace(-1, 1, nt); an = np.linspace(0, 2 * np.pi, na, endpoint=False); env = (1 - np.abs(T) ** 1.9) ** .75; seg = np.abs(T) * 4.6 + .5; fr = seg % 1; ix = np.floor(seg)
    step = 1 - .16 * fr ** 1.0 + .05 * np.exp(-((fr - .06) / .05) ** 2); r = (.0060 + .0315 * env) * step; R = .064; V = []; B = []; Ly = []
    for t, rr, f, e in zip(T, r, fr, env):
        a = t * 1.62; c = np.array([R * math.sin(a) * 1.05, -R * math.cos(a) + .02, 0]); d = np.array([math.sin(a), -math.cos(a), 0]); tw = .35 * math.sin(an[0]) ; o = np.cos(an)[:, None] * d * rr * 1.08 + np.sin(an)[:, None] * np.array([0, 0, 1]) * rr * .92; V.append(c + o); B.append(.40 + .35 * np.sin(an) + .35 * (1 - f) - .1); Ly.append(np.full(na, 0.0) + smooth(.86, .99, f))
    V = np.vstack(V); F = grid_faces(na, nt); F += [tuple(range(na))[::-1], tuple(range((nt - 1) * na, nt * na))]; p = Part(V, F, 'pastry', sharp=180); p.f = p.f; z0 = -.0205; v = p.v; v[:, 2] = z0 + np.logaddexp((v[:, 2] - z0) / .002, 0) * .002
    n0 = p.normals(); s = np.repeat(T, na) * 12; th = np.tile(an, nt); p.v = v + n0 * (fbm(v, 40, 4, 2) * .0028 + .0006 * np.sin(th * 7 + s * 1.5))[:, None]; p.lc = p.v.copy(); p.set('burn', np.concatenate(B)); p.set('layer', np.concatenate(Ly)); p.set('u', np.repeat(T, na)); p.set('v', np.cos(th)); 
    vol = np.einsum('ij,ij->i', p.normals(), p.v - np.repeat([[R * math.sin(t * 1.62) * 1.05, -R * math.cos(t * 1.62) + .02, 0] for t in T], na, 0)).mean()
    if vol < 0: p.f = [f[::-1] for f in p.f]
    return dict(size=2048)

@material
def baguette_crust(n):
    d = n.attr('cut'); a = n.noise(22, 6, .62); b = n.noise(150, 5, .65); bl = (1 - n.voro(230).step(.12, .45)) * n.noise(45, 3).step(.48, .62); t = (a - .5) * 1.7 + (b - .5) * .8 + .42 - bl * .18 + n.attr('burn') * .4; c = n.ramp(t, (.1, '#cf9450'), (.38, '#a96426'), (.65, '#743a14'), (1, '#34170a')); cr = n.ramp(n.noise(110, 5, .7), (.3, '#ecd3a2'), (.6, '#dbb074'), (.8, '#b67c3e')); c = n.mix(c, cr, d); f = (n.attr('flour') + (n.noise(500, 4, .75) - .5) * 1.4 + (n.noise(30, 4) - .5)).step(.45, .9); c = n.mix(c, '#eadfc9', f * .7 * (1 - d * .6))
    return dict(color=c, rough=.55 + f * .3 + d * .2, height=b * .0009 + bl * .0008 + d * n.voro(220, 'SMOOTH_F1').step(0.0, .5) * .0012 + n.noise(520, 3) * .0002)

@model('Baguette', 'baguette bread french bakery food')
def baguette():
    L = .56; nt, na = 330, 92; T = np.linspace(-1, 1, nt); an = np.linspace(0, 2 * np.pi, na, endpoint=False); r = .032 * (1 - np.abs(T) ** 5.5) ** .6 + .0012; x = np.repeat(T * L / 2, na); th = np.tile(an, nt); rr = np.repeat(r, na); y = np.cos(th) * rr * 1.10; z = np.sin(th) * rr * .92; v = np.stack([x, y, z], 1); z0 = -.021; v[:, 2] = z0 + np.logaddexp((v[:, 2] - z0) / .002, 0) * .002
    F = grid_faces(na, nt, flip=True); F += [tuple(range(na)), tuple(range((nt - 1) * na, nt * na))[::-1]]; p = Part(v, F, 'baguette_crust', sharp=180); n0 = p.normals(); vv = p.v
    if (n0 * (vv * (0, 1, 1))).sum(1).mean() < 0: p.f = [f[::-1] for f in p.f]; n0 = -n0
    cut = np.zeros(len(x)); ear = cut.copy(); up = smooth(.004, .016, vv[:, 2]); jit = fbm(vv, 70, 3, 4) * .0022
    for i in range(5):
        cx = (i - 2) * .098; a = math.radians(13); dx, dy = vv[:, 0] - cx, vv[:, 1]; s = (dx * math.cos(a) + dy * math.sin(a)) / .062; q = (-dx * math.sin(a) + dy * math.cos(a) + jit) / (.0098 * np.sqrt(np.clip(1 - s ** 2, 0, 1)) + 1e-5); k = (np.abs(s) < 1) * up; cut = np.maximum(cut, k * (1 - smooth(.82, 1.04, np.abs(q)))); ear = np.maximum(ear, k * np.exp(-((q - 1.25) / .3) ** 2))
    p.v = vv + n0 * (fbm(vv, 28, 3, 1) * .0022 + fbm(vv, 110, 3, 6) * .0007 - cut * .0042 + ear * .0036 + cut * fbm(vv, 170, 3, 8) * .0014)[:, None]; p.lc = p.v.copy(); p.set('cut', cut); p.set('burn', ear * .8 + .2 * up - .1 + .5 * smooth(.9, 1, np.abs(x) / (L / 2))); p.set('flour', up * .35 + .12); return dict(size=2048)

@material
def cheese_paste(n):
    b = n.noise(18, 4); f = n.noise(300, 4, .65); e = n.attr('rim'); c = n.mix('#e3b451', '#edc76c', b.step(.3, .7)); c = n.mix(c, '#c08a2f', e * .6); rd = n.attr('rind').step(.35, .65); r2 = n.noise(120, 5, .7) * .5 + n.noise(20, 4) * .5; c = n.mix(c, n.ramp(r2, (.35, '#7d4f1c'), (.5, '#a8742e'), (.65, '#c39450')), rd); return dict(color=c, rough=.40 + f * .15, height=f * .00015 + b * .0006 + n.attr('hole') * -.0002)

@model('Wedge of Swiss cheese', 'cheese wedge swiss dairy food')
def cheese_wedge():
    R, H, A = .125, .062, .36; g = rng(21); S = []
    for i in range(4000):
        r = .005 + .009 * g.random() ** 2; a = (g.random() * 2 - 1) * A * 1.02; d = .03 + g.random() * .080; c = np.array([d * math.cos(a), d * math.sin(a), g.random() * H]); dep = min(c[2], H - c[2], d * math.sin(A - a), d * math.sin(A + a)) / r
        if not .55 < dep < 1.4 and len(S) < 24 and all(np.linalg.norm(c - q[:3]) > (r + q[3]) * 1.25 for q in S): S.append(np.r_[c, r])
    S = np.array(S)
    def f(p):
        x, y, z = p.T; r = np.hypot(x, y); n1 = -x * math.sin(A) + y * math.cos(A); n2 = -x * math.sin(A) - y * math.cos(A); q = np.stack([n1, n2, r - R, z - H, -z]) + .0022; d = np.minimum(q.max(0), 0) + np.sqrt((np.maximum(q, 0) ** 2).sum(0)) - .0022; h = np.full(len(x), 9.)
        for sx, sy, sz, sr in S: h = np.minimum(h, np.sqrt((x - sx) ** 2 + (y - sy) ** 2 + ((z - sz) * 1.15) ** 2) - sr * (1 - .0 * 1))
        keep = smooth(R - .012, R - .007, r); h = h * (1 - keep) + .01 * keep; return -smin(-d, h, .0022)
    p = isosurf(f, (.004, -.050, -.004), (.130, .050, .066), .00115, 'cheese_paste'); r = np.hypot(p.v[:, 0], p.v[:, 1]); rim = np.maximum.reduce([smooth(R - .006, R - .001, r), 1 - smooth(0, .003, p.v[:, 2]), smooth(H - .003, H, p.v[:, 2])]); p.set('rim', rim * .6); p.set('hole', 0)
    p.set('rind', smooth(R - .0034, R - .0026, r))
    return dict(size=2048)

@material
def cap_skin(n):
    f = n.noise(70, 5, .65); s = n.noise(260, 4, .7); g = n.attr('gill'); t = n.attr('t'); c = n.ramp(f * .6 + s * .4, (.3, '#c7ab88'), (.55, '#ded0b8'), (.75, '#ebe2d2')); gl = (t * 74.0).sin() * .5 + .5; c = n.mix(c, n.ramp(gl, (0, '#3f2a1f'), (1, '#8d6a53')), g); return dict(color=c, rough=.60 + s * .15, height=s * .0002 * (1 - g) + gl * g * .0008)

@model('Button mushroom', 'mushroom button vegetable food fresh')
def mushroom():
    p = lathe(ring([(0, .0010), (.0070, .0006, .002), (.0078, .003, .002), (.0066, .012, .006), (.0074, .0195, .003), (.0165, .0215, .002), (.0205, .0190, .002), (.0232, .0212, .003), (.0228, .030, .010), (.0125, .0415, .014), (0, .0435)], .0012, 8), 'cap_skin', 132); r = rad(p); a = ang(p); z = p.v[:, 2]; p.set('gill', smooth(.0075, .0085, r) * (1 - smooth(.0192, .0202, r)) * (z < .0225) * (z > .0165)); p.set('t', a); p.v[:, :2] *= (1 + .018 * np.cos(2 * a) + .012 * np.cos(3 * a + 1))[:, None]; p.push(fbm(p.v, 70, 3) * .0006); p.rot('X', -64).rot('Z', 35); return dict(size=1024)

@material
def floret(n): f = n.noise(900, 3, .7); b = n.noise(45, 3); return dict(color=n.mix(n.ramp(n.attr('tip') * .5 + f * .35 + b * .25, (.25, '#12240b'), (.5, '#27481a'), (.85, '#446b2b')), '#7f9a4a', (1 - n.voro(1150).step(.08, .38)) * n.attr('tip').step(.1, .8) * .85), rough=.82, height=f * .0007 + (1 - n.voro(1150).step(.0, .55)) * .0013)
@material
def broccoli_stem(n): f = n.noise(160, 4, .6, at=n.stretch(n.lc, .2, 1, 1)); return dict(color=n.ramp(f, (.3, '#7f9c50'), (.7, '#a9bd77')), rough=.55, height=f * .0003)

@model('Broccoli', 'broccoli vegetable green food fresh')
def broccoli():
    g = rng(6); sweep([(0, 0, 0), (.001, 0, .02), (0, 0, .055)], ellipse(1, 1, 30), 'broccoli_stem', 30, [.030, .032, .036]); N = 40; I = np.arange(N); ph = np.arccos(1 - (I + .5) / N * .93); th = I * 2.39996; C = np.stack([np.sin(ph) * np.cos(th), np.sin(ph) * np.sin(th), np.cos(ph) * .72], 1) * .052 + (0, 0, .062)
    for i, c in enumerate(C):
        d = (c - (0, 0, .040)); d /= np.linalg.norm(d); s = .0125 * (1 + g.normal() * .14); sweep([(c[0] * .16, c[1] * .16, .046), c * (.55, .55, .8) + (0, 0, .006), c], .0050, 'broccoli_stem', 8, [1.1, 1, 1.4])
        k = 46; J = np.arange(k); p1 = np.arccos(1 - 2 * (J + .5) / k); t1 = J * 2.39996; bump = np.stack([np.sin(p1) * np.cos(t1), np.sin(p1) * np.sin(t1), np.cos(p1)], 1)
        q = fruit(lambda h: np.sin(h), lambda h: np.cos(h), 'floret', None, 30, 21); u = q.v / np.linalg.norm(q.v, axis=1)[:, None]; so = np.sort(u @ bump.T, 1); m = so[:, -1] + .25 * (so[:, -2] - .93); h = np.clip((m - .925) / .075, 0, 1) ** .6; q.v = u * (s * (.92 + .13 * h))[:, None] * (1, 1, .85); q.set('tip', h); q.rot('Z', g.random() * 360); R = np.array(Vector((0, 0, 1)).rotation_difference(Vector(d)).to_matrix()); q.v = q.v @ R.T + c; q.lc = q.v.copy()
    return dict(size=2048)
