from shared import *

ORG = '#c8481a'

def castor(M, at, r=.045, swivel=0, brake=False, S=None):
    S = S or dict(kind='galv', dirt=.6); RB = dict(kind='rubber', dirt=.7, ground=.5); M.push(at, (0, 0, swivel))
    M.box((r * 1.7, r * 1.9, .004), (0, 0, r * 2.75), S, b=.001); M.cyl(r * .55, r * .3, (0, 0, r * 2.55), S, b=.002)
    for s in (-1, 1): M.extr([(-r * .55, r * 2.4), (r * .55, r * 2.4), (r * .25 + r * .45, r * .9), (r * .45, r * .72), (r * .25, r * .9)], .003, S, at=(s * r * .42, 0, 0), rot=(90, 0, 90), b=.0008)
    M.box((r * .87, r * 1.1, .003), (0, 0, r * 2.4), S, b=.0008)
    M.lathe([(r * .3, -r * .30), (r * .92, -r * .30), (r, -r * .18), (r, r * .18), (r * .92, r * .30), (r * .3, r * .30)], RB, at=(0, r * .45, r), axis='x', n=40, b=.001); M.lathe([(r * .62, -r * .31), (r * .60, -r * .33), (r * .2, -r * .34), (r * .2, r * .34), (r * .60, r * .33), (r * .62, r * .31)], dict(kind='plastic', c='#7f8080', dirt=.7), at=(0, r * .45, r), axis='x', n=32)
    M.hexbolt(r * .16, (r * .46, r * .45, r), S, axis='x'); M.hexbolt(r * .16, (-r * .46, r * .45, r), S, axis='x', rot=(0, 0, 180))
    if brake: M.box((r * .7, r * .9, .004), (0, -r * .55, r * 1.75), dict(kind='plastic', c='#a81d16', dirt=.6), rot=(28, 0, 0), b=.0015)
    M.pop()

def workbench(M):
    PN = dict(kind='wood', t='oak_veneer_03', tint='#e2cdb0', sat=.85, r=.7, dirt=.6, dust=.15, vary=.13, ground=.2); TP = dict(PN, tint='#c4ab8a', dirt=1., dust=.3, oil=1., v=.88); PL = dict(kind='wood', t='plywood', sat=.8, tint='#f3dfc0', v=1.25, r=.75, dirt=.6, dust=.35); ST = dict(kind='galv', dirt=.5); W, D, H = 1.80, .70, .90
    knock = lambda v: Vector((v.x, v.y, v.z + .0009 * mnoise.noise(v * 23) - .004 * max(0, mnoise.noise(v * 31) - .55)))
    for i in range(5): M.box((W, .1375, .044), (M.rnd(-.002, .002), -D / 2 + .07 + i * .140, H - .022), TP, b=.004, seg=3, cuts=40, deform=knock)
    for sx in (-1, 1):
        for sy in (-1, 1): M.box((.09, .09, H - .044), (sx * (W / 2 - .12), sy * (D / 2 - .075), (H - .044) / 2), PN, b=.004, rot=(0, 0, M.rnd(-.3, .3)))
        for z in (.80, .20): M.box((.038, D - .24, .09), (sx * (W / 2 - .12), 0, z), PN, b=.003)
        for z in (.82, .78, .22, .18):
            for sy in (-1, 1): M.hexbolt(.0065, (sx * (W / 2 - .075), sy * (D / 2 - .075) + (.018 if z in (.82, .22) else -.018), z), ST, axis='x', rot=(0, 0, 0 if sx > 0 else 180))
    for sy in (-1, 1):
        for z in (.805, .20): M.box((W - .16, .036, .092), (0, sy * (D / 2 - .012 - (.0 if z > .5 else .0)), z), PN, b=.003); [M.screw(.0045, (sx * (W / 2 - .12) + dx, sy * (D / 2 + .0062), z + dx * .8), ST, axis='y', rot=(0 if sy > 0 else 180, 0, 0), kind='flat') for sx in (-1, 1) for dx in (-.022, .022)]
    M.box((W - .18, D - .06, .018), (0, 0, .256), PL, b=.001)
    # backboard with pegboard
    for sx in (-1, 1): M.box((.045, .07, .72), (sx * (W / 2 - .05), D / 2 + .012, H + .28), PN, b=.003)
    M.box((W, .018, .60), (0, D / 2 - .032, H + .32), dict(PL, v=.92, tint='#c9b08e', sat=.62), b=.001); [M.cyl(.0034, .0012, (x_, D / 2 - .0412, z_), dict(kind='flat', c='#140f0b', r=.95), axis='y', n=6, b=0) for x_ in [-.85 + .05 * i for i in range(35)] for z_ in [H + .05 + .05 * j for j in range(11)] if abs(z_ - H - .43) > .035]; M.box((W + .02, .14, .022), (0, D / 2 - .02, H + .651), PN, b=.003)
    for s in (-1, 1): M.box((.06, .0022, .06), (s * .6, D / 2 - .0425, H + .10), ST, b=.0005) if False else None
    # tool rail with holes and hung hooks
    M.box((W - .3, .016, .055), (0, D / 2 - .049, H + .43), dict(PN, tint='#e8d2b4'), b=.003)
    for i in range(9):
        x = -.62 + i * .155; M.tube(fillet([(x, D / 2 - .055, H + .425), (x, D / 2 - .085, H + .425), (x, D / 2 - .085, H + .452)], .008), .0022, ST, n=8)
    M.part_node('drawer', (0, -D / 2, .80)); M.box((.46, .020, .078), (-.42, -D / 2 - .012, .806), dict(PN, tint='#e6cdac'), b=.003); M.box((.42, .40, .012), (-.42, -.13, .775), PL, b=.001); M.tube(fillet([(-.47, -D / 2 - .022, .806), (-.47, -D / 2 - .048, .806), (-.37, -D / 2 - .048, .806), (-.37, -D / 2 - .022, .806)], .012), .005, dict(kind='dark', dirt=.4)); M.root()

