from shared import *

def claw_hammer(M):
    # lying down: handle along X, head at -X; built upright then laid over
    M.push((0, 0, .018), (90, 0, 90))   # handle axis z -> lies along x
    secs = [(0, .031, .021), (.012, .035, .0245), (.05, .0335, .024), (.10, .030, .0215), (.16, .029, .021), (.215, .0245, .0185), (.255, .0225, .017), (.285, .0225, .017), (.318, .0235, .0165), (.3275, .0235, .0165)]
    P = smooth_path([(a, b, c) for a, b, c in secs], 4)
    M.loft([[(x, y, z) for x, y in superell(w, h, 2.5, 36)] for z, w, h in P], ASH, b=.0012, angle=50)
    HM = TOOL
    z = .312
    # head body with eye, neck, poll
    prof = [(-.0135, .0128), (-.0125, .0140), (-.006, .0145), (.004, .0145), (.007, .0130), (.012, .0098), (.022, .0092), (.030, .0112), (.036, .0136), (.040, .0140), (.056, .0140), (.0585, .0128)]
    M.lathe([(r, x) for x, r in prof[4:]], HM, at=(0, 0, z), axis='x', n=40)
    M.loft([[(x, a, b + z) for a, b in superell(w, h, e, 40)] for x, w, h, e in [(-.017, .024, .022, 4), (-.0155, .0262, .0265, 4.5), (.0135, .0262, .0265, 4.5), (.016, .0215, .0215, 2.4)]], HM, b=.0005)
    # claw: two curved tapering prongs
    for sgn in (-1, 1):
        R = []; n = 18
        for i in range(n + 1):
            t = i / n; an = t * 1.02; x = -.014 - .098 * math.sin(an) / math.sin(1.02) * .74; zz = z + .004 - .046 * (1 - math.cos(an)) / (1 - math.cos(1.02)) * .95
            th = .0205 * (1 - t) ** 1.25 + .0014; g = .0003 + .0046 * max(0, (t - .20) / .80) ** .75; wd = .0127 + .0016 * math.sin(pi * min(1, t * 1.25)) - .0030 * t ** 3
            nx, nz = math.sin(an * .95), math.cos(an * .95)
            R.append([(x + nx * h * -1 * .5, sgn * y, zz + nz * h * .5) for y, h in ((g, -th), (wd, -th), (wd, th), (g, th))])
        M.loft(R, HM, b=.0009, angle=40, seg=2)
    M.lathe([(.0135, 0), (.0135, .001), (.0128, .0016), (0, .0019)], dict(kind='steel', c='#c9c7c2', r=.25, dirt=.3, dust=0.), at=(.0572, 0, z), axis='x', n=40)
    M.box((.019, .0024, .001), (0, 0, .3278), STEEL, b=.0002); M.box((.0024, .012, .001), (.004, 0, .3278), STEEL, b=.0002)
    M.pop()

def sledgehammer(M):
    H = dict(kind='wood', t='ash_veneer', tint='#e1d1bd', r=.6, varnish=.2, dirt=.7, dust=0., vary=.1)
    HD = dict(kind='paint', c='#23303c', r=.42, wear=.75, rust=.7, dirt=.6, dust=.15, er=.010); FC = dict(kind='steel', c='#b0ada6', r=.38, rust=.25, dirt=.5, dust=0.)
    M.push((0, 0, .034), (90, 0, 90))
    M.loft([[(x, y, z) for x, y in superell(w, h, 2.4, 36)] for z, w, h in curve([(0, .038, .031), (.015, .042, .034), (.06, .038, .031), (.2, .034, .028), (.5, .034, .0275), (.72, .037, .029), (.80, .041, .030), (.845, .041, .030)])], H, b=.002, angle=50)
    M.loft([[(x, a, b + .81) for a, b in superell(w, w, 5.5, 48)] for x, w in [(-.087, .050), (-.080, .057), (-.074, .0585), (-.045, .064), (.045, .064), (.074, .0585), (.080, .057), (.087, .050)]], HD, b=.0012)
    for s in (-1, 1): M.lathe([(.0262, 0), (.0255, .003), (.018, .0052), (0, .0062)], FC, at=(s * .0862, 0, .81), axis='x', rot=(0, 0, 0 if s > 0 else 180), n=40)
    M.box((.003, .026, .002), (0, 0, .8453), STEEL, b=.0003, rot=(0, 0, 40)); M.cyl(.0055, .002, (.011, 0, .8453), STEEL)
    M.pop()

