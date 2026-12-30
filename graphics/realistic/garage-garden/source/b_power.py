from shared import *

def shell(M, secs, mat, plane_rot=(0, 0, 0), e=3.4, n=44, k=5, **kw): return bodyloft(M, secs, mat, e, n, k, rot=plane_rot, **kw)

def cordless_drill(M):
    B = dict(kind='plastic', c='#1f5f73', r=.42, grain=1.6, dirt=.6, dust=.1); K = dict(kind='rubber', c='#19191a', dirt=.55); D_ = dict(kind='plastic', c='#232425', r=.5, dirt=.5); S = dict(kind='steel', c='#b8b7b3', r=.28, dirt=.5, dust=0.); z = .196
    # motor housing along X, chuck at +X
    shell(M, [(-.088, 0, z, .030, .034, 2.6), (-.084, 0, z, .050, .054, 2.8), (-.070, 0, z, .061, .066, 3), (-.02, 0, z, .064, .072, 3), (.030, 0, z, .062, .070, 3), (.052, 0, z + .002, .056, .062, 2.4), (.060, 0, z + .003, .050, .052, 2.1)], B)
    shell(M, [(-.0905, 0, z, .022, .024, 2.4), (-.086, 0, z, .054, .058, 2.8), (-.072, 0, z, .0645, .0695, 3), (-.058, 0, z, .0655, .0725, 3), (-.054, 0, z, .060, .066, 3)], K)
    for s in (-1, 1):
        for i in range(5): M.box((.004, .003, .026), (-.045 + i * .0085, s * .0318, z + .006), dict(kind='flat', c='#0b0b0b', r=.9), rot=(0, 18, 0), b=.001)
        for x, zz in ((.022, z + .022), (-.030, z - .024), (.018, z - .026), (-.018, .098), (-.012, .062)): M.cyl(.0040, .003, (x, s * (.0305 if zz > .15 else .0172), zz), D_, axis='y', n=20, b=.0005); M.cyl(.0022, .0034, (x, s * (.0305 if zz > .15 else .0172), zz), S, axis='y', n=6)
    M.lathe([(.0265, .058), (.0290, .062), (.0290, .084), (.0275, .087)], D_, at=(0, 0, z + .003), axis='x', n=60, b=.0006); [M.box((.020, .0022, .0022), (.073, .0290 * math.cos(a), z + .003 + .0290 * math.sin(a)), D_, rot=(math.degrees(a), 0, 0), b=.0006) for a in [2 * pi * i / 30 for i in range(30)]]
    M.part_node('chuck', (.09, 0, z + .003)); M.lathe([(.0200, .088), (.0215, .090), (.0215, .118), (.0205, .121), (.0165, .128), (.0098, .137), (.0085, .1375), (.0060, .132)], D_, at=(0, 0, z + .003), axis='x', n=60, b=.0006); [M.box((.022, .0024, .0018), (.104, .0214 * math.cos(a), z + .003 + .0214 * math.sin(a)), D_, rot=(math.degrees(a), 0, 0), b=.0005) for a in [2 * pi * i / 24 for i in range(24)]]
    [M.box((.014, .0040, .0042), (.137, .0046 * math.cos(a), z + .003 + .0046 * math.sin(a)), S, rot=(math.degrees(a) + 90, 0, 0), b=.0006) for a in (0, 2.09, 4.19)]; M.cyl(.0030, .012, (.144, 0, z + .003), S, axis='x', n=6); P = [(.0024 * math.cos(a) * (1 if i % 2 else .35), .0024 * math.sin(a) * (1 if i % 2 else .35)) for i, a in enumerate([2 * pi * j / 8 for j in range(8)])]; M.extr(P, .020, S, at=(.158, 0, z + .003), axis='x', b=.0002); M.root()
    # moulding seam, clutch numbers, gear slider and rating label
    SM = dict(kind='flat', c='#0c1a1f', r=.8); NB = dict(kind='flat', c='#d9dcdb', r=.5)
    M.tube([(-.052, 0, z + .0363), (-.02, 0, z + .0365), (.030, 0, z + .0355), (.050, 0, z + .0335)], .00045, SM, n=5)
    M.box((.026, .017, .0045), (.004, 0, z + .0365), D_, b=.0015); M.box((.011, .0125, .0055), (-.001, 0, z + .0385), K, b=.0015); [M.text(q, .0062, (x, 0, z + .0389), NB, rot=(0, 0, 90), d=.0002) for q, x in (('1', .0125),)]
    [(M.push((.0605, 0, z + .003), (0, 0, 0)), M.push((0, 0, 0), (90 + i * 18, 0, 0)), M.text(str(i + 1), .0036, (.0, 0, .0288), NB, rot=(0, 0, 0), d=.0002), M.pop(), M.pop()) for i in range(-9, 10) if i > 0]
    M.extr([(-.0045, 0), (.0045, 0), (0, .007)], .0006, NB, at=(.050, 0, z + .0338), rot=(0, 0, -90), b=.0001)
    [M.box((.030, .0006, .012), (-.004, s * .0322, z + .020), dict(kind='flat', c='#15181a', r=.45), b=.0002) for s in (-1, 1)]; [M.text('BRUSHLESS', .0052, (-.004, s * .0327, z + .020), NB, rot=(90, 0, 0 if s < 0 else 180), d=.0002) for s in (-1, 1)]
    # grip and battery foot
    G_ = [(-.030, .165, .062, .040), (-.029, .145, .050, .036), (-.027, .120, .044, .034), (-.026, .095, .044, .034), (-.022, .070, .050, .035), (-.012, .054, .074, .042)]
    R = lambda grow: [[(x + a, b, zz) for a, b in superell(w + grow, d + grow, 2.7, 40)] for x, zz, w, d in curve4(G_)]; M.loft(R(0), B); gr = R(.0022); M.loft([[(x if x < cx(r) + .004 else cx(r) + .004 + (x - cx(r) - .004) * .96, y, zz) for x, y, zz in r] for r in gr[3:-4]], K)
    M.box((.014, .017, .034), (.004, 0, .146), K, b=.005, seg=4, rot=(0, 12, 0)); M.box((.012, .044, .010), (-.004, 0, .167), D_, b=.003)
    M.part_node('battery', (0, 0, .03)); M.loft([[(x + cx_, y, zz) for x, y in rrect(w, d, .012, 6)] for w, d, zz, cx_ in [(.108, .060, 0, .002), (.114, .066, .004, .002), (.114, .066, .030, .002), (.106, .060, .036, .002)]], D_, b=.0008); M.box((.004, .034, .014), (.060, 0, .020), K, b=.0015); [M.box((.052, .0012, .013), (0, s * .0332, .017), dict(kind='flat', c='#c9cdcc', r=.45), b=.0004) for s in (-1, 1)]; [M.text('18 V  4.0 Ah', .0068, (0, s * .0339, .017), dict(kind='flat', c='#16181a'), rot=(90, 0, 0 if s < 0 else 180), d=.0002) for s in (-1, 1)]; M.root()
    M.loft([[(x + .002, y, zz) for x, y in rrect(w, d, .012, 6)] for w, d, zz in [(.108, .061, .037), (.110, .064, .040), (.104, .062, .052), (.074, .046, .060)]], B, b=.0008); M.lathe([(.006, 0), (.0062, .002), (.004, .003)], dict(kind='flat', c='#eef3f5', r=.1), at=(.050, 0, .052), axis='x', rot=(0, -25, 0), n=20)
    M.box((.018, .072, .008), (-.010, 0, .176), D_, b=.003) if False else M.box((.020, .070, .009), (-.012, 0, .1615), D_, b=.003)