def bench_vice(M):
    P = dict(kind='paint', c='#1d4a86', r=.35, wear=.62, rust=.4, dirt=.7, dust=.3, peel=3., er=.008); S = dict(kind='steel', c='#b9b8b4', r=.3, dirt=.7, dust=.05, rust=.1); D_ = dict(kind='dark', dirt=.5)
    M.lathe([(.088, 0), (.088, .014), (.080, .020), (.066, .024), (.066, .034)], P, n=64, b=.002)
    for a in (pi / 2, pi * 7 / 6, pi * 11 / 6): M.push((.088 * math.cos(a), .088 * math.sin(a), 0), (0, 0, math.degrees(a))); M.extr([(x, y) for x, y in rr((-.03, .012), .017)], .014, P, at=(0, 0, .007), b=.002); M.hexbolt(.0085, (.011, 0, .014), D_); M.pop()
    M.lathe([(.064, .034), (.064, .046), (.056, .054), (.050, .066)], P, n=64, b=.002)
    # fixed body along Y, jaws near y = -.02
    bodyloft(M, [(-.145, 0, .100, .072, .062, 6), (-.12, 0, .100, .080, .070, 6), (-.03, 0, .102, .080, .074, 6), (.012, 0, .108, .086, .086, 8), (.026, 0, .108, .086, .086, 8)], P, rot=(0, 0, -90), b=.001)
    M.loft([[(x, y - .026, z) for x, y in rrect(w, d, .010, 4)] for w, d, z in [(.080, .05, .12), (.096, .042, .150), (.125, .040, .165), (.127, .040, .196), (.122, .034, .201)]], P, b=.001)
    M.box((.122, .058, .012), (0, .05, .139), P, b=.004); M.box((.075, .062, .014), (0, .062, .143), dict(S, dirt=.4), b=.002)
    M.part_node('slide', (0, -.05, .1)); y = -.075
    M.box((.046, .150, .040), (0, -.040, .100), dict(S, r=.38), b=.003)
    M.loft([[(x, yy + y - .012, z) for x, yy in rrect(w, d, .010, 4)] for w, d, z in [(.070, .055, .068), (.080, .062, .085), (.080, .060, .125), (.096, .048, .150), (.125, .042, .165), (.127, .042, .196), (.122, .036, .201)]], P, b=.001)
    for yy, s in ((-.0470, 1), (-.0640, -1)):
        M.box((.124, .0075, .030), (0, yy, .183), dict(S, r=.42), b=.0008); [M.screw(.0050, (x, yy - s * -.0036 * -1, .183), D_, axis='y', rot=(180 if s > 0 else 0, 0, 0), kind='flat') for x in (-.038, .038)]
        for i in range(30): M.box((.0011, .0006, .029), (-.058 + i * .004, yy - s * .0038, .183), D_, rot=(0, 28, 0), b=0)
    M.lathe([(.026, 0), (.026, .012), (.020, .018), (.020, .034), (.0165, .038)], S, at=(0, y - .042, .100), axis='y', rot=(180, 0, 0), n=40, b=.0012); 
    yb = y - .068; M.push((0, yb, .100), (0, 34, 0)); M.cyl(.0055, .215, (.018, 0, 0), S, axis='x'); [M.lathe([(.0052, -.009), (.0095, -.0075), (.0105, 0), (.0095, .0075), (.005, .009)], S, at=(.018 + s * .108, 0, 0), axis='x', n=28, b=.001) for s in (-1, 1)]; M.pop(); M.root()
    M.cyl(.0085, .16, (0, .05, .100), dict(S, r=.4), axis='y'); M.tube([(.036, .030, .052), (.082, .06, .052), (.130, .075, .052)], .005, S, n=12); M.ball(.0085, (.133, .076, .052), S)

def drawer_front(M, x0, x1, y, z0, z1, mat, S, pull=True):
    w, h = x1 - x0, z1 - z0; M.box((w, .020, h), ((x0 + x1) / 2, y, (z0 + z1) / 2), mat, b=.003, seg=3)
    if pull: M.extr([(0, 0), (-.017, .004), (-.021, .013), (-.018, .019), (-.014, .018), (-.0155, .0125), (-.010, .0085), (0, .012)], w - .03, S, at=((x0 + x1) / 2, y - .009, z1 - .026), rot=(90, 0, 90), axis='z', b=.0008)