def splitting_axe(M):
    H = dict(kind='wood', t='ash_veneer', tint='#e8dac5', r=.5, varnish=.35, dirt=.6, dust=0., vary=.1); HD = dict(kind='dark', c='#35312e', r=.5, dirt=.5, rust=.18, dust=.1, wear=.35); ED = dict(kind='steel', c='#cfcdc8', r=.22, brush=1.2, dirt=.3, dust=0.)
    M.push((0, 0, .0245), (90, 0, 90))
    path = curve([(.010, 0, 0), (.004, 0, .05), (-.012, 0, .16), (-.012, 0, .34), (.004, 0, .52), (.004, 0, .665), (.0, 0, .722)], 8); N = len(path)
    wd = [.036 + .012 * math.exp(-(p[2] / .035) ** 2) + .006 * max(0, (p[2] - .5) / .23) for p in path]
    M.loft([[(p[0] + x * 1, y, p[2]) for x, y in superell(w, w * .66, 2.3, 32)] for p, w in zip(path, wd)], H, b=.0018, angle=50)
    z = .69
    def ring(x, w, h, dz=0, e=6, bow=0.):    # evenly spaced round the outline, so the cutting edge can bow outward
        d = [Vector(q) for q in superell(w, h, e, 720)]; L = [0.]
        for i in range(720): L.append(L[-1] + (d[(i + 1) % 720] - d[i]).length)
        out = []; i = 0
        for k in range(48):
            while L[i + 1] < L[-1] * k / 48: i += 1
            q = d[i].lerp(d[(i + 1) % 720], (L[-1] * k / 48 - L[i]) / max(L[i + 1] - L[i], 1e-9)); out.append((x - bow * (1 - (2 * q.y / h) ** 2), q.x, q.y + z + dz))
        return out
    M.loft([ring(.044, .040, .050), ring(.040, .046, .056), ring(.012, .048, .058), ring(-.022, .043, .052), ring(-.05, .034, .050, .001, 8), ring(-.085, .022, .058, -.002, 10), ring(-.112, .0125, .070, -.005, 14, .006), ring(-.126, .0085, .079, -.0072, 16, .011)], HD, b=.0008)
    M.loft([ring(-.1258, .0088, .079, -.0072, 16, .011), ring(-.136, .0042, .085, -.009, 20, .013), ring(-.1435, .0006, .089, -.010, 24, .015)], ED)
    M.box((.030, .003, .002), (0, 0, .7225), STEEL, b=.0003)
    M.pop()

def crowbar(M):
    B = dict(kind='paint', c='#1c3f86', r=.35, wear=.62, rust=.55, dirt=.5, dust=.15, er=.006, peel=1.5); s = [(math.cos(pi / 6 + i * pi / 3), math.sin(pi / 6 + i * pi / 3)) for i in range(6)]
    p = [(-.30, .006, .014), (-.285, .003, .014), (-.25, 0, .014), (-.1, 0, .014), (.15, 0, .014), (.262, 0, .014), (.302, .018, .014), (.312, .055, .014), (.290, .084, .014), (.262, .092, .014), (.228, .087, .014)]
    P = curve(p, 9); n = len(P); rings = []; o = [(math.cos(pi / 8 + i * pi / 4) / math.cos(pi / 8), math.sin(pi / 8 + i * pi / 4) / math.cos(pi / 8)) for i in range(8)]
    for i, q in enumerate(P):     # octagonal bar that flattens into a flared claw at each end
        a, b = Vector(P[max(i - 1, 0)]), Vector(P[min(i + 1, n - 1)]); t = (b - a).normalized(); w = Vector((-t.y, t.x, 0)).normalized(); u = Vector((0, 0, 1))
        fl = min(1, i / 16, (n - 1 - i) / 24); fl = fl * fl * (3 - 2 * fl); th = .0095 * (.10 + .90 * fl); wd = .0095 + .0042 * (1 - fl); sq = .35 * (1 - fl)
        rings.append([Vector(q) + w * y * th + u * (x + sq * math.copysign(1 - abs(x), x) * (abs(x) < .99)) * wd for x, y in o])
    cut = [M.extr([(-.32, .0050), (-.32, -.0050), (-.262, 0)], .06, None, at=(0, 0, .014), rot=(90, 0, 0), tool=True), M.extr([(-.02, -.0055), (-.02, .0055), (.040, 0)], .05, None, at=(.232, .088, .014), rot=(90, 0, 6), tool=True)]
    M.loft(rings, B, b=.0009, cut=cut, angle=25)