def curve4(G_, n=5): return [tuple(v) for v in _cat(G_, n)]
def _cat(P, n):
    o = []
    for i in range(len(P) - 1):
        a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
        for j in range(n + (i == len(P) - 2)): t = j / n; o.append([.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - s) * t * t + (-p + 3 * q - 3 * r + s) * t ** 3) for p, q, r, s in zip(a, b, c, d)])
    return o
def cx(r): return sum(p[0] for p in r) / len(r)

def angle_grinder(M):
    B = dict(kind='plastic', c='#c9781a', r=.42, grain=1.5, dirt=.7, dust=.15); K = dict(kind='plastic', c='#1b1c1d', r=.52, dirt=.55, dust=.15); A = dict(kind='steel', c='#a6a7a6', r=.42, dirt=.65, brush=.3); S = dict(kind='steel', c='#c4c3bf', r=.27, dirt=.5); W = dict(kind='concrete', c='#6b4034', bump=2.4, pits=0., r=.93, dirt=.3, dust=.1); z = .052
    M.push((0, 0, 0), (0, 4.5, 0)) if False else None
    shell(M, [(-.175, 0, z, .030, .030, 2.6), (-.170, 0, z, .048, .048, 2.8), (-.14, 0, z, .054, .056, 2.8), (-.09, 0, z, .050, .050, 2.5), (-.045, 0, z, .054, .054, 2.4), (-.005, 0, z, .062, .063, 2.3), (.020, 0, z, .066, .067, 2.2), (.026, 0, z, .064, .065, 2.2)], K)
    shell(M, [(-.03, 0, z, .0585, .059, 2.4), (-.004, 0, z, .0645, .0655, 2.3), (.020, 0, z, .069, .070, 2.2), (.050, 0, z, .070, .071, 2.2), (.053, 0, z, .068, .069, 2.2)], B)
    for s in (-1, 1): [M.box((.0045, .003, .026), (-.158 + i * .009, s * .0268, z), dict(kind='flat', c='#090909', r=.9), b=.001) for i in range(5)]; [M.box((.016, .0025, .0025), (-.108 + (i % 4) * .017, s * (.0252 + .0006 * (i % 4)), z - .012 + (i // 4) * .008), K, b=.0008) for i in range(16)]
    shell(M, [(.053, 0, z, .066, .066, 4), (.060, 0, z, .068, .068, 4.5), (.075, 0, z, .062, .066, 5), (.100, 0, z - .002, .058, .062, 4), (.122, 0, z - .004, .048, .054, 3), (.134, 0, z - .006, .026, .034, 2.4)], A); [M.screw(.0036, (.0530 + .001, a * .027, z + b * .027), dict(kind='dark', dirt=.3), axis='x') for a in (-1, 1) for b in (-1, 1)]; [M.screw(.0034, (.098 + a * .017, b * .020, z + .0275), dict(kind='dark', dirt=.3)) for a in (-1, 1) for b in (-1, 1)]; M.lathe([(.016, 0), (.016, .004), (.0135, .006), (0, .006)], A, at=(.098, 0, z + .0285), n=36, b=.0006); M.cyl(.0062, .006, (.075, 0, z + .034), K, n=24, b=.0015)
    xs = .098; M.lathe([(.024, z - .024), (.024, z - .038), (.014, z - .040), (.012, z - .048)], A, at=(xs, 0, 0), n=44, b=.0006)
    M.part_node('disc', (xs, 0, .008)); M.lathe([(.006, .0062), (.022, .0062), (.028, .0088), (.060, .0088), (.0625, .0080), (.0625, .0054), (.060, .0046), (.030, .0046), (.022, .0024), (.006, .0024)], W, at=(xs, 0, 0), n=80, b=.0004); M.lathe([(.0165, .0062), (.0165, .0108), (.013, .0118)], S, at=(xs, 0, 0), n=36, b=.0004); M.lathe([(.0155, .0030), (.0155, -.0015), (.013, -.0025), (0, -.0025)], S, at=(xs, 0, 0), n=36, b=.0004, cut=[M.cyl(.0022, .02, (xs + .0095 * math.cos(a), .0095 * math.sin(a), 0), None, tool=True, n=12) for a in (0, pi)]); M.root()
    PL_ = dict(kind='flat', c='#c9c4b4', r=.6); INK = dict(kind='flat', c='#1a1a1a', r=.6)
    M.ring([(.0290, .0089), (.0290, .0092), (.0455, .0092), (.0455, .0089)], PL_, at=(xs, 0, 0), n=72, b=0); M.ring([(.0400, .00925), (.0400, .0094), (.0452, .0094), (.0452, .00925)], dict(kind='flat', c='#a3241c', r=.6), at=(xs, 0, 0), n=72, b=0)
    for i, ch in enumerate('115 x 3 x 22   A 24 R   13 300 rpm   '): q = rad(60 - i * 9.4); M.text(ch, .0052, (xs + .0345 * math.cos(q), .0345 * math.sin(q), .0093), INK, rot=(0, 0, math.degrees(q) - 90), d=.0001) if ch != ' ' else None
    [M.box((.040, .0008, .016), (.026, s * .0353, z + .002), dict(kind='flat', c='#1a1b1c', r=.45), b=.0003) for s in (-1, 1)]; [M.text(t_, h_, (.026, s * .0359, z + dz), PL_, rot=(90, 0, 0 if s < 0 else 180), d=.0002) for s in (-1, 1) for t_, h_, dz in (('115 mm', .0062, .0055), ('850 W  11 000/min', .0036, -.0015))]
    # guard covers the rear half
    pr = [(.026, .0285), (.028, .0300), (.0655, .0300), (.0690, .0270), (.0690, .0010), (.0675, .0010), (.0675, .0260), (.0650, .0285)]; N = 44; M.loft([[(xs + r * math.cos(a), r * math.sin(a), h - .006) for r, h in pr] for a in [rad(82) + rad(196) * i / N for i in range(N + 1)]], dict(kind='paint', c='#26282a', r=.42, wear=.4, dirt=.5, er=.003), b=.0004)
    # side handle and cord
    M.push((.090, -.030, z), (180, 0, 0), 'y'); H = dict(kind='plastic', c='#1b1c1d', r=.5, dirt=.6, dust=.1); M.cyl(.0055, .02, (0, 0, .0), S); M.lathe([(.012, .006), (.021, .009), (.023, .014), (.019, .019), (.0150, .028), (.0155, .05), (.0165, .075), (.0155, .10), (.0170, .115), (.0165, .122), (.010, .126), (0, .1265)], H, n=48); [M.torus(.0158 + .0004 * math.sin(i), .0010, (0, 0, .036 + i * .008), H, n=40, m=6) for i in range(9)]; M.pop()
    M.tube([(-.172, 0, z), (-.186, 0, z), (-.200, 0, z), (-.222, 0, z - .002)], [.0095, .0085, .0072, .0058], K, n=20); c = curve([(-.215, 0, z - .001), (-.25, .003, z - .010), (-.285, .015, .012), (-.30, .055, .0036), (-.26, .105, .0036), (-.19, .098, .0036), (-.175, .135, .0036), (-.21, .165, .0036)], 8); M.tube(c, .0036, dict(kind='rubber', c='#202021', dirt=.6), n=12)
    M.box((.026, .012, .006), (-.032, 0, z + .0305), K, b=.0022, rot=(0, -2, 0))

def yl(M): return -.1083   # outer face of the clutch cover

def chainsaw(M):
    O = dict(kind='plastic', c='#c23a12', r=.34, grain=1., dirt=.7, dust=.25, fade=.15); K = dict(kind='plastic', c='#202123', r=.52, dirt=.65, dust=.3); BR = dict(kind='steel', c='#c0bfbb', r=.33, dirt=.7, brush=1., rust=.06); S = dict(kind='steel', c='#8e8c87', r=.38, dirt=.8); DK = dict(kind='dark', c='#3a3835', dirt=.7); z = .105
    shell(M, [(-.115, 0, z, .100, .100, 5), (-.108, 0, z, .125, .130, 5), (-.05, 0, z + .004, .140, .150, 5), (.03, 0, z + .002, .142, .152, 5), (.075, 0, z - .004, .134, .138, 5), (.092, 0, z - .008, .110, .112, 4)], O)
    shell(M, [(-.095, 0, z + .075, .080, .020, 4), (-.085, 0, z + .082, .100, .040, 4), (-.02, 0, z + .092, .104, .046, 4), (.035, 0, z + .080, .098, .036, 4), (.050, 0, z + .068, .08, .02, 4)], K); M.lathe([(.017, 0), (.018, .003), (.018, .010), (.015, .013), (0, .013)], K, at=(-.028, 0, z + .115), n=32, b=.001)
    # seams, screws, caps, stop switch, choke knob, vents and a warning label
    GP = dict(kind='flat', c='#0a0a0a', r=.95); LB = dict(kind='flat', c='#d9d6cc', r=.45)
    for zz in (z + .046,): M.box((.176, .1455, .0016), (-.012, 0, zz), GP, b=.0002)
    [M.box((.0030, .003, .030), (-.108 + i * .009, .0655, z + .020), GP, b=.0008) for i in range(5)]
    for x, t in ((-.072, 'f'), (.052, 'o')): M.push((x, .052, z + .050), (-28, 0, 0)); M.lathe([(.0185, 0), (.0195, .003), (.0195, .012), (.0165, .016), (0, .016)], K, n=36, b=.0012); [M.box((.0025, .003, .010), (.0195 * math.cos(q), .0195 * math.sin(q), .008), K, rot=(0, 0, math.degrees(q)), b=.0008) for q in [2 * pi * i / 14 for i in range(14)]]; M.box((.026, .004, .005), (0, 0, .0175), K, b=.0015); M.pop()
    M.box((.013, .016, .010), (-.098, -.034, z + .078), dict(kind='plastic', c='#b01c16', dirt=.5), b=.003); M.cyl(.0065, .022, (-.104, .030, z + .070), K, axis='x', b=.0015, n=20)
    M.box((.052, .0006, .022), (.030, -.0716, z + .040), LB, b=.0002) if False else None
    M.extr([(0, 0), (.020, 0), (.010, .0175)], .0005, dict(kind='flat', c='#e0b514', r=.4), at=(-.045, yl(M), .131), rot=(90, 0, 0), b=.0001); M.text('!', .0125, (-.035, yl(M) - .0002, .1365), dict(kind='flat', c='#111111'), rot=(90, 0, 0), d=.0003); M.box((.050, .0005, .0165), (-.004, yl(M), .1395), LB, b=.0001); [M.box((.040 - .006 * i, .0003, .0016), (-.007 - .003 * i, yl(M) - .0004, .1445 - i * .0045), dict(kind='flat', c='#26282a'), b=0) for i in range(3)]
    [M.box((.0042, .004, .026), (-.082 + i * .0085, -.1075, .078), GP, b=.001) for i in range(6)]
    # recoil starter on the left (+Y), clutch cover on the right (-Y)
    M.push((-.010, .070, z), (0, 0, 0), 'y'); M.lathe([(.064, -.004), (.064, .008), (.058, .016), (.020, .020), (0, .020)], K, n=64, b=.0015); [M.box((.032, .0042, .003), (.040 * math.cos(a), .040 * math.sin(a), .0175), dict(kind='flat', c='#0a0a0a', r=.9), rot=(0, 0, math.degrees(a) + 20), b=.0008) for a in [2 * pi * i / 16 for i in range(16)]]; M.pop(); [M.screw(.0045, (x, .0745, zz), S, axis='y') for x, zz in ((-.075, .150), (.062, .150), (-.075, .058), (.060, .060))]
    M.tube([(-.035, .083, .170), (0, .083, .176), (.034, .083, .170)], [.0075, .0088, .0075], K, n=20); yb = -.082; o = [(-.10, .048), (.085, .050), (.108, .072), (.112, .118), (.080, .150), (-.06, .152), (-.10, .130)]; M.extr([(p.x, p.y) for p in fillet([(a, b, 0) for a, b in o], .022, 6, True)], .036, K, at=(0, yb - .008, 0), rot=(90, 0, 0), b=.007, seg=4); [M.hexbolt(.0085, (x, yb - .026, .098), S, axis='y', rot=(180, 0, 0)) for x in (.030, .062)]
    # bar and chain
    zb = .098; L0, L1 = .06, .475; h = .034; out = [(L0, -h), (L1 - .02, -h * .93)] + [(L1 - .02 + h * .93 * math.cos(a), h * .93 * math.sin(a)) for a in [-pi / 2 + pi * i / 20 for i in range(1, 20)]] + [(L1 - .02, h * .93), (L0, h)]; M.extr(out, .0042, BR, at=(0, yb + .004, zb), rot=(90, 0, 0), b=.0006, holes=[[(.40 + a, b) for a, b in M.circ(.004, 0, 0, 16)]]); M.text('40 cm', .0125, (.235, yb + .0018, zb + .006), DK, rot=(90, 0, 0), d=.0002); M.text('3/8  1.3 mm  56', .0075, (.235, yb + .0018, zb - .008), DK, rot=(90, 0, 0), d=.0002); [M.cyl(.0022, .0006, (L1 - .02 + .009 * math.cos(q), yb + .0017, zb + .009 * math.sin(q)), S, axis='y', n=12, b=.0002) for q in (.5, 2.6, 4.7)]; M.lathe([(.0175, 0), (.0170, .0004), (.0168, 0)], DK, at=(L1 - .02, yb + .0018, zb), axis='y', rot=(180, 0, 0), n=40)
    path = [Vector((x, 0, y)) for x, y in resample2(out + [], .0108)]; N = len(path)
    for i in range(N):
        a, b = path[i], path[(i + 1) % N]
        if a.x < .10 and b.x < .10: continue
        d = (b - a); ang = -math.degrees(math.atan2(d.z, d.x)); m_ = (a + b) / 2; M.push((m_.x, yb + .004, zb + m_.z), (0, ang, 0)); w = -1; M.box((.0102, .0014, .0068), (0, .0024 * (1 if i % 2 else -1), -.0012), DK, b=.0006, seg=1); M.box((.0098, .0014, .0066), (0, -.0024 * (1 if i % 2 else -1), -.0012), DK, b=.0006, seg=1)
        if i % 4 == 0: q = 1 if (i // 4) % 2 else -1; M.box((.0092, .0062, .0014), (0, q * .0016, -.0058), S, b=.0003, seg=1, rot=(0, 4, 0)); M.box((.0030, .0014, .0050), (.0068, q * .0026, -.0042), S, b=.0004, seg=1)
        elif i % 2 == 0: M.box((.0085, .0014, .0036), (0, 0, .0026), DK, b=.0004, seg=1)
        M.pop()
    # handles
    F = dict(kind='rubber', c='#1c1c1d', dirt=.6, dust=.2); M.tube(fillet([(.028, .078, .060), (.035, .115, .100), (.045, .108, .235), (.050, .02, .262), (.050, -.060, .245), (.040, -.078, .170)], .05, 8), .0118, F, n=20)
    M.tube(curve([(-.085, 0, .190), (-.13, 0, .208), (-.19, 0, .200), (-.245, 0, .165), (-.262, 0, .115), (-.235, 0, .070), (-.17, 0, .058), (-.095, 0, .060)], 7), 1, K, sect=superell(.036, .030, 2.8, 28), up=(0, 1, 0)); M.box((.040, .011, .018), (-.165, 0, .180), dict(K, c='#111213'), b=.004, rot=(0, 8, 0)); M.box((.055, .010, .010), (-.175, 0, .222), dict(K, c='#111213'), b=.003, rot=(0, 5, 0))
    gd = smooth_path([(.098, 0, .172), (.106, 0, .200), (.122, 0, .240), (.146, 0, .275), (.158, 0, .284)], 6); ng = len(gd)
    def guard(u, v): i = min(int(u * (ng - 1)), ng - 2); q = gd[i].lerp(gd[i + 1], u * (ng - 1) - i); w = .060 + .028 * min(1, u * 2.2) - .010 * max(0, u - .8) / .2; y = (v * 2 - 1) * w; return (q.x - .010 - .014 * (abs(v * 2 - 1) ** 2.5), y, q.z - .010 * abs(v * 2 - 1) ** 4)
    M.sheet(guard, 26, 30, K, th=.0042, bevel=.0012); [M.box((.0035, .0045, .075), (.106, y, .222), K, rot=(0, 24, 0), b=.0015) for y in (-.045, -.015, .015, .045)]; [M.cyl(.009, .008, (.090, s * .061, .176), S, axis='y', b=.001) for s in (-1, 1)]
    for i in range(4): M.extr([(0, -.006), (.018, 0), (0, .006)], .005, S, at=(.098, -.050, .068 + i * .016), rot=(90, 0, 0), b=.0006)
    [M.lathe([(.020, 0), (.021, .003), (.021, .009), (.018, .012), (0, .012)], K, at=(x, .066, zz), axis='y', n=32, b=.001) for x, zz in ((-.088, .100),)]

def resample2(P, step):
    P = [Vector((*p, 0)) for p in P]; o = []; carry = 0.
    for a, b in zip(P, P[1:] + P[:1]):
        L = (b - a).length; t = carry
        while t < L: q = a.lerp(b, t / L); o.append((q.x, q.y)); t += step
        carry = t - L
    return o

def bench_grinder(M):
    G_ = dict(kind='paint', c='#3c5a6b', r=.36, wear=.35, dirt=.65, dust=.35, peel=2.5, er=.006); K = dict(BLK, dirt=.6, dust=.3); ST = dict(kind='steel', c='#b7b6b2', r=.34, dirt=.65); W1 = dict(kind='concrete', c='#7d7a75', bump=2.2, pits=0., r=.95, dirt=.2, dust=0.); W2 = dict(W1, c='#59564f', bump=4.); z = .165
    M.loft([[(x, y, zz) for x, y in rrect(w, d, .022, 6)] for w, d, zz in [(.225, .170, 0), (.230, .175, .005), (.215, .160, .030), (.150, .110, .050), (.110, .085, .075), (.110, .085, .110)]], G_, b=.0012); [M.cyl(.012, .012, (sx * .095, sy * .068, -.004), dict(kind='rubber'), n=24, b=.002) for sx in (-1, 1) for sy in (-1, 1)]
    M.lathe([(.040, -.100), (.058, -.094), (.066, -.080), (.066, .080), (.058, .094), (.040, .100)], G_, at=(0, 0, z), axis='x', n=72, b=.0015); [M.box((.11, .0035, .005), (0, .0665 * math.cos(a), z + .0665 * math.sin(a)), G_, rot=(math.degrees(a) - 90, 0, 0), b=.0015) for a in [rad(20 + i * 10) for i in range(15)]]
    M.box((.036, .008, .030), (0, -.086, .024), K, b=.002, rot=(-22, 0, 0)); M.box((.012, .006, .018), (0, -.092, .026), dict(kind='plastic', c='#b3211a', dirt=.4), b=.002, rot=(-12, 0, 0)); M.box((.060, .0015, .026), (0, -.0672, z), dict(kind='flat', c='#c9cbc9', r=.4), b=.0004); M.text('150 mm  350 W', .0062, (0, -.0682, z), dict(kind='flat', c='#16181a'), rot=(90, 0, 0), d=.0002)
    for s, W in ((-1, W1), (1, W2)):
        M.cyl(.014, .08, (s * .125, 0, z), ST, axis='x'); M.part_node('wheel_' + 'lr'[s > 0], (s * .150, 0, z)); M.lathe([(.008, -.010), (.073, -.010), (.075, -.008), (.075, .008), (.073, .010), (.008, .010)], W, at=(s * .150, 0, z), axis='x', n=96); M.lathe([(.024, .010), (.022, .014), (.012, .015)], ST, at=(s * .150, 0, z), axis='x', rot=(0, 0, 0 if s > 0 else 180), n=40, b=.0005); M.hexbolt(.0085, (s * .164, 0, z), ST, axis='x', rot=(0, 0, 0 if s > 0 else 180), washer=False); M.root()
        # guard: hood open to the front
        N = 50; a0, a1 = rad(8), rad(262); arc = [a0 + (a1 - a0) * i / N for i in range(N + 1)]; M.loft([[(s * .150 + x * 1, r * -math.cos(a + 0.9) , z + r * math.sin(a + 0.9)) for r, x in ((.030, -.0185), (.088, -.0185), (.090, -.0165), (.090, .0165), (.088, .0185), (.052, .0185), (.052, .0168), (.0865, .0168), (.0865, -.0168), (.030, -.0168))] for a in [q - .15 for q in arc]], G_, b=.0004)
        M.box((.050, .052, .005), (s * .150, -.106, z - .012), ST, b=.001); M.tube(fillet([(s * .150 - s * .022, -.128, z - .016), (s * .150 - s * .022, -.118, z - .050), (s * .150 - s * .022, -.060, z - .062)], .012), 1, ST, sect=[(a, b) for a, b in rrect(.018, .004, .001, 2)], up=(1, 0, 0)); M.lathe([(.009, 0), (.010, .003), (.010, .010), (.008, .012), (0, .012)], K, at=(s * .150 - s * .022, -.095, z - .058), rot=(20, 0, 0), n=12, b=.001)
        M.tube(fillet([(s * .150, -.045, z + .080), (s * .150, -.075, z + .100), (s * .150, -.092, z + .095)], .01), .004, ST, n=10); M.push((s * .150, -.092, z + .094), (-32, 0, 0)); M.box((.062, .0025, .056), (0, 0, -.034), dict(glass='#d5e2dd', a=.28), b=.0006); [M.box((.070, .007, .008), (0, 0, zz), K, b=.002) for zz in (-.004, -.064)]; [M.box((.006, .007, .066), (dx, 0, -.034), K, b=.002) for dx in (-.033, .033)]; M.box((.018, .010, .016), (0, .004, .004), K, b=.002); M.lathe([(.007, 0), (.008, .003), (.008, .009), (0, .010)], K, at=(.009, .004, .004), axis='x', n=12, b=.0008); M.pop()
    M.tube(curve([(0, .08, .030), (0, .12, .022), (.03, .17, .0045), (.10, .19, .0045), (.17, .165, .0045)], 8), .0038, dict(kind='rubber', dirt=.6), n=12)

ALL = {
    cordless_drill: ('Cordless drill', 'drill driver power tool battery'),
    angle_grinder: ('Angle grinder', 'grinder disc power tool metal'),
    chainsaw: ('Chainsaw', 'saw petrol power tool wood garden'),
    bench_grinder: ('Bench grinder', 'grinder wheel power tool workshop garage'),
}