def tool_chest(M):
    R = dict(kind='paint', c='#a3130f', r=.26, wear=.28, dirt=.45, dust=.2, peel=1.6, fade=.1, er=.006); K = dict(kind='paint', c='#17181a', r=.4, dirt=.5, dust=.3, peel=2.); S = dict(kind='steel', c='#cdccc9', r=.3, dirt=.5, brush=1.); RB = dict(kind='rubber', dirt=.15, dust=.12); W, D = .68, .46
    for sx in (-1, 1):
        for sy in (-1, 1): castor(M, (sx * (W / 2 - .07), sy * (D / 2 - .07), 0), .050, swivel=(0 if sx > 0 else 0) + M.rnd(-35, 35) * (sy < 0), brake=sy < 0)
    z0, z1 = .14, .88; [M.box((.020, D, z1 - z0), (s * (W / 2 - .010), 0, (z0 + z1) / 2), R, b=.004, seg=3) for s in (-1, 1)]; M.box((W - .03, .012, z1 - z0), (0, D / 2 - .008, (z0 + z1) / 2), R, b=.002); M.box((W, D, .022), (0, 0, z0 + .008), K, b=.004); M.box((W + .012, D + .014, .030), (0, -.002, z1 + .012), K, b=.008, seg=4); M.box((W - .05, D - .05, .006), (0, -.002, z1 + .0285), RB, b=.002)
    for i in range(28): M.box((W - .07, .0055, .0022), (0, -D / 2 + .05 + i * .0133, z1 + .0320), RB, b=.0008, seg=1)
    M.box((W - .044, D - .05, .006), (0, 0, z1 - .012), K, b=.001); y = -D / 2 + .008; z = z1 - .010; hs = [.072, .072, .072, .098, .098, .125, .145]
    for i, h in enumerate(hs):
        n = f'drawer_{i + 1}'; op = .0; M.part_node(n, (0, y, z - h / 2)); 
        if i == 2: op = .13
        M.push((0, -op, 0)); drawer_front(M, -W / 2 + .024, W / 2 - .024, y, z - h + .005, z, R, S)
        if op: M.box((W - .075, .30, .004), (0, y + .155, z - h + .016), K, b=.001); [M.box((.0025, .30, h - .024), (s * (W / 2 - .038), y + .155, z - h / 2), K, b=.0008) for s in (-1, 1)]; [M.box((.010, .30, .022), (s * (W / 2 - .030), y + .16, z - h / 2), dict(kind='galv', dirt=.6), b=.002) for s in (-1, 1)]; M.box((W - .08, .26, .002), (0, y + .15, z - h + .0195), RB, b=.0005)
        M.pop(); M.root(); z -= h
    M.tube(fillet([(W / 2 + .002, -.17, .80), (W / 2 + .055, -.17, .80), (W / 2 + .055, .17, .80), (W / 2 + .002, .17, .80)], .025), .0115, S, n=20); [M.lathe([(.021, 0), (.021, .004), (.014, .008)], S, at=(W / 2, s * .17, .80), axis='x', n=28) for s in (-1, 1)]
    M.lathe([(.0105, 0), (.0105, .003), (.008, .0045), (0, .0045)], S, at=(W / 2 - .055, y - .0095, z1 - .046), axis='y', rot=(180, 0, 0), n=28); M.box((.0016, .001, .008), (W / 2 - .055, y - .0142, z1 - .046), dict(kind='flat', c='#0b0b0b', r=.9), b=0)
    [M.box((.0012, .070, .0030), (W / 2 + .0004, .02, .30 + i * .012), dict(kind='flat', c='#120404', r=.9), b=.0004) for i in range(8)]
    # a few things left in the open drawer
    zf = z1 - .010 - .072 * 3 + .0215; ST_ = dict(CHROME, r=.2); M.push((0, -.13, zf))
    for i, (x_, l_) in enumerate(((-.22, .15), (-.185, .13), (-.15, .115), (-.118, .10))): M.box((.011, l_, .005), (x_, -.115, .0035), ST_, b=.0015); M.lathe([(.0065, 0), (.0115, 0), (.0115, .008), (.0065, .008)], ST_, at=(x_, -.115 - l_ / 2, .0002), n=24)
    for i in range(9): r_ = .0085 + i * .0009; M.lathe([(0, 0), (r_, 0), (r_, .028), (r_ * .72, .0285), (r_ * .70, .018), (0, .018)], ST_, at=(-.04 + i * .028, -.09, .001), n=28, b=.0005)
    M.pop()

def metal_toolbox(M):
    R = dict(kind='paint', c='#a81b15', r=.3, wear=.62, rust=.55, dirt=.6, dust=.25, peel=2., er=.006); S = dict(kind='steel', c='#c6c5c1', r=.28, dirt=.65, rust=.15); K = dict(BLK, r=.55); W, D, H = .48, .215, .165
    M.loft([[(x, y, z) for x, y in rrect(W + g, D + g, .012, 5)] for z, g in [(0, -.010), (.004, -.002), (.012, 0), (.10, 0), (.104, .003), (.110, .003), (.114, 0), (H, 0)]], R, b=.0008, caps=(True, False)); M.box((W - .004, D - .004, .003), (0, 0, H - .004), dict(kind='dark'), b=.0005)
    for s in (-1, 1): M.box((W * .8, .004, .012), (0, s * D / 2, .050), R, b=.0018, seg=3); M.box((W * .8, .004, .012), (0, s * D / 2, .078), R, b=.0018, seg=3)
    M.part_node('lid', (0, D / 2, H)); arch = [(-D / 2 - .003, 0), (D / 2 + .003, 0), (D / 2 + .003, .026), (D / 2 - .022, .062), (.034, .084), (-.034, .084), (-D / 2 + .022, .062), (-D / 2 - .003, .026)]; P = [(p.x, p.y) for p in fillet([(x, y, 0) for x, y in arch], [0, 0, .02, .02, .02, .02, .02, .02], 5)]
    M.extr(P, W + .008, R, at=(0, 0, H + .001), axis='z', rot=(90, 0, 90), b=.0035, seg=3); M.box((W + .012, D + .014, .010), (0, 0, H + .006), R, b=.003, seg=3)
    for s in (-1, 1): M.extr([(x * .76, y * .74 + .007) for x, y in P], .003, R, at=(s * (W / 2 + .005), 0, H + .001), rot=(90, 0, 90), b=.0014)
    z = H + .085; M.box((.22, .040, .006), (0, 0, z + .001), R, b=.002)
    for s in (-1, 1): M.extr([(-.020, 0), (.020, 0), (.011, .022), (-.011, .022)], .012, S, at=(s * .078, 0, z + .002), rot=(90, 0, 90), b=.0015); M.cyl(.0045, .020, (s * .078, 0, z + .016), S, axis='x')
    M.tube(fillet([(-.078, 0, z + .016), (-.074, 0, z + .050), (.074, 0, z + .050), (.078, 0, z + .016)], .018), .0040, S); M.tube([(-.045, 0, z + .050), (-.040, 0, z + .050), (0, 0, z + .0505), (.040, 0, z + .050), (.045, 0, z + .050)], [.0085, .0105, .0112, .0105, .0085], K, n=24)
    M.root()
    for s in (-1, 1):
        x = s * .145; M.box((.036, .0035, .034), (x, -D / 2 - .003, H - .030), S, b=.001); M.box((.030, .003, .044), (x, -D / 2 - .0085, H - .002), S, b=.001, rot=(-4, 0, 0)); M.cyl(.0042, .034, (x, -D / 2 - .0075, H - .022), S, axis='x'); M.tube(fillet([(x - .013, -D / 2 - .008, H + .012), (x - .013, -D / 2 - .0095, H + .034), (x + .013, -D / 2 - .0095, H + .034), (x + .013, -D / 2 - .008, H + .012)], .004), .0016, S, n=8); M.box((.030, .010, .004), (x, -D / 2 - .008, H + .032), S, b=.001); [M.rivet(.0026, (x + dx, -D / 2 - .0048, H - .040), S, axis='y', rot=(180, 0, 0)) for dx in (-.011, .011)]
    M.pipe(.004, .0022, W * .92, (0, D / 2 + .008, H + .002), S, axis='x', n=16)