def adjustable_wrench(M):
    S = dict(CHROME, r=.24, dirt=.6); z = .0075
    head = curve([(.0, .013, 0), (.022, .020, 0), (.042, .029, 0), (.062, .029, 0), (.074, .020, 0), (.083, .006, 0)], 4)
    up = [(x, y) for x, y, _ in head]
    fixed = up + [(.0835, .0035), (.052, .0035), (.0495, .001), (.0495, -.026), (.034, -.0285), (.014, -.021), (0, -.013)]
    M.extr(fixed, .0135, S, at=(0, 0, z), b=.0016, seg=3, cut=[M.box((.030, .013, .020), (.030, -.0075, 0), tool=True)])
    hd = curve([(.004, 0, .0125), (-.03, 0, .0095), (-.08, 0, .0092), (-.13, 0, .0115), (-.160, 0, .0135)], 5)
    ol = prof2([(x, y, h) for x, y, h in hd], 0); ol2 = ol[:len(hd)] + [(-.160 - .0135 * math.sin(pi * i / 12), .0135 * -math.cos(pi * i / 12)) for i in range(1, 12)] + ol[len(hd):] if ol[len(hd) - 1][1] < 0 else ol[:len(hd)] + [(-.160 - .0135 * math.sin(pi * i / 12), .0135 * math.cos(pi * i / 12)) for i in range(1, 12)] + ol[len(hd):]
    M.extr(ol2, .0095, S, at=(0, 0, z), b=.0018, seg=3, holes=[M.circ(.0058, -.158, 0, 24)], cut=[c for sg in (-1, 1) for c in [M.extr([(x, y) for x, y in rr((-.135, -.022), .0052)], .0030, None, at=(0, 0, sg * .0052), tool=True)]])
    M.text('250 mm', .0062, (-.075, 0, z + .0038), dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), d=.0002); M.text('CHROME VANADIUM', .0030, (.030, .0125, z + .0067), dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), d=.0002); [M.box((.0003, .0030 if i % 5 else .0050, .0002), (.0500 + i * .0016, .0065, z + .00676), dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), b=0) for i in range(16)]
    # sliding jaw, open about 14 mm
    jaw = [(.0835, -.0125), (.055, -.0125), (.053, -.0135), (.0532, -.030), (.062, -.0315), (.074, -.026), (.0825, -.0175)]
    M.part_node('jaw', (.06, -.02, z)); M.extr(jaw, .0125, S, at=(0, 0, z), b=.0014, seg=3); M.box((.0055, .030, .0052), (.0555, -.020, z), S, b=.0006); M.root()
    M.part_node('screw', (.030, -.0075, z)); M.cyl(.0049, .0185, (.030, -.0075, z), S, axis='x', n=28)
    for i in range(7): M.torus(.0056, .00085, (.0225 + i * .0025, -.0075, z), S, axis='x', n=28, m=6)
    M.root()

