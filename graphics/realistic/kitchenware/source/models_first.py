from surfaces import *

@material
def apple_skin(n):
    p = n.lc; blush = n.attr('blush')
    fine = n.noise(260, 3, .6, at=n.stretch(p, 1, 1, .07)); mid = n.noise(70, 4, .6, at=n.stretch(p, 1, 1, .12)); big = n.noise(18, 3)
    k = blush + (mid - .5) * .9 + (fine - .5) * .8 + (big - .5) * .9
    red = n.ramp(n.noise(55, 4, .6, at=n.stretch(p, 1, 1, .2)), (.3, '#6d0d10'), (.55, '#9c1a17'), (.75, '#b8331f'))
    yel = n.ramp(n.noise(40, 4), (.3, '#c9a83e'), (.7, '#d9c263'))
    c = n.mix(yel, red, k.step(.28, .72))
    v = n.voro(430); dots = 1 - v.step(.05, .17); keep = n.voro(430, out='Color').step(.45, .95)
    c = n.mix(c, '#d8bd7a', dots * keep * .62)
    c = n.mix(c, '#7d6a35', n.attr('russet') * n.noise(160, 5, .7).step(.35, .6))
    c = n.mix(c, '#5d3a1c', n.noise(24, 5, .7, w=4.0).step(.70, .74) * .5)
    return dict(color=c, rough=.27 + n.noise(120, 4) * .14 + n.attr('russet') * .35, height=n.noise(45, 3) * .0006 + dots * keep * .00006 + n.noise(700, 2) * .00002)

@material
def twig(n):
    s = n.noise(900, 4, .6, at=n.stretch(n.lc, .15, 1, 1))
    return dict(color=n.ramp(s, (.3, '#2c1b0f'), (.7, '#6d4c2c')), rough=.8, height=s * .0004)

@model('Red apple', 'apple fruit food red fresh')
def apple():
    def f(t, h):
        c = np.cos(h); s = np.sin(h)
        r = s ** .92 * (1 + .10 * c)
        z = .90 * c - .40 * np.exp(-(h / .30) ** 2) - .10 * np.exp(-(h / .6) ** 2) + .26 * np.exp(-((np.pi - h) / .36) ** 2)
        lob = 1 + .035 * np.cos(5 * t + .4) * smooth(1.6, 3.0, h) + .015 * np.cos(2 * t + 1) + .012 * np.cos(3 * t)
        z = z - .05 * np.cos(5 * t + .4) * smooth(2.45, 2.95, h) * (1 - smooth(2.95, 3.12, h)) * 1.2
        P = np.stack([r * lob * np.cos(t), r * lob * np.sin(t), z + .04 * r * np.cos(t + 1)], 1) * .039
        return P
    b = blob(f, 'apple_skin', 160, 112)
    h = np.arctan2(np.hypot(b.v[:, 0], b.v[:, 1]), b.v[:, 2]); a = np.arctan2(b.v[:, 1], b.v[:, 0])
    b.set('blush', .62 + .42 * np.cos(a + 1.9) + .1 * b.v[:, 2] / .039)
    rr = np.hypot(b.v[:, 0], b.v[:, 1]); b.set('russet', (1 - smooth(.004, .016, rr)) * (b.v[:, 2] > 0) + .6 * (1 - smooth(.002, .009, rr)) * (b.v[:, 2] < 0))
    sweep([(0, 0, .014), (.0008, 0, .022), (.003, .001, .031), (.007, .002, .040)], .0014, 'twig', 24, [1.3, .95, .9, 1.05, 1.7])
    g = rng(3)
    for i in range(5):
        a = i * 2 * np.pi / 5 + .3
        sweep([(.001 * np.cos(a), .001 * np.sin(a), -.0245), (.0035 * np.cos(a), .0035 * np.sin(a), -.027), (.003 * np.cos(a + .5), .003 * np.sin(a + .5), -.031)], ellipse(.003, .0007, 8), 'twig', 8, [1, 1, .15])
    return dict(size=1024)

@material
def cast_iron(n):
    g = n.noise(900, 4, .65); big = n.noise(14, 5, .6); w = n.edge(.0015).clamp()
    seas = n.noise(30, 5, .65, 1.0)
    c = n.mix('#0f0d0c', '#241d19', seas.step(.35, .7)); c = n.mix(c, '#3c3632', w * .5)
    c = n.mix(c, '#3a2013', n.noise(38, 6, .7, w=9.0).step(.66, .78) * .45)
    cook = n.attr('cook')
    r = .52 + (g - .5) * .3 + (big - .5) * .25 - cook * .12
    return dict(color=c, rough=r, metal=.35, height=g * .00035 * (1.0 - cook * .45) + n.voro(420) * .00012 + big * .0004)