def step_ladder(M):
    A = dict(kind='steel', c='#c3c6c8', r=.36, brush=1., dirt=.55, dust=.15); P = dict(kind='plastic', c='#c23a14', r=.48, dirt=.6, dust=.2); K = dict(kind='rubber', dirt=.7, ground=.6); BT_ = dict(kind='galv', dirt=.5); H = 1.72; a = 15.5; t = math.tan(rad(a))
    def ch(w, d, th): return [(-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, -d / 2 + th), (-w / 2 + th, -d / 2 + th), (-w / 2 + th, d / 2 - th), (w / 2, d / 2 - th), (w / 2, d / 2), (-w / 2, d / 2)]
    hw = lambda z: .255 - .055 * z / H
    for s in (-1, 1):
        f0, f1 = Vector((s * hw(0), -.46, .02)), Vector((s * hw(H), -.46 + t * H, H)); sec = [(x * -s, y) for x, y in ch(.026, .072, .0022)]
        M.tube([f0, f1], 1, A, sect=sec, up=(0, 1, 0), b=.0008); r0, r1 = Vector((s * .275, .50, .02)), Vector((s * .215, .07, H - .10)); M.tube([r0, r1], 1, A, sect=[(x * -s, y) for x, y in ch(.022, .040, .002)], up=(0, 1, 0), b=.0008)
        M.box((.036, .090, .045), (f0.x, f0.y + .004, .0225), K, b=.006, seg=3, rot=(-a, 0, 0)); M.box((.034, .056, .045), (r0.x, r0.y - .003, .0225), K, b=.006, seg=3, rot=(12, 0, 0))
        # spreader
        zf, zr = .78, .78; pf, pr = f0.lerp(f1, (zf - .02) / (H - .02)), r0.lerp(r1, (zr - .02) / (H - .12)); mid = (pf + pr) / 2 + Vector((0, 0, -.012))
        for q0, q1 in ((pf, mid), (mid, pr)): M.tube([q0 + Vector((s * .016, 0, 0)), q1 + Vector((s * .016, 0, 0))], 1, BT_, sect=[(x, y) for x, y in rrect(.003, .018, .001, 2)], up=(0, 0, 1))
        [M.rivet(.0065, (q.x + s * .0175, q.y, q.z), BT_, axis='x', rot=(0, 0, 0 if s > 0 else 180)) for q in (pf, mid + Vector((s * .0, 0, 0)), pr)]
    for i in range(6):
        z = .24 + i * .247; y = -.46 + t * (z - .02); w = hw(z) - .012; M.box((2 * w, .088, .0025), (0, y, z), A, b=.0006)
        for k in range(9): M.box((2 * w, .0028, .0024), (0, y - .038 + k * .0095, z + .0020), A, b=.0008, seg=1)
        for d in (-1, 1): M.box((2 * w, .0025, .024), (0, y + d * .0428, z - .011), A, b=.0006); [M.rivet(.0050, (s * (hw(z) + .0125), y + d * .022, z - .010), BT_, axis='x', rot=(0, 0, 0 if s > 0 else 180)) for s in (-1, 1)]
    for z, k in ((.32, 1), (.95, 1), (1.45, 1)): q = Vector((0, .50, .02)).lerp(Vector((0, .07, H - .10)), (z - .02) / (H - .12)); w = .275 - .06 * z / H; M.box((2 * w, .003, .034), (0, q.y + .012, z), A, b=.0008); [M.rivet(.005, (s * (w - .010), q.y + .0138, z), BT_, axis='y') for s in (-1, 1)]
    yt = -.46 + t * H; M.loft([[(x, y + yt + .035, z) for x, y in rrect(w, d, .03, 6)] for w, d, z in [(.425, .20, H - .045), (.435, .215, H - .035), (.435, .215, H + .004), (.425, .205, H + .010), (.385, .165, H + .010), (.380, .16, H + .004)]], P, b=.001); [M.cyl(.016, .0012, (x, yt + .035 + y, H + .0045), dict(P, c='#5e1c0a'), n=24, b=.0002) for x in (-.13, 0, .13) for y in (-.045, .045)]
    LB = dict(kind='flat', c='#d8d5cb', r=.45); s = 1; a_ = lambda zz: -.46 + t * (zz - .02)
    M.push((hw(.95) + .0142, a_(.95), .95), (-a, 0, 0)); M.push((0, 0, 0), (0, -1.8, 0)); M.box((.0004, .046, .19), (0, 0, 0), LB, b=0); M.box((.0004, .046, .040), (.0003, 0, .072), dict(kind='flat', c='#cf8a12', r=.45), b=0); [M.box((.0003, .034 - .008 * (i % 3 == 2), .0028), (.0004, -.002, .040 - i * .0105), dict(kind='flat', c='#2a2b2c'), b=0) for i in range(12)]; M.text('MAX 150 KG', .0068, (.0006, 0, .072), dict(kind='flat', c='#141414'), rot=(90, 0, 90), d=.0002); M.pop(); M.pop()