def combination_wrenches(M):
    for i, (af, L) in enumerate([(.019, .235), (.017, .212), (.014, .182), (.012, .160), (.010, .138)]):
        S = dict(CHROME, r=.17 + .02 * (i % 3), dirt=.6 + .05 * i); th = .0035 + af * .16
        M.push((i * .004 - .01, .085 - i * .040 - (i * i) * -.0022, th * .72 + .001), (0, 0, M.rnd(-1.6, 1.6)))
        x0, x1 = -L / 2 + af * .95, L / 2 - af * .8; w = af * .28
        st = prof2(curve([(x0 + af * .8, 0, w * 1.5), (x0 + af * 1.4, 0, w * 1.05), (0, 0, w * .92), (x1 - af * 1.4, 0, w * 1.05), (x1 - af * .55, 0, w * 1.45)], 5), 0)
        M.extr(st, th, S, b=th * .32, seg=3, cut=[M.extr([(x, y) for x, y in rr((-L * .19, L * .17), w * .5)], th * .28, None, at=(0, 0, sg * th * .5), tool=True) for sg in (-1, 1)])
        # open end at 15 degrees
        c = [(af * 1.02 * math.cos(t) * 1.03, af * 1.02 * math.sin(t)) for t in [pi * .245 + i_ * (2 * pi - pi * .49) / 34 for i_ in range(35)]]
        jaw = c + [(af * .85, -af * .5), (-af * .18, -af * .5), (-af * .42, -af * .22), (-af * .42, af * .22), (-af * .18, af * .5), (af * .85, af * .5)]
        M.extr([(-a, b) for a, b in jaw], th * 1.25, S, at=(x0, 0, 0), rot=(0, 0, 15), b=th * .22, seg=3)
        # ring end, twelve points, tilted
        R = af * .76; star = [((af * .5 / math.cos(pi / 12) * (1.045 if k % 2 == 0 else .975)) * math.cos(k * pi / 12), (af * .5 / math.cos(pi / 12) * (1.045 if k % 2 == 0 else .975)) * math.sin(k * pi / 12)) for k in range(24)]
        M.extr(M.circ(R, n=48), th * 1.7, S, at=(x1, 0, th * .18), rot=(0, -7, 0), b=th * .4, seg=3, holes=[star])
        M.text(str(round(af * 1000)), af * .42, (-L * .30 + af * .3, 0, th * .5 + .00005), dict(kind='dark', dirt=0, dust=0), d=.0001)
        M.pop()

def screwdrivers(M):
    SH_ = dict(CHROME, r=.2); TIP = dict(kind='dark', c='#3a3a3c', r=.4, dirt=.3, dust=0.)
    for i, (L, r, hl, hr, col, ph) in enumerate([(.150, .0033, .112, .0165, '#b3231b', 1), (.125, .0031, .104, .0152, '#c98d12', 0), (.075, .0025, .088, .0130, '#b3231b', 1), (.060, .0032, .070, .0170, '#c98d12', 0)]):
        H = dict(kind='plastic', c=col, r=.28, grain=.2, dirt=.7, fade=.1, dust=0.); G_ = dict(kind='rubber', dirt=.6, c='#1a1a1b')
        M.push((M.rnd(-.02, .02), .075 - i * .048, hr * .985), (M.rnd(0, 60), 90, M.rnd(-7, 7)))
        P = curve([(0, .55, 0), (.05, .86, 0), (.14, .98, 0), (.32, 1., 0), (.55, .92, 0), (.72, .72, 0), (.80, .66, 0), (.90, .78, 0), (.965, .74, 0), (1., .5, 0)], 5); n = 60
        def sec(t, k, sc=1.):
            fl = max(0, min(1, (t - .10) / .08)) * max(0, min(1, (.70 - t) / .08)); return [((hr * k * sc * (1 - .075 * fl * (1 + math.cos(6 * a)) * .9)) * math.cos(a), (hr * k * sc * (1 - .075 * fl * (1 + math.cos(6 * a)) * .9)) * math.sin(a), -hl + t * hl) for a in [2 * pi * j / n for j in range(n)]]
        M.loft([sec(t, k) for t, k, _ in P], H, b=.0006, angle=50)
        M.loft([sec(t, k * 1.018) for t, k, _ in P if .17 < t < .50], G_)
        M.cyl(r * 1.02, .012, (0, 0, .004), SH_)
        M.cyl(r, L, (0, 0, L / 2), SH_, b=.0002)
        if ph:
            cr = [M.box((r * 1.2, r * 1.2, r * 9), (sx * r * .83, sy * r * .83, L + r * 1.6), rot=(sy * 6, -sx * 6, 0), tool=True) for sx in (-1, 1) for sy in (-1, 1)]
            M.lathe([(r * 1.005, -.012), (r * 1.005, 0), (r * .95, r * .3), (r * .30, r * 2.0), (r * .16, r * 2.2)], TIP, at=(0, 0, L), n=32, cut=cr)
        else: M.loft([[(x, y, z) for x, y in superell(w, h, e, 28)] for z, w, h, e in [(L - .012, r * 2.02, r * 2.02, 2), (L, r * 2.02, r * 2.02, 2), (L + .004, r * 2.5, r * 1.4, 4), (L + .009, r * 2.35, r * .62, 8), (L + .0135, r * 2.1, r * .30, 14)]], TIP, b=.0001)
        M.pop()