@model('Cast-iron skillet', 'skillet pan frying cast iron cookware')
def cast_iron_skillet():
    R = .128
    p = lathe(subdivide(fillet([(0, 0), (.098, 0, .003), (.104, .003, .004), (R + .002, .046, .001), (R + .003, .047, .0015), (R + .003, .053, .0018), (R - .0035, .053, .0018), (R - .0045, .046, .004), (.1, .0052, .012), (0, .0052)], 5), .009), 'cast_iron', 144)
    def spout(v):
        a = np.arctan2(v[:, 1], v[:, 0]); r = np.hypot(v[:, 0], v[:, 1])
        k = (np.exp(-((np.abs(a) - np.pi / 2) / .13) ** 2)) * smooth(.028, .053, v[:, 2])
        v[:, :2] *= (1 + .085 * k)[:, None]; v[:, 2] -= k * .0045; return v
    p.warp(spout); p.set('cook', (np.hypot(p.v[:, 0], p.v[:, 1]) < .11) * (p.v[:, 2] > .004) * (p.v[:, 2] < .02))
    # handle with a hanging hole and a grooved underside
    L = fillet([(.118, -.020, 0), (.140, -.0115, .02), (.20, -.0105, .05), (.245, -.0165, .03), (.268, -.013, .012), (.268, .013, .012), (.245, .0165, .03), (.20, .0105, .05), (.140, .0115, .02), (.118, .020, 0)], 10)
    a = np.linspace(0, 2 * np.pi, 28, endpoint=False); hole = np.stack([.2445 + .0125 * np.cos(a), .0062 * np.sin(a)], 1)
    h = plate(L, .0095, 'cast_iron', .003, 5, [hole], sub=.006)
    def bend(v):
        x = v[:, 0]; v[:, 2] += .0405 + .013 * smooth(.12, .27, x) - .004 * np.sin(np.pi * smooth(.12, .268, x))
        v[:, 2] -= .0025 * np.exp(-(v[:, 1] / .0055) ** 2) * (v[:, 2] > .045) * smooth(.142, .16, x) * (1 - smooth(.21, .226, x)); return v
    h.warp(bend)
    # helper lip opposite the handle
    q = plate(fillet([(-.120, -.040), (-.134, -.036, .01), (-.150, -.020, .012), (-.150, .020, .012), (-.134, .036, .01), (-.120, .040)], 8), .007, 'cast_iron', .0028, 4, sub=.006); q.move(z=.0475)
    return dict(size=2048)

@material
def crust(n):
    d = n.attr('cut'); fl = n.attr('flour'); bt = n.attr('burn')
    a = n.noise(16, 6, .62); b = n.noise(130, 5, .65); bl = n.voro(210); blist = (1 - bl.step(.15, .5)) * n.noise(40, 3).step(.5, .62)
    t = (a - .5) * 1.1 + (b - .5) * .55 + .45 + bt * .4
    c = n.ramp(t, (.1, '#c58a4a'), (.35, '#a8642c'), (.6, '#7c3f18'), (.95, '#33170b'))
    c = n.mix(c, '#d9a566', blist * .35)
    crumb = n.ramp(n.noise(90, 5, .7) + bt * .2, (.3, '#e9cd9a'), (.55, '#d6a765'), (.8, '#a86a32'))
    c = n.mix(c, crumb, d)
    f = n.noise(420, 4, .75); f2 = n.noise(28, 4, .6, w=3.3)
    k = (fl * 1.15 + (f - .5) * 1.5 + (f2 - .5) * 1.1).step(.42, .85) * (1 - d * .85)
    c = n.mix(c, '#e9dcc4', k * .8)
    pores = n.voro(150, 'SMOOTH_F1', at=n.stretch(n.lc, .6, 1, 1))
    h = b * .0011 + blist * .0009 + n.noise(520, 4, .7) * .0004 + d * pores.step(0.0, .5) * .0016 + n.voro(60, 'DISTANCE_TO_EDGE').step(0.0, .03) * .00012 * (1 - d)
    return dict(color=c, rough=.62 + k * .3 + d * .25 - blist * .12, height=h)

@model('Sourdough loaf', 'bread loaf sourdough bakery food')
def sourdough_loaf():
    X, Y, Z = .135, .088, .062
    def f(t, h):
        c, s = np.cos(h), np.sin(h)
        d = np.stack([s * np.cos(t), s * np.sin(t), c], 1); e = (np.abs(d) ** 2.25).sum(1) ** (-1 / 2.25)
        return d * e[:, None] * (X, Y, Z)
    b = blob(f, 'crust', 210, 130); v = b.v
    v[:, 2] = np.where(v[:, 2] < 0, v[:, 2] * .62, v[:, 2]); z0 = -.030
    v[:, 2] = z0 + np.logaddexp((v[:, 2] - z0) / .003, 0) * .003
    v[:, 1] *= 1 + .05 * np.sin(v[:, 0] * 14 + 1); v[:, 0] += .006 * np.sin(v[:, 1] * 20)
    top = smooth(-.005, .02, v[:, 2])
    # one long score that opened while baking, with a lifted ear on one side
    s = v[:, 0] / X; y0 = .012 * np.sin(s * 2.4) - .010; w = .021 * np.sqrt(np.clip(1 - (s / .84) ** 2, 0, 1)) + 1e-5
    jit = fbm(v * (1, .3, 1), 45, 3, 2) * .005; q = (v[:, 1] - y0 + jit) / w; ins = (np.abs(s) < .84) * top
    cut = ins * smooth(1.05, .86, np.abs(q)) if False else ins * (1 - smooth(.86, 1.04, np.abs(q)))
    ear = ins * np.exp(-((q - 1.16) / .24) ** 2); lip = ins * np.exp(-((q + 1.2) / .3) ** 2)
    n = b.normals()
    disp = fbm(v, 22, 3, 1) * .0030 + fbm(v, 75, 4, 5) * .0013 - cut * (.0065 - .003 * (q + 1)) + ear * .0062 + lip * .0018 + cut * fbm(v, 160, 4, 7) * .0022
    b.v = v + n * disp[:, None]; b.v[:, 1] -= ear * .004; b.lc = b.v.copy()
    b.set('cut', cut); b.set('burn', ear * .9 + lip * .3 + .25 * smooth(.02, .06, b.v[:, 2]) - .2 * (1 - smooth(-.03, -.01, b.v[:, 2])))
    # flour left by the proving basket: soft rings
    r = np.hypot(b.v[:, 0] / X, b.v[:, 1] / Y); b.set('flour', top * (.25 + .34 * np.cos(r * 34 + fbm(v, 20, 2) * 1.2)) * (1 - .6 * ear))
    return dict(size=2048)