def sawhorse(M):
    W = dict(kind='wood', t='oak_veneer_03', tint='#dcb98a', r=.72, dirt=.65, dust=.25, vary=.14, grey=.3, ground=.4, rain=0., oil=.8); PL = dict(kind='wood', t='plywood', v=1.3, tint='#f3d2a0', r=.75, dirt=.6); S = dict(kind='galv', dirt=.6, rust=.2); H = .74
    nk = lambda v: Vector((v.x, v.y, v.z - (.010 * max(0, mnoise.noise(Vector((v.x * 40, 3, 0))) - .35) if v.z > .035 else 0)))
    M.box((1.00, .045, .095), (0, 0, H - .0475), W, b=.003, cuts=60, deform=nk)
    for sx in (-1, 1):
        for sy in (-1, 1): M.push((sx * .40, sy * .030, H - .006), (sy * 16.5, sx * -7.5, 0)); M.box((.090, .040, .75), (0, 0, -.375), W, b=.003, seg=2); [M.screw(.0048, (dx, sy * .0202, dz), S, axis='y', rot=(0 if sy > 0 else 180, 0, 0), kind='flat') for dx, dz in ((-.022, -.035), (.022, -.065), (-.020, -.10))]; M.pop()
        M.extr([(-.062, H - .10), (.062, H - .10), (.135, H - .345), (-.135, H - .345)], .015, PL, at=(sx * .407 + sx * .026 * 0, 0, 0), rot=(90, 0, 90), b=.001) if False else M.box((.013, .245, .085), (sx * .478, 0, H - .36), W, b=.002, rot=(0, sx * -7.5, 0))
        [M.screw(.0045, (sx * .4865, y, H - .36 + dz), S, axis='x', rot=(0, 0, 0 if sx > 0 else 180), kind='flat') for y in (-.10, .10) for dz in (-.018, .018)]
    M.box((.72, .040, .060), (0, 0, .26), W, b=.003) if False else [M.box((.86, .020, .070), (0, s * .142, .30), W, b=.002, rot=(s * 16.5, 0, 0)) for s in (-1, 1)]

def jerrycan(M):
    G_ = dict(kind='paint', c='#3d4a2c', r=.45, wear=.55, rust=.7, dirt=.65, ground=.35, dust=.3, peel=2., er=.008); S = dict(kind='dark', c='#3b3a36', dirt=.6, rust=.3); D, W, H = .165, .345, .445
    P = [(p.x, p.y) for p in fillet([(-W / 2, 0, 0), (W / 2, 0, 0), (W / 2, H * .82, 0), (W / 2 - .075, H, 0), (-W / 2, H, 0)], [.04, .04, .05, .04, .04], 7, True)]
    c = Vector((0, H / 2)); 
    def ring(k, y, q=0): return [(x * k, y, H / 2 + (z - H / 2) * (1 - (1 - k) * W / H) + q) for x, z in P]
    for s in (-1, 1):   # two pressed halves with the X embossing
        R = [ring(1.0, 0), ring(1.0, s * D * .36), ring(.985, s * D * .44), ring(.955, s * D * .485), ring(.90, s * D * .5), ring(.80, s * D * .5), ring(.775, s * D * .47), ring(.755, s * D * .46), ring(.5, s * D * .46), ring(.25, s * D * .46), ring(.02, s * D * .46)]
        M.loft(R, G_, caps=(False, True), b=0)
        for a in (-1, 1):
            p = [Vector((a * -.118, s * D * .462, .095)), Vector((a * .118, s * D * .462, .355))]; M.tube([p[0], p[0].lerp(p[1], .06), p[0].lerp(p[1], .5), p[0].lerp(p[1], .94), p[1]], [.3, .95, 1, .95, .3], G_, sect=[(.019 * x, .0065 * y) for x, y in superell(2, 2, 2.4, 20)], up=(0, 1, 0))
    M.tube([(x * 1.012, 0, H / 2 + (z - H / 2) * 1.010) for x, z in P], .0045, G_, n=8, closed=True, sect=[(-.0022, -.005), (.0022, -.005), (.0022, .005), (-.0022, .005)], up=(0, 1, 0)) if False else M.loft([[(x * k, y, H / 2 + (z - H / 2) * (1 + (k - 1) * W / H)) for x, z in P] for k, y in ((.99, -.0022), (1.030, -.0018), (1.030, .0018), (.99, .0022))], G_, caps=(False, False))
    M.text('FUEL  20 L', .026, (0, -D / 2 * .925, .052), G_, rot=(90, 0, 0), d=.0022); M.text('1986', .014, (-.095, -D / 2 * .925, .225), G_, rot=(90, 0, 0), d=.0016)
    for y in (-.048, 0, .048): M.tube(fillet([(-W / 2 + .045, y, H - .006), (-W / 2 + .055, y, H + .034), (.055, y, H + .034), (.066, y, H - .006)], .018), .0078, G_, n=14)
    # pouring spout and cam lid
    M.push((W / 2 - .040, 0, H - .030), (0, 42, 0)); M.lathe([(.030, 0), (.028, .022), (.030, .024), (.030, .030)], G_, n=40, b=.001); M.lathe([(.034, .029), (.035, .031), (.035, .041), (.031, .045), (.015, .048), (0, .048)], G_, n=40, b=.001)
    for s in (-1, 1): M.extr([(-.040, .0), (-.022, -.004), (.030, .034), (.030, .046), (-.022, .050)], .0035, S, at=(0, s * .037, 0), rot=(90, 0, 0), b=.0008); M.cyl(.0055, .006, (-.008, s * .040, .030), S, axis='y')
    M.box((.014, .078, .0035), (.030, 0, .046), S, b=.001); M.box((.060, .024, .0035), (-.010, 0, .054), S, b=.0012, rot=(0, -5, 0)); M.pop()