def combination_pliers(M):
    S = dict(kind='steel', c='#a9a7a3', r=.27, dirt=.7, dust=0., brush=.6); H = [dict(kind='plastic', c='#b01a16', r=.38, grain=.5, dirt=.75, dust=.05), dict(kind='rubber', dirt=.6)]; z = .0125
    for sg in (-1, 1):
        j = [(-.006, -.0115), (.010, -.012), (.018, -.0003), (.024, -.0003), (.026, -.0035), (.032, -.0052), (.038, -.0035), (.040, -.0004), (.0605, -.0004), (.0605, .0062), (.045, .0098), (.026, .0142), (.010, .0150), (-.006, .012), (-.017, .004), (-.024, -.006), (-.020, -.013)]
        cuts = [M.box((.0009, .02, .004), (.0425 + i * .0016, 0, z + s2 * 0), rot=(0, 0, 0), tool=True) for i in range(0) for s2 in (1,)]
        M.extr([(x, y * sg) for x, y in j], .0105 if sg > 0 else .0099, S, at=(0, 0, z), b=.0013, seg=3, cut=cuts)
        for i in range(11): M.box((.0008, .0011, .0092), (.0425 + i * .0016, sg * .0002, z), S, b=.0001)
        p = curve([(-.014, -.006, 0), (-.035, -.0165, 0), (-.065, -.0255, 0), (-.105, -.0265, 0), (-.140, -.0215, 0), (-.158, -.0200, 0)], 6); wd = [.0062 for _ in p]
        T = [Vector((x, y * sg, z)) for x, y, _ in p]; M.tube(T[:14], 1, S, sect=superell(.010, .0105, 4, 24), up=(0, 0, 1))
        G2 = T[8:]; n = len(G2); fr = [min(1, .55 + i / 2.2) * (1 if i < n - 2 else (.93 if i == n - 2 else .7)) * (1.16 if i in (1, 2) else 1) for i in range(n)]
        M.tube(G2, fr, H[0], sect=superell(.0165, .0195, 2.6, 32), up=(0, 0, 1)); M.tube(G2[4:-3], [x * 1.03 for x in fr[4:-3]], H[1], sect=[(x + .0012 * -1 * 0, y * .72) for x, y in superell(.0168, .0205, 2.6, 32)], up=(0, 0, 1))
    M.cyl(.0088, .0125, (0, 0, z), S, b=.001, n=40); M.cyl(.0050, .0135, (0, 0, z), dict(S, r=.4), b=.0006)