def paint_can(M):
    T = dict(kind='steel', c='#cfcfcc', r=.24, brush=.4, dirt=.5, dust=.05, rust=.05); LB = dict(kind='flat', c='#e6e3da', r=.45, dirt=.5); BL = dict(kind='flat', c='#25577a', r=.14, dirt=0, dust=0); W = dict(kind='wood', t='ash_veneer', tint='#e0b27a', varnish=.7, r=.4, dust=0.); BR = dict(kind='wood', t='ash_veneer', tint='#30241a', r=.8, dust=0., bump=3.)
    M.lathe([(.0815, .004), (.0850, .0), (.0868, .003), (.0850, .007), (.0835, .009), (.0835, .183), (.085, .186), (.0866, .190), (.085, .194), (.0800, .1945), (.0780, .189), (.0725, .189), (.0720, .193), (.0705, .193), (.0705, .12)], T, n=96, caps=(True, False)); M.cyl(.0712, .003, (0, 0, .150), BL, n=72)
    M.lathe([(.0836, .018), (.0838, .019), (.0838, .172), (.0836, .173)], LB, n=96, caps=(False, False)); M.sheet(lambda u, v: (.0841 * math.sin((v - .5) * 1.7), -.0841 * math.cos((v - .5) * 1.7), .040 + .11 * u), 2, 28, dict(kind='flat', c='#25577a', r=.42), th=.0002)
    for i, (t, sz, zz) in enumerate((('SATIN', .024, .122), ('Harbour Blue', .0135, .094), ('1 L', .016, .060))):
        o = M.text(t, sz, (0, 0, 0), dict(kind='flat', c='#eeeae0', r=.42), rot=(90, 0, 0), d=.0002); [setattr(v, 'co', Vector((.08435 * math.sin(v.co.x / .0843), -.08435 * math.cos(v.co.x / .0843) + (v.co.y), v.co.z + zz))) for v in o.data.vertices]
    WT, NV = dict(kind='flat', c='#e4e0d6', r=.42), dict(kind='flat', c='#1b3f58', r=.42)
    def wrap(t, sz, a, zz, m):
        o = M.text(t, sz, (0, 0, 0), m, rot=(90, 0, 0), d=.0002)
        for v in o.data.vertices: q = v.co.x / .0843 + a; v.co = Vector((.08435 * math.sin(q), -.08435 * math.cos(q) + v.co.y, v.co.z + zz))
    band = lambda a0, a1, z0, z1, m, r=.08425: M.sheet(lambda u, v: (r * math.sin(a0 + (a1 - a0) * v), -r * math.cos(a0 + (a1 - a0) * v), z0 + (z1 - z0) * u), 1, max(2, int((a1 - a0) * 16)), m, th=.0002)
    band(-.85, .85, .1375, .1395, WT); band(-.85, .85, .0475, .0490, WT); wrap('interior wood and metal', .0058, 0, .080, WT); wrap('water based   touch dry 1 h   recoat 4 h', .0036, 0, .0435, WT)
    # back label: directions and bar code
    for i in range(13): band(1.15, 1.15 + (.62 if i % 5 else .38) - .05 * (i % 3), .146 - i * .0052, .1472 - i * .0052, NV, .0841)
    x_ = 1.18
    for i in range(26): w_ = (.006, .012, .009, .018)[(i * 7 + i // 3) % 4]; band(x_, x_ + w_ * .6, .045, .068, dict(kind='flat', c='#17181a', r=.42), .0841); x_ += w_ + .008
    # drips over the rim
    for a, l, r in ((-.62, .058, .0056), (-.52, .026, .0042), (-.35, .092, .0060), (-.27, .034, .0046), (-.12, .015, .0038)):
        c, s = math.cos(a), math.sin(a); M.tube([(c * q, s * q, z) for q, z in ((.0705, .186), (.0735, .1925), (.080, .1965), (.0868, .1925), (.0868, .186), (.0846, .178), (.0842, .178 - l * .5), (.0846, .178 - l * .93), (.0842, .178 - l))], [r * .8, r, r, r * .9, r * .8, r * .7, r * .62, r * .95, r * .4], BL, n=12)
    for s in (-1, 1): M.lathe([(.011, 0), (.011, .003), (.006, .005), (.0045, .010), (0, .011)], T, at=(s * .083, 0, .160), axis='x', rot=(0, 0, 0 if s > 0 else 180), n=24)
    M.part_node('handle', (0, 0, .160)); M.tube([(.092 * math.cos(a), .098 * math.sin(a) * .97, .160 - .092 * math.sin(a) * .22) for a in [pi * i / 30 for i in range(31)]], .0017, T, n=10); M.root()
    M.part_node('brush', (.02, -.12, .01)); M.push((.03, -.155, .0125), (0, 0, 14)); M.tube([(q, 0, z) for q, z in ((-.135, 0), (-.130, 0), (-.11, 0), (-.08, 0), (-.05, 0), (-.03, 0), (-.012, 0))], [.45, .85, 1.0, .78, .72, 1.1, 1.25], W, sect=[(.0125 * x, .0082 * y) for x, y in superell(2, 2, 2.4, 28)], up=(0, 0, 1)); M.box((.030, .046, .0155), (.003, 0, 0), T, b=.003, seg=3); [M.rivet(.0018, (x, y, .0076), T) for x in (-.006, .010) for y in (-.017, .017)]
    r = M.r
    for i in range(420):
        y, z = r.uniform(-.0215, .0215), r.uniform(-.0062, .0062); L = .052 + r.uniform(-.004, .002) - .2 * abs(y) * .4; M.tube([(.015, y, z), (.017 + L * .55, y * 1.03, z * .95), (.017 + L, y * 1.02 + r.uniform(-.001, .001), z * .6)], [.0007, .0007, .0004], BL if L > .0502 and i % 3 else BR, n=4)
    M.loft([[(.014 + .050 * t, y * (1 + .10 * math.sin(pi * t)), z * (1 - .35 * t)) for y, z in superell(.0425, .0120, 4, 48)] for t in (0, .25, .5, .75, 1)], BR)
    M.loft([[(.050 + .016 * t, y * k, z * k) for y, z in superell(.043, .0125 - .003 * t, 3, 28)] for t, k in ((0, .9), (.2, 1.02), (.7, 1.02), (1, .86))], BL); M.pop(); M.root()

def cable_reel(M):
    O = dict(kind='plastic', c='#cc3f12', r=.45, dirt=.6, dust=.2); K = dict(BLK, r=.5); CB = dict(kind='plastic', c='#d0520f', r=.42, grain=.3, dirt=.75, fade=.3); S = dict(kind='galv', dirt=.5); R = .135; z = .175
    # tubular stand
    for s in (-1, 1): M.tube(fillet([(s * .085, -.13, .012), (s * .085, .13, .012), (s * .085, .035, .20), (s * .085, .030, .355), (s * .085, -.030, .355), (s * .085, -.035, .20), (s * .085, -.13, .012)], .03, 6), .0085, K, n=14, closed=False)
    for y in (-.118, .118): M.cyl(.0085, .17, (0, y, .012), K, axis='x')
    M.cyl(.0095, .18, (0, 0, .355), K, axis='x'); M.cyl(.0155, .125, (0, 0, .355), O, axis='x', b=.004)
    M.part_node('reel', (0, 0, z)); M.push((0, 0, z), axis='x')
    for s in (-1, 1): M.lathe([(q, s * h) for q, h in ((.030, .058), (.060, .058), (.066, .054), (R - .020, .054), (R - .012, .058), (R - .003, .058), (R, .055), (R, .052), (R - .004, .050), (.028, .050))], O, n=80, b=.0008, caps=(False, False) ); [M.box((.050, .009, .005), (.093 * math.cos(a), .093 * math.sin(a), s * .056), O, rot=(0, 0, math.degrees(a)), b=.002) for a in [i * pi / 4 for i in range(8)]]
    M.cyl(.055, .10, (0, 0, 0), O, n=56); M.cyl(.012, .19, (0, 0, 0), S)
    # wound cable, three layers with slight unevenness
    pts = []; cr = .0042
    for L in range(6):
        N = 11
        for j in range(N):
            for q in range(28): t = (j + q / 28) / N; w = (t - .5) * .092 * (1 if L % 2 == 0 else -1); a = 2 * pi * q / 28; rr_ = .0595 + L * cr * 1.82 + .0009 * mnoise.noise(Vector((L * 5 + j, math.cos(a) * 1.5, math.sin(a) * 1.5))); pts.append((rr_ * math.cos(a), rr_ * math.sin(a), w))
    M.tube(pts, cr, CB, n=7); M.lathe([(.022, .058), (.022, .072), (.018, .076), (0, .076)], K, n=32, b=.001); M.pop(); M.box((.010, .10, .022), (.0815, .045, z), K, b=.004, seg=3) ; M.cyl(.0095, .055, (.110, .085, z), K, axis='x', b=.003); M.root()
    # rating plate on the drum face
    M.push((.0592, 0, z), (0, 0, 0)); M.push((0, 0, 0), (90, 0, 90)); M.ring([(.034, -.0003), (.034, .0006), (.054, .0006), (.054, -.0003)], dict(kind='flat', c='#d9d6cb', r=.42), n=56, b=.0001); [M.text(ch, .0088, (.0438 * math.cos(q), .0438 * math.sin(q), .0007), dict(kind='flat', c='#17191a'), rot=(0, 0, math.degrees(q) - 90), d=.0002) for ch, q in [(ch, rad(196 - i * 9.6)) for i, ch in enumerate('25 M  230 V  UNWIND FULLY  1.5 MM2  ')] if ch != ' ']; M.pop(); M.pop()
    # sockets panel and loose tail with plug
    e = pts[-1]; p0 = Vector((e[2] * 1., 0, z)); tail = curve([(-.045, -.098, z - .04), (-.046, -.118, .09), (-.05, -.155, .02), (-.02, -.215, .0046), (.06, -.235, .0046), (.125, -.19, .0046), (.165, -.20, .0050)], 9); M.tube(tail, cr, CB, n=10)
    M.push(tail[-1], (0, 0, -14)); bodyloft(M, [(-.012, 0, .004, .010, .010), (.0, 0, .008, .016, .014), (.012, 0, .013, .034, .025), (.034, 0, .013, .038, .026), (.040, 0, .013, .036, .024)], K, 3); [M.cyl(.0024, .019, (.049, s * .0095, .013), dict(kind='steel', c='#caa45c', r=.25), axis='x', b=.0008) for s in (-1, 1)]; M.pop()

def hand_truck(M):
    F = dict(kind='paint', c='#b3231a', r=.33, wear=.42, rust=.5, dirt=.6, dust=.15, ground=.4, er=.005); K = dict(kind='rubber', dirt=.5); S = dict(kind='galv', dirt=.7, ground=.3); RB = dict(kind='rubber', dirt=.8, ground=.7, dirtc='#6e5f4c'); from d_garden import wheel
    M.tube(fillet([(-.155, .02, .06), (-.155, .02, .98), (-.155, .11, 1.13), (.155, .11, 1.13), (.155, .02, .98), (.155, .02, .06)], [0, .12, .06, .06, .12, 0], 8), .0140, F, n=20)
    for z in (.14, .40, .66, .92): M.tube(curve([(-.155, .02, z), (-.08, .052, z), (.08, .052, z), (.155, .02, z)], 6), .0095, F, n=14)
    for x in (-.055, .055): M.tube([(x, .055, .14), (x, .055, .92)], 1, F, sect=[(x_, y) for x_, y in rrect(.025, .005, .001, 2)], up=(0, 1, 0))
    M.box((.40, .205, .006), (0, -.095, .005), S, b=.0015); M.box((.40, .006, .13), (0, .008, .066), S, b=.0015); [M.extr([(0, 0), (-.13, 0), (0, .085)], .005, S, at=(s * .165, .006, .007), rot=(90, 0, 90), b=.001) for s in (-1, 1)]
    for s in (-1, 1): M.tube([(s * .155, .02, .36), (s * .150, .115, .135)], .0095, F, n=14); M.tube([(s * .150, .02, .075), (s * .150, .135, .128)], .0105, F, n=14); M.tube([(s * .062, .11, 1.13), (s * .150, .11, 1.13)], .0168, K, n=20) if False else None; M.tube([(s * .155, .078, 1.075), (s * .155, .035, 1.005)], .0172, K, n=20)
    M.cyl(.0095, .44, (0, .130, .127), S, axis='x')
    for s in (-1, 1): M.part_node(f'wheel_{"lr"[s > 0]}', (s * .205, .130, .127)); M.push((s * .205, .130, .127), (0, 0, 90)); wheel(M, (0, 0, 0), .125, .066, .062, RB, dict(kind='paint', c='#c7c5be', r=.4, dirt=.7, wear=.3), S, lugs=20); M.pop(); M.root()

def storage_shelving(M):
    P = dict(kind='galv', dirt=.45, dust=.2, rust=.08); B = dict(kind='board', dirt=.4, dust=.35); BL = dict(kind='paint', c='#c9531a', r=.4, wear=.3, dirt=.4, dust=.3, er=.004); W, D, H = 1.20, .45, 1.80; t = .0018; a = .038
    ang = [(0, 0), (a, 0), (a, t), (t, t), (t, a), (0, a)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            M.extr([((x) * -sx, (y) * -sy) for x, y in ang], H, P, at=(sx * W / 2, sy * D / 2, H / 2 + .004), b=.0004); M.box((.044, .044, .012), (sx * (W / 2 - .018), sy * (D / 2 - .018), .006), BLK, b=.003)
            K = dict(kind='flat', c='#15140f', r=.9)
            for i in range(34):
                z = .05 + i * .052; M.box((.0075, .0008, .020), (sx * (W / 2 - .021), sy * (D / 2 + .0002), z), K, b=0, seg=1); M.box((.0008, .0075, .020), (sx * (W / 2 + .0002), sy * (D / 2 - .021), z), K, b=0, seg=1)
    for z in (.12, .54, .96, 1.38, 1.78):
        for sy in (-1, 1): M.extr([(-.0, -.030), (.0016, -.030), (.0016, .014), (.020, .014), (.020, .0156), (0, .0156)], W - .012, BL, at=(0, sy * (D / 2 - .004), z - .012), rot=(90 if sy < 0 else 90, 0, 90 if sy < 0 else -90), b=.0004)
        for sx in (-1, 1): M.extr([(-.0, -.030), (.0016, -.030), (.0016, .014), (.020, .014), (.020, .0156), (0, .0156)], D - .012, BL, at=(sx * (W / 2 - .004), 0, z - .012), rot=(90, 0, 0 if sx > 0 else 180), b=.0004) if False else M.box((.0016, D - .012, .044), (sx * (W / 2 - .003), 0, z - .018), BL, b=.0005)
        M.box((W - .012, D - .012, .015), (0, 0, z + .011), B, b=.0008, cuts=6, deform=lambda v: v - Vector((0, 0, .0035 * math.cos(v.x * 2.4))))

ALL = {
    workbench: ('Workbench', 'bench garage table wood workshop'),
    bench_vice: ('Bench vice', 'vise clamp workshop garage tool'),
    tool_chest: ('Roller tool chest', 'tool cabinet drawers garage storage'),
    metal_toolbox: ('Metal toolbox', 'tool box garage storage carry'),
    step_ladder: ('Aluminium step ladder', 'ladder steps garage decorating'),
    sawhorse: ('Sawhorse', 'trestle wood workshop garage'),
    jerrycan: ('Steel jerrycan', 'fuel can petrol garage container'),
    paint_can: ('Paint tin and brush', 'paint can decorating brush garage'),
    cable_reel: ('Extension cable reel', 'extension lead cord garage power'),
    hand_truck: ('Hand truck', 'sack truck trolley dolly garage'),
    storage_shelving: ('Garage shelving', 'shelves rack storage steel garage'),
}