def tape_measure(M):
    Y = dict(kind='plastic', c='#d9a312', r=.42, dirt=.7, dust=.1, wear=0); B = dict(kind='rubber', c='#1c1c1d', dirt=.6); TP = dict(kind='flat', c='#e2c425', r=.33); z = .019
    ol = [(-.036, -.032), (.030, -.032), (.037, -.026), (.037, -.006), (.030, .020), (.012, .034), (-.014, .036), (-.032, .024), (-.039, .002), (-.039, -.026)]
    P = [(p.x, p.y) for p in fillet([(x, y, 0) for x, y in ol], .014, 5, True)]
    M.push((0, 0, .032), (90, 0, 0)); M.push((0, 0, 0))
    M.extr(P, .030, Y, b=.0045, seg=4); M.extr([(x * 1.03, y * 1.03) for x, y in P], .0125, B, b=.003, seg=3)
    for s in (-1, 1):
        M.lathe([(.0225, 0), (.0222, .0012), (.0205, .0018), (.0190, .0010), (0, .0010)], B, at=(-.003, .002, s * .0149), rot=(0, 0 if s > 0 else 180, 0), n=56)
        M.cyl(.0185, .0006, (-.003, .002, s * .0160), dict(kind='flat', c='#e9e4d4', r=.4)); M.text('8 m', .012, (-.003, .002, s * .0164), B, rot=(0, 0 if s > 0 else 180, 0), d=.0002)
        for a in ((.026, -.024), (-.030, -.022), (-.024, .024)): M.screw(.0024, (*a, s * .0148), DARK, rot=(0, 0 if s > 0 else 180, 0))
    M.box((.010, .010, .016), (.030, .015, 0), B, rot=(0, 0, 62), b=.002)
    # blade: shallow curved steel strip
    n = 8; ext = .115
    def blade(u, v):
        y = (v - .5) * .025; return (.034 + ext * u, -.0275 - .0022 * math.cos((v - .5) * pi) - .0012 * u, y)
    M.sheet(blade, 24, n, TP, th=.0002); K = dict(kind='flat', c='#141414', r=.45)
    for i in range(1, 115):
        L = .0115 if i % 10 == 0 else .0085 if i % 5 == 0 else .0055; u = i / 115.; v0 = .985
        for s in (-1,):
            y0 = .0122 - L / 2; M.box((.00022, .00006, L), (.034 + ext * u, -.0272 - .0022 * math.cos(y0 / .025 * pi) - .0012 * u + .0001, y0), K, b=0, rot=(math.degrees(-.0022 * pi / .025 * math.sin(y0 / .025 * pi)), 0, 0))
        if i % 10 == 0 and i > 5: M.text(str(12 - i // 10), .0062, (.034 + ext * u + .0008, -.0291 - .0012 * u, -.004), K, rot=(-90, 0, 0), d=.0001)
    M.box((.0012, .014, .020), (.034 + ext + .0004, -.0325, 0), CHROME, b=.0003); M.box((.018, .0008, .016), (.034 + ext - .008, -.0296, 0), CHROME, b=.0002)
    for a in (-.004, .004): M.rivet(.0016, (.034 + ext - .010, -.0291, a), CHROME, rot=(-90, 0, 0))
    M.pop(); M.pop()

def spirit_level(M):
    A = dict(kind='paint', c='#c8a015', r=.4, wear=.35, dirt=.6, dust=.2, er=.004); E_ = dict(BLK, r=.6); MIL = dict(kind='steel', c='#cfcfcd', r=.28, dirt=.4, dust=0.); L = .60; H = .055; T = .024
    z = H / 2 + .0; vials = [(-.235, 90), (0, 0), (.235, 45)]
    ol = [(-T / 2, -H / 2), (T / 2, -H / 2), (T / 2, -H / 2 + .010), (T / 2 - .006, -H / 2 + .014), (T / 2 - .006, H / 2 - .014), (T / 2, H / 2 - .010), (T / 2, H / 2), (-T / 2, H / 2), (-T / 2, H / 2 - .010), (-T / 2 + .006, H / 2 - .014), (-T / 2 + .006, -H / 2 + .014), (-T / 2, -H / 2 + .010)]
    cut = [M.cyl(.0185, .1, (x, 0, z), None, axis='y', tool=True) if a else M.box((.062, .1, .030), (x, 0, z + .014), tool=True) for x, a in vials]
    cut += [M.extr([(x, y) for x, y in rr((-.045, .045), .0125)], .1, None, at=(x, 0, z), rot=(90, 0, 0), tool=True) for x in (-.118, .118)]
    M.extr(ol, L, A, at=(0, 0, z), axis='x', rot=(0, 0, 0), b=.0008, cut=cut) if False else M.push((0, 0, z), (0, 0, 0))
    Ti = TR((0, 0, 0), (0, 0, 0), 'x').inverted() @ Matrix.Translation((0, 0, -z)); [o.data.transform(Ti) for o in cut]   # tools are cut in the bar's own axes
    M.extr([(y, x) for x, y in ol], L, A, axis='x', b=.0007, cut=cut, rot=(0, 0, 0))
    for s in (-1, 1):
        M.box((L, T, .0008), (0, 0, s * (H / 2)), MIL, b=.0002); M.box((.010, T + .003, H + .003), (s * (L / 2 + .003), 0, 0), E_, b=.003, seg=3)
    for x in (-.118, .118): M.ring([(a, b) for a, b in [(0, 0)]] * 0 or [(.0, .0), (.0, .0), (.0, .0)], E_, n=3) if False else M.loft([[(x + px * k, y, pz * k) for px, pz in [(a, b) for a, b in rr((-.045, .045), .0125)]] for y, k in [(-.0075, 1.0), (-.0085, .97), (-.0085, .90), (.0085, .90), (.0085, .97), (.0075, 1.0)]], E_, caps=(False, False), solid=.0012)
    for x, a in vials:
        zz = .014 if not a else 0
        if a: M.pipe(.0184, .0125, .016, (x, 0, 0), E_, axis='y', n=48)
        else: [M.box((.062, .015, .004), (x, 0, zz + s * .0115), E_, b=.0006) for s in (-1, 1)] + [M.box((.010, .015, .024), (x + s * .026, 0, zz), E_, b=.0006) for s in (-1, 1)]
        M.push((x, 0, zz), (0, a, 0))
        M.cyl(.0062, .034 if a else .046, (0, 0, 0), dict(kind='flat', c='#a9d410', r=.12), axis='x', b=.001); M.cyl(.0036, .013, (0, 0, .0034), dict(kind='flat', c='#e4f59a', r=.1), axis='x', b=.0034)
        for s in (-1, 1): M.torus(.00625, .0003, (s * .0082, 0, 0), dict(kind='flat', c='#101010', r=.4), axis='x', m=6)
        for s in (-1, 1): M.cyl(.0075, .006, (s * (.015 if a else .021), 0, 0), E_, axis='x', b=.0008)
        M.pop()
    M.pop()

def hand_saw(M):
    BL = dict(kind='steel', c='#c4c3bf', r=.27, brush=1.5, dirt=.4, rust=.14, dust=0.); H = dict(kind='wood', t='red_oak_veneer', tint='#b89a80', sat=.72, v=.82, r=.5, varnish=.4, dirt=.8, dust=0.); BR = dict(kind='steel', c='#c79a4b', r=.28, dirt=.7, dust=0.)
    L = .55; n = 128; z = .012
    top = [(.02, .098), (.05, .112), (.30, .094), (L - .02, .070), (L, .060), (L, .034)]; bot = []
    for i in range(n): x = L - (L - .012) * i / n; y = .026 * (x / L) * 0; bot += [(x - .0004, .030 - .030 * (1 - x / L) + y), (x - .0020, .0265 - .030 * (1 - x / L) + y - .0)]
    M.extr(top[::-1] and top + bot + [(.012, -.0)], .0011, BL, at=(0, 0, z), b=0, smooth=False)
    for t_, h_, x_, y_ in (('550 mm   8 TPI', .0115, .235, .068), ('hardened', .0085, .235, .053)): M.text(t_, h_, (x_, y_, z + .0006), dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), d=.00008)
    M.extr(M.circ(.021, .130, .064, 40), .00008, dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), at=(0, 0, z + .0006), b=0, holes=[M.circ(.0198, .130, .064, 40)]); M.text('8', .020, (.130, .064, z + .0006), dict(kind='steel', c='#6f6d69', r=.5, dirt=.2, dust=0.), d=.00008)
    # handle outline with finger hole
    o = curve([(.055, .118, 0), (.022, .130, 0), (-.002, .140, 0), (-.030, .134, 0), (-.034, .121, 0), (-.052, .117, 0), (-.062, .092, 0), (-.066, .060, 0), (-.078, .030, 0), (-.093, .012, 0), (-.090, -.006, 0), (-.066, -.010, 0), (-.036, .000, 0), (-.012, -.012, 0), (.020, -.006, 0), (.034, .012, 0), (.030, .034, 0), (.058, .060, 0), (.074, .088, 0)], 5)
    hole = curve([(-.004, .104, 0), (.012, .084, 0), (.006, .052, 0), (-.006, .028, 0), (-.022, .022, 0), (-.036, .034, 0), (-.036, .062, 0), (-.030, .090, 0), (-.020, .106, 0), (-.004, .104, 0)], 5)[:-1]
    M.extr([(x, y) for x, y, _ in o], .023, H, at=(0, 0, z), b=.0055, seg=4, holes=[[(x, y) for x, y, _ in hole]], angle=40)
    for x, y in ((.040, .098), (.046, .076), (.022, .058), (.018, .012)):
        for s in (-1, 1): M.lathe([(.0072, 0), (.0070, .0007), (.0060, .0011), (0, .0012)], BR, at=(x, y, z + s * .0114), rot=(0, 0 if s > 0 else 180, 0), n=28, cut=[M.box((.016, .0012, .0012), (x * 0, 0, .0012), rot=(0, 0, 0), tool=True)])

def hacksaw(M):
    F = dict(kind='paint', c='#262829', r=.36, wear=.5, dirt=.5, dust=.1, er=.005); H = dict(kind='plastic', c='#c4231c', r=.42, dirt=.6, dust=0.); z = .015; S = dict(CHROME)
    p = fillet([(-.155, .010, z), (-.155, .098, z), (.150, .098, z), (.150, .008, z)], .022, 7); M.tube(p, 1, F, sect=[(x, y) for x, y in rrect(.020, .0075, .0022, 3)], up=(0, 0, 1))
    M.extr([(-.151, .0065), (.146, .0065), *[q for i in range(150) for q in ((.146 - i * .00198, -.0060), (.146 - (i + .55) * .00198, -.0047))], (-.151, -.0045)], .0008, dict(kind='dark', c='#274257', r=.35, dirt=.4, dust=0.), at=(0, 0, z), b=0, smooth=False)
    for x in (-.150, .144): M.box((.016, .016, .009), (x, .004, z), S, b=.0012); M.cyl(.0022, .013, (x, .001, z), S)
    M.cyl(.0042, .040, (.165, .003, z), S, axis='x'); M.extr([(.004 * c, .004 * s) for c, s in [(1.6, 0), (1.1, .9), (.4, 1), (-.4, 1), (-1.1, .9), (-1.6, 0), (-1.1, -.9), (-.4, -1), (.4, -1), (1.1, -.9)]], .010, S, at=(.172, .003, z), axis='x')
    M.box((.003, .034, .009), (.180, .003, z), S, b=.0012, seg=3)
    o = curve([(-.150, .112, 0), (-.176, .116, 0), (-.196, .104, 0), (-.202, .080, 0), (-.210, .050, 0), (-.226, .016, 0), (-.240, -.012, 0), (-.236, -.030, 0), (-.212, -.036, 0), (-.186, -.030, 0), (-.160, -.018, 0), (-.143, -.010, 0), (-.143, .014, 0), (-.146, .060, 0)], 5)
    h = curve([(-.166, .088, 0), (-.180, .078, 0), (-.186, .050, 0), (-.196, .018, 0), (-.204, -.006, 0), (-.196, -.016, 0), (-.178, -.010, 0), (-.164, .002, 0), (-.160, .040, 0), (-.160, .076, 0), (-.166, .088, 0)], 5)[:-1]
    M.extr([(x, y) for x, y, _ in o], .026, H, at=(0, 0, z), b=.006, seg=4, holes=[[(x, y) for x, y, _ in h]], angle=40)
    gp = curve([(-.196, .092, 0), (-.206, .056, 0), (-.221, .018, 0), (-.234, -.012, 0), (-.226, -.027, 0), (-.212, -.024, 0), (-.206, -.004, 0), (-.196, .030, 0), (-.190, .062, 0), (-.188, .086, 0)], 4)
    [M.extr([(x, y) for x, y, _ in gp], .0016, RUB, at=(0, 0, z + s * .0131), b=.0006) for s in (-1, 1)]; M.text('300 mm', .0085, (-.158, .099, z + .0131), dict(kind='flat', c='#e8e4da', r=.5), rot=(0, 0, -8), d=.0003); M.screw(.0032, (-.156, .010, z + .0128), S)
    for i in range(7): M.box((.012, .0025, .0272), (-.2065 - i * .0036, .050 - i * .0085, z), RUB, rot=(0, 0, 22), b=.001)

ALL = {
    claw_hammer: ('Claw hammer', 'hammer hand tool nails carpentry wood'),
    sledgehammer: ('Sledgehammer', 'sledge hammer hand tool demolition'),
    splitting_axe: ('Splitting axe', 'axe hatchet wood firewood hand tool'),
    crowbar: ('Crowbar', 'pry bar wrecking bar hand tool demolition'),
    adjustable_wrench: ('Adjustable wrench', 'spanner wrench hand tool plumbing'),
    combination_wrenches: ('Combination wrench set', 'spanner wrench set hand tool mechanic'),
    screwdrivers: ('Screwdriver set', 'screwdriver phillips flat hand tool'),
    combination_pliers: ('Combination pliers', 'pliers grip electrician hand tool'),
    tape_measure: ('Tape measure', 'measuring tape ruler hand tool'),
    spirit_level: ('Spirit level', 'level bubble builder hand tool'),
    hand_saw: ('Hand saw', 'saw carpentry wood hand tool'),
    hacksaw: ('Hacksaw', 'saw metal hand tool'),
}
