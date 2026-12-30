from shared import *

def wheelbarrow(M):
    G_ = dict(kind='galv', c='#9aa09f', mud=.16, dirt=.75, ground=.3, dust=.45, rust=.22, dirtc='#5b4a38'); FR = dict(kind='paint', c='#1f5a34', r=.36, wear=.55, rust=.6, dirt=.6, ground=.7, dust=.3); RB = dict(kind='rubber', dirt=.8, ground=.8, dirtc='#6e5f4c', dust=.2); GRIP = dict(kind='plastic', c='#161616', r=.6, dirt=.5); BT = dict(kind='galv', dirt=.6)
    # tray: rounded rectangular pan, deeper toward the wheel (-Y is front/wheel... wheel at -X)
    def pan(u, v):
        t = 2 * pi * v; c, s_ = math.cos(t), math.sin(t); e = 2 / 5.5; cx, cy = math.copysign(abs(c) ** e, c), math.copysign(abs(s_) ** e, s_)
        if u < .30: k = u / .30; L, W, z = .30 * k, .21 * k, 0
        else:
            k = (u - .30) / .70; q = min(1, k / .22); ea = math.sin(q * pi / 2); fl = .035 * ea
            L = .30 + fl + .10 * k; W = .21 + fl + .075 * k; z = .235 * max(0, k - .06 + .06 * (1 - math.cos(q * pi / 2))) / .94
        x = L * cx; y = W * cy; zz = z * (1 + .22 * max(0, -cx) - .10 * max(0, cx)); x -= .07 * z / .235 * max(0, -cx)
        dent = .0062 * mnoise.noise(Vector((x * 7, y * 7, zz * 7))) * min(1, u * 3)
        return (x + dent, y + dent, zz + .335 + dent * .6)
    M.sheet(pan, 34, 88, G_, th=.0016, wrap=True)
    rim = [pan(1, i / 88) for i in range(88)]; M.tube(rim, .0072, G_, n=10, closed=True)
    # pressed ribs on the floor
    for y in (-.08, .08): M.box((.40, .018, .006), (0, y, .338), G_, b=.0028, seg=3)
    # frame: one bent tube each side joined ahead of the wheel
    path = [(.86, .27, .565), (.70, .262, .535), (.40, .225, .36), (.25, .20, .318), (-.22, .15, .318), (-.42, .085, .285), (-.735, .072, .235)]
    front = fillet(path, .09, 8); loop = front + [Vector((p.x, -p.y, p.z)) for p in reversed(front)]
    loop = fillet([*path, (-.735, -.072, .235), *[(x, -y, z) for x, y, z in reversed(path[:-1])]], [0, .1, .1, .1, .15, .1, .04, .04, .1, .15, .1, .1, .1, 0], 8)
    M.tube(loop, .0158, FR, n=18)
    for sy in (-1, 1):
        g0, g1 = Vector((.735, sy * .2635, .5418)), Vector((.868, sy * .2702, .5665)); N = 26
        M.tube([g0.lerp(g1, i / N) for i in range(N + 1)], [.0212 + (.0016 if i % 2 else 0) + (.002 if i in (0, 1) else 0) - (.005 if i == N else 0) for i in range(N + 1)], GRIP, n=20)
        leg = fillet([(.36, sy * .205, .325), (.40, sy * .235, .03), (.40, sy * .235, .014), (.22, sy * .235, .014), (.10, sy * .172, .318)], [0, .03, .03, .045, 0], 6)
        M.tube(leg, .0125, FR, n=14)
        M.box((.40, .032, .004), (-.03, sy * .162, .334), FR, b=.001)
        for x in (.12, -.17): M.hexbolt(.0065, (x, sy * .162, .332), BT, axis='x', rot=(0, 90, 0))
        M.extr([(-.03, -.03), (.03, -.03), (.022, .045), (-.022, .045)], .005, FR, at=(-.575, sy * .062, .235), rot=(90, 0, 0), b=.001)
        M.hexbolt(.0085, (-.575, sy * .0655, .205), BT, axis='y', rot=(0, 0, 0 if sy > 0 else 180))
    M.tube([(.385, -.222, .17), (.385, .222, .17)], .0105, FR, n=12)
    M.part_node('wheel', (-.575, 0, .205)); wheel(M, (-.575, 0, .205), .200, .086, .098, RB, dict(kind='paint', c='#c9a227', r=.4, wear=.5, rust=.7, dirt=.7, ground=.4), BT); M.root()

def wheel(M, at, R, w, rr, RB, RIM, BT, lugs=26):
    M.push(at, axis='y')
    pr = [(rr, -w * .30), (rr + .010, -w * .40), (R * .74, -w * .5), (R * .90, -w * .46), (R * .965, -w * .36), (R * .985, -w * .18), (R * .99, 0)]
    prof = pr + [(r, -z) for r, z in reversed(pr[:-1])]; M.ring(prof, RB, n=72)
    for i in range(lugs * 2):
        a = 2 * pi * (i / (lugs * 2)); sg = 1 if i % 2 else -1; c, s = math.cos(a), math.sin(a)
        M.box((w * .44, .0125, .010), (R * .985 * c, R * .985 * s, sg * w * .20), RB, rot=(0, 90, math.degrees(a)), b=.002)
    for q in (.80, .845): 
        for sg in (-1, 1): M.torus(R * q, .0014, (0, 0, sg * w * .488), RB, m=6, n=72)
    M.ring([(rr + .012, -w * .40), (rr + .014, -w * .43), (rr + .004, -w * .44), (rr - .004, -w * .36), (rr - .012, -w * .12), (rr - .014, 0), (rr - .012, w * .12), (rr - .004, w * .36), (rr + .004, w * .44), (rr + .014, w * .43), (rr + .012, w * .40), (rr - .001, w * .33), (rr - .008, w * .11), (rr - .010, 0), (rr - .008, -w * .11), (rr - .001, -w * .33)], RIM, n=64)
    M.lathe([(.020, .012), (rr * .45, .012), (rr * .62, .020), (rr * .8, .016), (rr - .010, .004), (rr - .010, .0), (rr * .8, .012), (rr * .62, .016), (rr * .45, .008), (.020, .008)], RIM, n=64, caps=(True, True))
    M.pipe(.021, .0085, w * 1.05, (0, 0, 0), RIM, b=.001); M.cyl(.0082, w * 1.5, (0, 0, 0), BT)
    M.tube([(rr - .006, 0, .012), (rr - .012, 0, .030), (rr - .013, 0, .040)], .0034, RB, n=10)
    M.pop()

def spade_handle(M, L, mat, K, top):
    """Shaft along +X from the origin with a D-shaped grip at the end."""
    M.tube([(0, 0, 0), (L * .3, 0, 0), (L * .7, 0, 0), (L, 0, 0)], [.0168, .0172, .0168, .0162], mat, n=28)
    o = fillet([(L - .01, 0, 0), (L + .035, .0, 0), (L + .075, .050, 0), (L + .115, .052, 0)], .03, 6)
    for s in (-1, 1): M.tube([(p.x, s * p.y, 0) for p in o], [.0145] + [.0115] * (len(o) - 2) + [.0125], top, n=18)
    M.tube([(L + .115, -.060, 0), (L + .115, -.03, 0), (L + .115, 0, 0), (L + .115, .03, 0), (L + .115, .060, 0)], [.0135, .0148, .0155, .0148, .0135], mat if top is not K else K, n=24, b=.002)
    M.pipe(.0185, .0165, .05, (L - .02, 0, 0), K, axis='x')

def garden_spade(M):
    W = dict(kind='wood', t='ash_veneer', tint='#decdb4', varnish=.35, r=.5, dirt=.6, dust=0., vary=.08); S = dict(kind='steel', c='#aeaca6', r=.38, dirt=.9, dirtc='#4a3626', mud=.42, rust=.40, dust=.15, brush=1.2); K = dict(kind='dark', c='#2a2c2e', dirt=.6, rust=.25); T = dict(kind='paint', c='#1d2321', r=.4, wear=.4, dirt=.5)
    M.push((-.30, 0, .030), (0, -1.6, 0)); spade_handle(M, .72, W, T, T)
    M.loft([[(x, y, z) for y, z in superell(w, h, 2.2, 36)] for x, w, h in curve([(.22, .040, .040), (.17, .041, .041), (.06, .044, .040), (-.01, .050, .034), (-.05, .066, .018), (-.085, .078, .008)], 4)], K, b=0); [M.rivet(.0045, (x, 0, .0205), S) for x in (.19, .10)]
    def bl(u, v):
        y = (v - .5) * 2; w = .094 - .007 * u; x = -.045 - .285 * u - .020 * u ** 6 * (1 - y * y); return (x, y * w, -.010 + .012 * y * y - .018 * math.sin(pi * u) * .5 - .010 * u - .006 * math.exp(-(y / .2) ** 2) * (1 - u))
    M.sheet(bl, 30, 24, S, th=.0022, bevel=.0004); [M.box((.020, .062, .0035), (-.043, s * .060, .0035), K, rot=(s * 4, 0, 0), b=.0016) for s in (-1, 1)]; M.pop()

def garden_fork(M):
    W = dict(kind='wood', t='ash_veneer', tint='#d3c1a6', varnish=.3, r=.55, dirt=.7, dust=0., vary=.08); S = dict(kind='dark', c='#4a4845', r=.42, dirt=.9, dirtc='#4a3626', mud=.38, rust=.40, wear=.5, dust=.15); T = dict(kind='paint', c='#1d2321', r=.4, wear=.4, dirt=.5)
    M.push((-.30, 0, .030), (0, -1.5, 0)); spade_handle(M, .72, W, T, T)
    M.loft([[(x, y, z) for y, z in superell(w, h, 2.2, 32)] for x, w, h in curve([(.20, .040, .040), (.10, .041, .041), (.02, .036, .034), (-.035, .030, .024)], 4)], S); [M.rivet(.0045, (x, 0, .0205), S) for x in (.17, .09)]
    M.tube(fillet([(-.10, -.084, 0), (-.052, -.084, 0), (-.038, 0, 0), (-.052, .084, 0), (-.10, .084, 0)], .03, 6), 1, S, sect=superell(.017, .017, 5, 20), up=(0, 0, 1))
    for y in (-.084, -.028, .028, .084):
        P = curve([(-.040 if abs(y) < .05 else -.09, y, 0), (-.13, y, -.004), (-.22, y, -.011), (-.30, y, -.016), (-.345, y, -.012), (-.362, y, -.010)], 5); n = len(P); M.tube(P, [1.] * (n - 7) + [.92, .8, .66, .5, .34, .2, .06], S, sect=superell(.0155, .0125, 3.2, 20), up=(0, 0, 1))
    M.pop()

def leaf_rake(M):
    W = dict(kind='wood', t='ash_veneer', tint='#d8c6ad', varnish=.3, r=.55, dirt=.6, dust=0., vary=.08); G_ = dict(kind='paint', c='#22613a', r=.4, wear=.45, dirt=.6, rust=.4); S = dict(kind='galv', dirt=.6, rust=.25)
    M.push((-.35, 0, .055), (0, -1.6, 0)); M.tube([(0, 0, 0), (.4, 0, 0), (.8, 0, 0), (1.28, 0, 0)], [.0125, .0128, .0128, .0125], W, n=24, b=.003); M.tube([(-.10, 0, 0), (-.06, 0, 0), (.05, 0, 0), (.11, 0, 0)], [.011, .0140, .0144, .0140], G_, n=24); M.screw(.0035, (.07, 0, .0140), S)
    M.box((.06, .055, .012), (-.10, 0, -.002), G_, b=.004); M.tube(curve([(-.215, -.125, -.004), (-.205, 0, .002), (-.215, .125, -.004)], 8), 1, G_, sect=[(a, b) for a, b in rrect(.0035, .018, .001, 2)], up=(1, 0, 0))
    for i in range(20):
        a = (i - 9.5) / 9.5; an = a * .50; sp = lambda r, z: (-.09 - r * math.cos(an), r * math.sin(an) + a * .020, z); j = M.rnd(-.004, .004)
        M.tube(curve([sp(0, -.002), sp(.12, -.003), sp(.30, -.014 + j), sp(.415, -.022 + j), sp(.440, -.030 + j), sp(.448, -.052 + j)], 4), 1, S, sect=[(x, y) for x, y in rrect(.0048, .0011, .0004, 1)], up=(0, 0, 1))
    M.pop()

def watering_can(M):
    G_ = dict(kind='galv', dirt=.75, rust=.2, dust=.25, ground=.35); BR = dict(kind='steel', c='#b88f49', r=.36, dirt=.75, dust=0.); f = lambda r, z: [(r * 1.0 * math.cos(a), r * .80 * math.sin(a), z) for a in [2 * pi * i / 72 for i in range(72)]]
    M.loft([f(.128, .0), f(.130, .002), f(.130, .010), f(.126, .012), f(.126, .05)] + [f(.126 + (.0015 if k % 2 else 0), .05 + .0) for k in range(0)] + [f(.127, .060), f(.1295, .066), f(.127, .072), f(.126, .15), f(.127, .195), f(.1295, .201), f(.127, .207), f(.126, .245), f(.1285, .247), f(.1285, .253), f(.126, .255)], G_, caps=(True, False), solid=.0012)
    # half cover at the front, open at the back
    M.loft([[(x, y, z) for x, y in [(.124 * math.cos(a), .099 * math.sin(a)) for a in [-pi / 2 + pi * i / 30 for i in range(31)]]] for z in (.252, .254)] , G_, loop=True); M.sheet(lambda u, v: (.124 * math.cos(-pi / 2 + pi * v) * (1 - u) , .099 * math.sin(-pi / 2 + pi * v), .254 + .040 * u * math.cos(-pi / 2 + pi * v) ** .5 if abs(v - .5) < .4999 else .254), 10, 40, G_, th=.0012)
    ax = [(.105, 0, .045), (.17, 0, .085), (.26, 0, .185), (.355, 0, .292)]; P = curve(ax, 6); n = len(P); M.tube(P, [.030 - .0165 * i / (n - 1) for i in range(n)], G_, n=36); M.torus(.0305, .0022, (.112, 0, .049), G_, axis='x', rot=(0, 35, 0), m=8) if False else None
    d = (Vector(P[-1]) - Vector(P[-2])).normalized(); q = d.to_track_quat('Z', 'Y').to_euler(); M.push(P[-1], tuple(math.degrees(a) for a in q))
    M.lathe([(.0138, -.02), (.0155, -.018), (.0155, .004), (.0170, .008), (.034, .040), (.0365, .041), (.0365, .046), (.034, .050), (.018, .0555), (0, .057)], BR, n=48, b=.0006); K = dict(kind='flat', c='#120f0a', r=.9)
    for r_, c in ((0, 1), (.006, 6), (.012, 12), (.018, 18), (.024, 24), (.0295, 28)): [M.cyl(.00095, .0012, (r_ * math.cos(2 * pi * i / c), r_ * math.sin(2 * pi * i / c), .0570 - .0062 * (r_ / .032) ** 2), K, n=8, b=0) for i in range(c)]
    M.pop(); M.tube([(.085, 0, .262), (.20, 0, .232), (.262, 0, .198)], .0035, G_, n=10)
    M.tube(curve([(.082, 0, .275), (.055, 0, .335), (-.02, 0, .372), (-.095, 0, .345), (-.150, 0, .265), (-.158, 0, .170), (-.126, 0, .085)], 8), .0085, G_, n=18); M.box((.030, .040, .003), (.088, 0, .273), G_, b=.001, rot=(0, 18, 0)); M.box((.003, .040, .035), (-.129, 0, .085), G_, b=.001)

def secateurs(M):
    S = dict(kind='steel', c='#c4c3bf', r=.22, dirt=.5, dust=0., brush=1., rust=.06); R = dict(kind='rubber', c='#b3201a', r=.55, dirt=.7, dust=.05); K = dict(kind='dark', dirt=.4); z = .013
    M.extr([(x, y) for x, y, _ in curve([(-.012, -.011, 0), (.008, -.013, 0), (.030, -.004, 0), (.052, .004, 0), (.070, .005, 0), (.062, .017, 0), (.040, .025, 0), (.015, .021, 0), (-.010, .010, 0), (-.016, 0, 0)], 5)], .0034, S, at=(0, 0, z + .002), b=.0012, seg=2)
    M.extr([(x, y) for x, y, _ in curve([(-.014, .010, 0), (.006, .012, 0), (.022, .001, 0), (.042, -.004, 0), (.064, -.002, 0), (.062, -.010, 0), (.040, -.017, 0), (.016, -.016, 0), (-.008, -.010, 0)], 5)], .0055, K, at=(0, 0, z - .003), b=.0012)
    M.cyl(.0095, .016, (0, 0, z), S, b=.0012); M.hexbolt(.0055, (0, 0, z + .008), K, washer=False); 
    for s in (-1, 1):
        P = curve([(-.010, s * .007, z), (-.030, s * .017, z), (-.065, s * .029, z), (-.105, s * .031, z), (-.140, s * .024, z), (-.158, s * .026, z)], 6); n = len(P); M.tube(P[:12], 1, K, sect=superell(.012, .010, 4, 20), up=(0, 0, 1)); M.tube(P[6:], [.7, .95] + [1. + .04 * math.sin(i * .9) for i in range(n - 6 - 4)] + [.98, .78], R, sect=superell(.0195, .0155, 2.7, 28), up=(0, 0, 1))
    M.push((-.048, 0, z), axis='y'); M.spring(.0052, .0009, .030, 7, S); M.pop(); M.box((.018, .008, .004), (-.020, -.004, z + .0075), dict(kind='plastic', c='#1a1a1b'), rot=(0, 0, 35), b=.0014)

def lawn_mower(M):
    G_ = dict(kind='paint', c='#17653a', mud=.13, mudc=('#2c3a16', '#7a8440'), r=.26, wear=.42, dirt=.75, dirtc='#3b3d22', dust=.25, ground=.35, peel=1.2, rust=.3, er=.006); K = dict(kind='plastic', c='#1a1b1c', r=.5, dirt=.7, dust=.35, fade=.3); S = dict(kind='galv', dirt=.6, dust=.2); RB = dict(kind='rubber', c='#1d1c1b', dirt=.85, ground=.6, mud=.42, mudc=('#2f3519', '#77753f'), dirtc='#5a5335'); MT = dict(kind='dark', c='#6d6e6e', r=.45, dirt=.6, dust=.3)
    # stamped deck: rounded skirt with a raised spiral housing
    def deck(u, v):
        t = 2 * pi * v; e = 2 / 3.6; c, s = math.cos(t), math.sin(t); cx, cy = math.copysign(abs(c) ** e, c), math.copysign(abs(s) ** e, s)
        prof = [(0, .192), (.42, .190), (.56, .183), (.66, .160), (.76, .150), (.90, .146), (.97, .134), (1.0, .112), (1.0, .072), (1.012, .066), (1.02, .062)]; f = u * (len(prof) - 1); i = min(int(f), len(prof) - 2); w = f - i; w = w * w * (3 - 2 * w) if i < 7 else w; r = prof[i][0] * (1 - w) + prof[i + 1][0] * w; z = prof[i][1] * (1 - w) + prof[i + 1][1] * w; return (.245 * r * cx, .285 * r * cy * (1 + .04 * (cy > 0) * r), z)
    M.sheet(deck, 44, 96, G_, th=.0022, wrap=True)
    LB = dict(kind='flat', c='#dcd9ce', r=.4); IK = dict(kind='flat', c='#17191a', r=.45)
    for sx in (-1, 1): M.push((sx * .2462, .02, .100), (0, 0, 90 * sx)); M.push((0, 0, 0), (90, 0, 0)); M.extr([(x, y) for x, y in rrect(.115, .026, .006, 3)], .0006, LB, b=.0002); M.text('46 CM   MULCH + COLLECT', .0098, (0, 0, .0006), IK, d=.0002); M.pop(); M.pop()
    M.push((.02, -.215, .1545), (6, 0, 0)); M.box((.075, .034, .0006), (0, 0, 0), dict(kind='flat', c='#d8a415', r=.4), b=.0001); M.text('KEEP HANDS AND', .0068, (.0, .007, .0006), IK, d=.0002); M.text('FEET CLEAR', .0068, (0, -.004, .0006), IK, d=.0002); M.pop()
    # engine block, cowl, starter, tank, muffler
    M.push((0, -.02, .192)); M.box((.20, .20, .018), (0, 0, .006), MT, b=.004); M.cyl(.075, .10, (0, .015, .06), MT, b=.004, n=48)
    for i in range(9): M.box((.125, .095, .0028), (0, -.098, .025 + i * .0085), MT, b=.0008)
    M.box((.075, .040, .085), (0, -.085, .058), MT, b=.004); M.cyl(.009, .03, (0, -.158, .058), dict(kind='flat', c='#e6e2d8', r=.25), axis='y'); M.tube(curve([(0, -.178, .058), (.03, -.185, .075), (.075, -.14, .095), (.08, -.07, .105)], 6), .0035, dict(kind='rubber'), n=10); M.cyl(.010, .022, (0, -.170, .058), K, axis='y', b=.003)
    M.lathe([(.122, .098), (.128, .102), (.130, .125), (.126, .160), (.112, .178), (.085, .184), (.080, .180), (.0, .180)], K, at=(0, .012, 0), n=72, b=.0012)
    for i in range(30): a = 2 * pi * i / 30; M.box((.028, .0038, .003), (.097 * math.cos(a), .012 + .097 * math.sin(a), .1835), K, rot=(0, 0, math.degrees(a)), b=.001)
    M.lathe([(.072, .180), (.074, .196), (.068, .203), (.030, .205), (.028, .202), (0, .202)], G_, at=(0, .012, 0), n=56, b=.0012); M.box((.030, .020, .016), (.055, .068, .196), K, b=.004)
    bodyloft(M, [(-.075, 0, 0, .06, .05), (-.068, 0, 0, .078, .066), (0, 0, 0, .084, .074), (.068, 0, 0, .078, .066), (.075, 0, 0, .06, .05)], dict(K, c='#d8d6ce', r=.4, fade=.1), 4, at=(-.155, .02, .115), rot=(0, 0, 90)); M.lathe([(.022, 0), (.024, .003), (.024, .016), (.021, .019), (0, .019)], K, at=(-.155, .02, .150), n=28, b=.001); [M.box((.003, .012, .018), (-.155 + .0245 * math.cos(a), .02 + .0245 * math.sin(a), .160), K, rot=(0, 0, math.degrees(a)), b=.001) for a in [i * pi / 5 for i in range(10)]]
    M.box((.055, .105, .060), (.152, -.02, .055), dict(kind='dark', c='#4b443e', rust=.45, dirt=.6), b=.010, seg=3); [M.box((.0016, .070, .004), (.1798, -.02, .036 + i * .009), dict(kind='flat', c='#0e0d0c', r=.9), b=0) for i in range(5)]; M.box((.066, .076, .055), (.150, .075, .075), K, b=.008, seg=3); [M.box((.0025, .06, .003), (.184, .075, .060 + i * .008), K, b=.0008) for i in range(5)]
    M.pop()
    for sx in (-1, 1):
        for sy, r in ((-1, .088), (1, .100)):
            x, y = sx * .272, sy * .225 + (.02 if sy > 0 else 0); M.part_node(f"wheel_{'fr'[sy > 0]}{'lr'[sx > 0]}", (x, y, r)); M.push((x, y, r), axis='x', rot=(0, 0, 0 if sx > 0 else 180))
            w = .024; M.lathe([(r * .70, -w), (r * .93, -w), (r * .985, -w * .7), (r * .985, w * .7), (r * .93, w), (r * .70, w)], RB, n=64, b=.0015); [M.box((.005, .008, w * 1.55), (r * .99 * math.cos(a), r * .99 * math.sin(a), 0), RB, rot=(0, 0, math.degrees(a)), b=.0012) for a in [2 * pi * i / 36 for i in range(36)]]
            M.lathe([(r * .73, -w * .9), (r * .73, w * .92), (r * .66, w * .98), (r * .60, w * .5), (r * .30, w * .55), (r * .26, w * 1.1), (r * .12, w * 1.15), (0, w * 1.15)], K, n=56, b=.0012); [M.box((r * .34, .010, .008), (r * .45 * math.cos(a), r * .45 * math.sin(a), w * .56), K, rot=(0, 0, math.degrees(a)), b=.002) for a in [2 * pi * i / 6 for i in range(6)]]; M.hexbolt(.0075, (0, 0, w * 1.12), S); M.pop(); M.root(); M.box((.018, .05, .05), (sx * .240, y, r + .005), MT, b=.004)
    # handle, rear flap, grass box, height lever
    h = lambda t, x: (x, .27 + .56 * t, .15 + .78 * t); [M.tube([h(0, s * .205), h(.55, s * .205)], .0112, K, n=18) for s in (-1, 1)]; p = fillet([h(.48, -.222), h(.96, -.222), (-.222, .86, .985), (.222, .86, .985), h(.96, .222), h(.48, .222)], [0, .08, .07, .07, .08, 0], 8); M.tube(p, .0112, K, n=18); M.tube([(-.13, .86, .985), (.13, .86, .985)], .0150, dict(kind='rubber', dirt=.5), n=22)
    for s in (-1, 1): q = Vector(h(.515, s * .2135)); M.push(q, (0, 0, 0)); M.cyl(.004, .06, (0, 0, 0), S, axis='x'); M.lathe([(.016, 0), (.018, .004), (.017, .014), (.008, .018)], K, at=(s * .026, 0, 0), axis='x', rot=(0, 0, 0 if s > 0 else 180), n=20); M.pop(); M.extr([(-.03, 0), (.03, 0), (.018, .075), (-.018, .075)], .005, G_, at=(s * .205, .272, .135), rot=(90, 0, 90), b=.001)
    M.tube(fillet([(-.212, .80, .915), (-.205, .835, 1.012), (.205, .835, 1.012), (.212, .80, .915)], .05, 6), .0048, S, n=12); M.box((.05, .045, .055), (.222, .72, .80), K, b=.006, rot=(-54, 0, 0)); M.tube(curve([(.215, .70, .77), (.23, .55, .56), (.18, .38, .36), (.10, .12, .34), (.09, .02, .30)], 7), .0036, dict(kind='rubber'), n=8); M.tube(curve([(-.215, .72, .80), (-.16, .45, .50), (-.03, .10, .395)], 7), .0026, dict(kind='rubber', c='#d8d6cc'), n=8)
    B = dict(kind='fabric', c='#23272a', dirt=.7, dust=.3, weave=.003); M.loft([[(x, y, z) for x, z in [(a, b + zz) for a, b in rrect(w, hh, .05, 6)]] for y, w, hh, zz in [(.285, .36, .17, .175), (.30, .39, .20, .185), (.45, .40, .25, .205), (.62, .385, .27, .215), (.655, .36, .24, .215)]], B, b=.004); M.box((.41, .035, .23), (0, .292, .185), K, b=.010, seg=3); M.tube(fillet([(-.07, .45, .325), (-.07, .45, .36), (.07, .45, .36), (.07, .45, .325)], .02), .007, K, n=12); M.box((.42, .13, .006), (0, .325, .305), K, b=.0025, rot=(-6, 0, 0))

def kettle_grill(M):
    E_ = dict(kind='paint', c='#121314', r=.16, dirt=.45, dust=.25, peel=.8, fade=.05, wear=.12, under='dark'); AL = dict(kind='steel', c='#bfc1c2', r=.36, dirt=.6, brush=.8); S = dict(kind='steel', c='#c9c8c5', r=.26, dirt=.6); W = dict(kind='wood', t='red_oak_veneer', tint='#c9a27c', sat=.8, v=.8, varnish=.25, r=.55, dirt=.7, dust=.1); K = dict(BLK, dirt=.6); R = .285; z = .66
    bowl = [(R * math.sin(a), z - R * .82 * math.cos(a)) for a in [pi / 2 * i / 18 for i in range(1, 19)]]; M.lathe([(0, z - R * .82)] + bowl + [(R + .003, z + .008), (R + .006, z + .012)], E_, n=96, caps=(False, False), solid=.002)
    M.part_node('lid', (0, R, z + .012)); lid = [(R + .004, z + .013), (R + .006, z + .020), (R + .001, z + .030)] + [(R * math.cos(a), z + .030 + R * .72 * math.sin(a)) for a in [pi / 2 * i / 18 for i in range(1, 18)]] + [(0, z + .030 + R * .72)]; M.lathe(lid, E_, n=96, caps=(False, False), solid=.002); zt = z + .030 + R * .72
    M.push((0, .115, zt - .021), (-23, 0, 0)); M.lathe([(.045, 0), (.045, .004), (.040, .006), (0, .006)], AL, n=48, b=.0008); [M.cyl(.0085, .0015, (.026 * math.cos(a), .026 * math.sin(a), .0066), dict(kind='flat', c='#0b0b0b', r=.9), n=20, b=.0002) for a in (0, 2.09, 4.19)]; M.box((.012, .006, .016), (.036, 0, .012), AL, b=.001); M.pop()
    for s in (-1, 1): M.tube(curve([(s * .052, -.02, zt - .010), (s * .054, -.02, zt + .028), (s * .044, -.02, zt + .046)], 5), .0042, S, n=12)
    M.tube([(-.066, -.02, zt + .046), (-.045, -.02, zt + .046), (0, -.02, zt + .046), (.045, -.02, zt + .046), (.066, -.02, zt + .046)], [.011, .0145, .0155, .0145, .011], W, n=28, b=.002); M.lathe([(.022, 0), (.023, .002), (.023, .010), (.020, .012), (0, .012)], S, at=(0, -.150, zt - .038), rot=(32, 0, 0), n=36, b=.0006); M.root()
    M.torus(R + .003, .0035, (0, 0, z + .010), AL, n=96, m=8)
    for s in (-1, 1):
        M.push((s * (R - .004), 0, z - .035), (0, 0, 0 if s > 0 else 180)); [M.box((.040, .004, .014), (.022, y, 0), S, b=.001) for y in (-.052, .052)]; M.tube([(.046, -.066, 0), (.046, -.03, 0), (.046, .03, 0), (.046, .066, 0)], [.0105, .0135, .0135, .0105], W, n=24, b=.002); M.pop()
    feet = [(pi * 7 / 6, 1), (pi * 11 / 6, 1), (pi / 2, 0)]; B = dict(AL, c='#a9acad')
    for a, wh in feet:
        c, s = math.cos(a), math.sin(a); p0, p1 = Vector((c * .17, s * .17, z - .200)), Vector((c * .325, s * .325, .095 if wh else .02)); M.tube([p0, p1], .0125, B, n=22); M.tube([p0 + (p0 - p1) * .06, p0 + (p1 - p0) * .10], .0155, E_, n=22)
        if not wh: M.lathe([(.0165, 0), (.0165, .03), (.0135, .035)], K, at=(p1.x, p1.y, 0), n=24, b=.002)
    a0 = Vector((math.cos(feet[0][0]) * .325, math.sin(feet[0][0]) * .325, .085)); M.cyl(.006, .72, (0, a0.y, .085), S, axis='x')
    for s in (-1, 1): M.part_node('wheel_' + 'lr'[s > 0], (s * .325, a0.y, .085)); M.push((s * .325, a0.y, .085), axis='x', rot=(0, 0, 0 if s > 0 else 180)); M.lathe([(.062, -.017), (.078, -.018), (.084, -.012), (.084, .012), (.078, .018), (.062, .017)], dict(kind='rubber', dirt=.7, ground=.5), n=56, b=.0015); M.lathe([(.064, -.015), (.064, .015), (.056, .012), (.022, .014), (.018, .022), (0, .022)], K, n=48, b=.001); [M.box((.034, .007, .006), (.040 * math.cos(q), .040 * math.sin(q), .0145), K, rot=(0, 0, math.degrees(q)), b=.002) for q in [i * 2 * pi / 7 for i in range(7)]]; M.pop(); M.root()
    # wire shelf and ash pan
    ring = [(math.cos(a) * .23, math.sin(a) * .23) for a, _ in feet]; M.tube(fillet([(x, y, .24) for x, y in ring], .05, 6, True), .0035, S, n=10, closed=True)
    for i in range(-5, 6): x = i * .034; ymax = .23 - abs(x) * 1.732; M.tube([(x, -.114, .2435), (x, min(ymax, .215) , .2435)], .0022, S, n=8)
    M.lathe([(0, z - .335), (.10, z - .333), (.118, z - .312), (.120, z - .312), (.103, z - .336), (0, z - .338)], AL, n=64); [M.tube([(math.cos(a) * .112, math.sin(a) * .112, z - .318), (math.cos(a) * .185, math.sin(a) * .185, z - .235)], .0024, S, n=8) for a, _ in feet]; M.cyl(.04, .006, (0, 0, z - R * .82 - .004), AL, n=36)

def patio_table(M):
    T = dict(kind='wood', t='teak_veneer', tint='#ead9b4', sat=.7, grey=.7, rain=.3, r=.62, dirt=.6, dust=.15, vary=.16); S = dict(kind='galv', dirt=.6); W, D, H = 1.50, .90, .74
    n = 9; w = (D - .19) / n
    for i in range(n): M.box((W - .19, w - .006, .021), (0, -D / 2 + .095 + w * (i + .5), H - .0105), T, b=.0025, cuts=4, rot=(0, M.rnd(-.05, .05), 0))
    for s in (-1, 1): M.box((W, .090, .028), (0, s * (D / 2 - .045), H - .014), T, b=.004, seg=3, cuts=4); M.box((.090, D - .186, .028), (s * (W / 2 - .045), 0, H - .014), T, b=.004, seg=3)
    for s in (-1, 1): [M.box((.0008, .0905, .0282), (x * (W / 2 - .0915), s * (D / 2 - .045), H - .014), dict(kind='flat', c='#2a1d12', r=.9), b=0) for x in (-1, 1)] if False else None; M.box((W - .20, .022, .075), (0, s * (D / 2 - .075), H - .066), T, b=.002); M.box((.022, D - .20, .075), (s * (W / 2 - .075), 0, H - .066), T, b=.002); M.box((.022, D - .17, .06), (s * .25, 0, H - .056), T, b=.002)
    for sx in (-1, 1):
        for sy in (-1, 1): M.box((.062, .062, H - .028), (sx * (W / 2 - .072), sy * (D / 2 - .072), (H - .028) / 2), T, b=.005, seg=3); [M.cyl(.0055, .001, (sx * (W / 2 - .072) + dx, sy * (D / 2 - .0405), H - .066 + dz), dict(T, tint='#8a5a34'), axis='y', n=16, b=.0002) for dx, dz in ((-.012, .014), (.012, -.014))]
    M.pipe(.026, .021, .006, (0, 0, H + .0012), S, b=.001, n=36); M.cyl(.0212, .004, (0, 0, H - .0010), dict(kind='flat', c='#0e0b08', r=.95), n=36)

def patio_chair(M):
    T = dict(kind='wood', t='teak_veneer', tint='#ead9b4', sat=.7, grey=.7, rain=.3, r=.62, dirt=.6, dust=.12, vary=.14); S = dict(kind='galv', dirt=.6); W, D = .56, .52
    for s in (-1, 1):
        x = s * (W / 2 - .024); M.box((.048, .048, .635), (x, -D / 2 + .03, .3175), T, b=.005, seg=3)
        back = curve([(x, .235, 0), (x, .225, .22), (x, .225, .42), (x, .262, .66), (x, .325, .92)], 5); M.tube(back, 1, T, sect=[(a, b) for a, b in rrect(.046, .052, .006, 3)], up=(0, 1, 0))
        M.tube(curve([(x, -D / 2 - .025, .652), (x, -D / 2 + .05, .656), (x, 0, .650), (x, .16, .646), (x, .262, .648)], 5), 1, T, sect=[(a, b) for a, b in rrect(.062, .026, .008, 3)], up=(0, 0, 1)); M.box((.022, D - .10, .070), (x, 0, .385), T, b=.002); M.box((.022, D - .10, .034), (x, 0, .17), T, b=.002); [M.cyl(.0055, .001, (s * (W / 2 + .0002), y, .385 + dz), dict(T, tint='#8a5a34'), axis='x', n=16, b=.0002) for y in (-D / 2 + .03, .225) for dz in (-.015, .015)]
    M.box((W - .08, .022, .070), (0, -D / 2 + .028, .385), T, b=.002); M.box((W - .08, .022, .06), (0, .222, .385), T, b=.002)
    for i in range(8): y = -D / 2 + .012 + i * .0585; z = .428 - .016 * math.sin(pi * i / 7.) - .006 * i / 7; M.box((W - (.10 if i in (0,) else .052 if i < 7 else .10), .050, .019), (0, y, z), T, b=.003, rot=(M.rnd(-.4, .4) + (3 - i) * -.9, M.rnd(-.15, .15), 0), cuts=2)
    M.box((W - .05, .030, .072), (0, .318, .885), T, b=.006, seg=3, rot=(-14, 0, 0), cuts=6, deform=lambda v: Vector((v.x, v.y + .010 * (1 - (v.x / .25) ** 2), v.z + .010 * (1 - (v.x / .25) ** 2)))); M.box((W - .08, .024, .045), (0, .232, .490), T, b=.003, rot=(-7, 0, 0))
    for i in range(7): x = -.189 + i * .063; M.tube(curve([(x, .234, .505), (x, .250, .62), (x, .278, .74), (x, .315, .862)], 4), 1, T, sect=[(a, b) for a, b in rrect(.036, .012, .0025, 2)], up=(0, 1, 0))

def parasol(M):
    F = dict(kind='fabric', c='#8f9a83', weave=.0016, dirt=.45, dust=.45, rain=.35, dirtc='#5a5a45'); FL = dict(F, c='#7f8a74'); W = dict(kind='wood', t='red_oak_veneer', tint='#c8ad8c', sat=.75, varnish=.35, r=.5, dirt=.6, vary=.06); S = dict(kind='steel', c='#c7c6c2', r=.3, dirt=.4); C = dict(kind='concrete', c='#8f8d86', dirt=.6, ground=.4); BR = dict(kind='steel', c='#b2904e', r=.35, dirt=.5); R = 1.35; zt, ze = 2.46, 2.02
    M.lathe([(.235, 0), (.245, .010), (.245, .052), (.232, .068), (.060, .082), (.05, .085)], C, n=96, b=.003); M.pipe(.030, .0215, .30, (0, 0, .23), S, b=.001, n=36); M.lathe([(.044, .078), (.044, .084), (.031, .090)], S, n=36); M.push((.030, 0, .31), axis='x'); M.cyl(.005, .03, (0, 0, .015), S); M.lathe([(.017, .025), (.019, .029), (.017, .041), (0, .043)], BLK, n=8, b=.002); M.pop()
    M.cyl(.0205, 1.28, (0, 0, .83), W, n=36); M.cyl(.0205, 1.02, (0, 0, 1.98), W, n=36); M.pipe(.0225, .0203, .12, (0, 0, 1.47), BR, n=36)
    n = 8
    def can(u, v):
        t = v * n; k = int(t) % n; f = t - int(t); a0, a1 = 2 * pi * k / n, 2 * pi * (k + 1) / n; u_ = max(0., min(1., u)); r = R * (.055 + .945 * u); p = Vector((math.cos(a0), math.sin(a0), 0)).lerp(Vector((math.cos(a1), math.sin(a1), 0)), f) * r; e = 4 * f * (1 - f); z = zt - (zt - ze) * (u ** 1.10) - .052 * e * math.sin(pi * u_ ** .8) - .020 * e * u; q = 1 - .045 * e * u ** 3; w = (.0045 * mnoise.noise(Vector((p.x * 5, p.y * 5, 0))) + .0022 * math.sin(f * 40 + 3 * u) * (1 - e) * u) * u + .0016 * (min(f, 1 - f) < .025); return (p.x * q, p.y * q, z + w)
    M.sheet(can, 34, n * 26, F, th=.0014, wrap=True)
    def val(u, v): p = Vector(can(1, v)); t = v * n; f = t - int(t); q = 1 + (.010 * math.sin(f * pi * 7 + int(t) * 1.3) + .004 * math.sin(f * pi * 17)) * u; return (p.x * q, p.y * q, p.z - (.115 + .012 * math.sin(pi * f)) * u)
    M.sheet(val, 8, n * 26, FL, th=.0012, wrap=True); M.tube([Vector(val(1, i / (n * 26))) for i in range(n * 26)], .0020, FL, n=6, closed=True); M.tube([Vector(can(.965, i / (n * 26))) + Vector((0, 0, .0004)) for i in range(n * 26)], .0010, FL, n=4, closed=True)
    M.lathe([(.135, 0), (.05, .055), (.018, .070)], FL, at=(0, 0, zt - .038), n=n, caps=(False, False), solid=.0014); M.lathe([(.024, 0), (.026, .01), (.016, .025), (.020, .045), (.013, .062), (0, .068)], W, at=(0, 0, zt + .025), n=32, b=.001)
    M.lathe([(.040, -.02), (.044, -.015), (.044, .015), (.040, .02)], W, at=(0, 0, zt - .055), n=40, b=.002); M.lathe([(.040, -.025), (.044, -.02), (.044, .02), (.040, .025)], W, at=(0, 0, 2.02), n=40, b=.002)
    for i in range(n):
        a = 2 * pi * i / n; c, s = math.cos(a), math.sin(a); top, end = Vector((c * .035, s * .035, zt - .052)), Vector(can(1, i / n)) + Vector((-c * .008, -s * .008, -.020)); M.tube([top, top.lerp(end, .5) + Vector((0, 0, .004)), end], 1, W, sect=[(x, y) for x, y in rrect(.014, .019, .003, 2)], up=(0, 0, 1)); m_ = top.lerp(end, .47) + Vector((0, 0, -.012)); M.tube([(c * .038, s * .038, 2.02), m_], 1, W, sect=[(x, y) for x, y in rrect(.011, .016, .003, 2)], up=(0, 0, 1)); M.lathe([(.010, -.012), (.010, .012)], BR, at=m_, axis='x', rot=(0, 0, math.degrees(a) + 90), n=16)
    M.tube(curve([(.024, 0, 1.96), (.030, .01, 1.7), (.027, 0, 1.50), (.034, -.012, 1.44)], 6), .0022, dict(kind='fabric', c='#cfc8b8', weave=.002), n=8)

def picnic_table(M):
    T = dict(kind='wood', t='larch', tint='#e4d6b4', sat=.62, grey=.95, rain=.5, r=.72, dirt=.6, dust=.15, vary=.2, ground=.35, bump=1.3); S = dict(kind='galv', dirt=.6, rust=.35); L = 1.80; kn = lambda v: Vector((v.x, v.y, v.z + .0012 * mnoise.noise(v * 5)))
    for i in range(5): M.box((L + M.rnd(-.006, .006), .140, .040), (M.rnd(-.004, .004), -.296 + i * .148, .735), T, b=.004, seg=3, cuts=10, deform=kn, rot=(M.rnd(-.3, .3), M.rnd(-.08, .08), 0))
    for s in (-1, 1): [M.box((L + M.rnd(-.006, .006), .132, .040), (M.rnd(-.004, .004), s * (.60 + j * .139), .440), T, b=.004, seg=3, cuts=10, deform=kn, rot=(M.rnd(-.3, .3), 0, 0)) for j in (0, 1)]
    for x in (-.60, .60):
        xx = x - math.copysign(.0, x); M.box((.040, .70, .090), (xx, 0, .670), T, b=.003); M.box((.040, 1.50, .090), (xx, 0, .375), T, b=.003)
        for s in (-1, 1): M.push((xx + math.copysign(.041, x), s * .435, .357), (s * 27.5, 0, 0)); M.box((.040, .092, .835), (0, 0, 0), T, b=.003, cut=None); M.pop(); [M.hexbolt(.009, (xx + math.copysign(.0615, x), y * s, z), S, axis='x', rot=(0, 0, 0 if x > 0 else 180)) for y, z in ((.275, .690), (.265, .650), (.445, .362), (.415, .398))]
        M.push((x * .66, 0, .533), (0, -47 if x > 0 else 47, 0)); M.box((.45, .090, .038), (0, 0, 0), T, b=.003); M.pop()
        [M.screw(.0055, (x + dx * 0, -.296 + i * .148 + dy, .7553), S, kind='flat') for i in range(5) for dy, dx in ((-.040, 1), (.040, -1))]; [M.screw(.0055, (x, s * (.60 + j * .139) + dy, .4603), S, kind='flat') for s in (-1, 1) for j in (0, 1) for dy in (-.038, .038)]
    M.box((.040, .68, .070), (0, 0, .680), T, b=.003)

def adirondack_chair(M):
    T = dict(kind='paint', c='#5f8791', r=.55, boards=1., wear=.60, dirt=.65, dust=.2, peel=2., under='larch', er=.006, fade=.45, ground=.4); S = dict(kind='galv', dirt=.6, rust=.3)
    for s in (-1, 1):
        x = s * .265; o = curve([(-.46, .335, 0), (-.40, .372, 0), (-.25, .345, 0), (.0, .262, 0), (.25, .165, 0), (.50, .060, 0)], 5) + [(.50, 0), (.42, 0)] + curve([(.36, .030, 0), (.1, .115, 0), (-.2, .210, 0), (-.40, .262, 0), (-.455, .285, 0)], 5); M.extr([(p[0], p[1]) for p in o], .024, T, at=(x, 0, 0), rot=(90, 0, 90), b=.003)
        M.box((.095, .024, .525), (s * .300, -.345, .2625), T, b=.003, rot=(0, 0, 90)) ; M.extr([(-.04, 0), (.0, 0), (.0, -.13), (-.012, -.13)], .022, T, at=(s * .318 + s * .01, -.345, .524), rot=(90, 0, 0), b=.002) if False else None
        arm = curve([(-.47, .0, 0), (-.45, .055, 0), (-.36, .078, 0), (-.15, .070, 0), (.10, .050, 0), (.33, .036, 0)], 5) + curve([(.33, -.034, 0), (.1, -.045, 0), (-.2, -.050, 0), (-.42, -.050, 0), (-.465, -.03, 0)], 5); M.extr([(-p[1] * -s, p[0]) for p in arm], .022, T, at=(s * .325, 0, .537), b=.004, seg=3); [M.screw(.005, (s * .30 + dx, -.345, .548), S, kind='flat') for dx in (-.025, .025)]
        [M.hexbolt(.0065, (s * .313, -.345 + dy, .30 - dy), S, axis='x', rot=(0, 0, 0 if s > 0 else 180)) for dy in (-.02, .02)]
    fr = lambda y: .372 - .355 * (y + .40) if y > -.40 else .372
    for i in range(6): y = -.425 + i * .072; z = (.362 if i == 0 else .376 - .36 * (y + .37) * .98 if y > -.33 else .377) + .008; M.box((.555, .064, .020), (0, y, z), T, b=.005, seg=3, rot=(10 if i == 0 else -19 if y > -.33 else -8, M.rnd(-.15, .15), 0)); [M.screw(.0048, (s * .262, y, z + .0102), S, rot=(-19 if y > -.33 else 0, 0, 0), kind='flat') for s in (-1, 1)]
    an = 24; M.push((0, -.005, .235), (-an, 0, 0)); hs = [.70, .78, .83, .85, .83, .78, .70]
    for i, h in enumerate(hs):
        x = (i - 3) * .0785; w0, w1 = .060, .073; xt = x * 1.14; o = [(x - w0 / 2, 0), (x + w0 / 2, 0), (xt + w1 / 2, h - .035)] + [(xt + w1 / 2 * math.cos(a), h - .035 + .035 * math.sin(a)) for a in [pi * k / 10 for k in range(1, 10)]] + [(xt - w1 / 2, h - .035)]; M.extr(o, .019, T, at=(0, M.rnd(-.001, .001), 0), rot=(90, 0, 0), b=.004, seg=3); [M.screw(.0048, (x + (xt - x) * z / h, -.0097, z), S, axis='y', rot=(180, 0, 0), kind='flat') for z in (.045, .33, .60)]
    M.box((.53, .022, .070), (0, .021, .60), T, b=.003); M.pop(); M.box((.66, .070, .022), (0, .155, .520), T, b=.003); M.box((.505, .070, .022), (0, .02, .215), T, b=.003, rot=(-an, 0, 0))

def terracotta_pots(M):
    C = dict(kind='terracotta', dirt=.55, ground=.45, dust=.1); D_ = dict(kind='concrete', c='#3a2c20', bump=5., pits=0., dirt=0., dust=0., r=.95)
    def pot(x, y, r, h, tilt=0, c='#b5633f', soil=True):
        m = dict(C, c=c); M.push((x, y, r * .98 if tilt else 0), (tilt and 96, 0, tilt), 'z'); wob = lambda v: Vector((v.x * (1 + .006 * math.sin(2 * math.atan2(v.y, v.x) + r * 90)), v.y, v.z)); t = r * .085
        if tilt: M.push((0, 0, -h * .5))
        M.lathe([(r * .20, .002), (r * .60, 0), (r * .635, .004), (r * .86, h * .74), (r * .865, h * .745), (r * .965, h * .755), (r, h * .775), (r * 1.01, h * .97), (r * .99, h), (r * .99 - t, h), (r * .97 - t, h * .985), (r * .82 - t * .4, h * .72), (r * .60 - t * .5, t), (r * .20, t)], m, n=80, b=.0015, deform=wob, caps=(False, False)); M.pipe(r * .64, r * .20, t * .9, (0, 0, t * .5 + .001), m, n=40, b=.001)
        for z in (.25, .5): M.torus(r * (.635 + .225 * z / .74), .0009, (0, 0, h * z), m, n=80, m=6)
        if soil: sl = lambda v: h * .80 + .012 * mnoise.noise(v * 28) + .007 * mnoise.noise(v * 75) + .004 * mnoise.noise(v * 170); q_ = r * .86; g_ = 40; M.sheet(lambda a, b: (lambda x, y, k: (x * k, y * k, sl(Vector((x * k, y * k, r)))))((a * 2 - 1) * q_, (b * 2 - 1) * q_, max(abs(a * 2 - 1), abs(b * 2 - 1)) / max(1e-6, math.hypot(a * 2 - 1, b * 2 - 1))), g_, g_, D_, th=.001); [(lambda x, y, k: M.ball(k, (x, y, sl(Vector((x, y, r))) + k * .35), D_ if i % 5 else dict(kind='flat', c='#cfcabd', r=.9), n=7, squash=M.r.uniform(.6, .95)))(q * math.cos(a), q * math.sin(a), M.r.uniform(.0022, .0062) if i % 5 else .0022) for i, (a, q) in enumerate([(M.r.uniform(0, 6.28), r * .8 * math.sqrt(M.r.random())) for _ in range(34)])]
        if tilt: M.pop()
        M.pop()
    M.lathe([(0, .006), (.125, .006), (.150, .028), (.158, .028), (.132, 0), (0, 0)], C, at=(-.14, .06, 0), n=80, b=.002); M.push((-.14, .06, .006)); pot(0, 0, .155, .285); M.pop(); pot(.135, .10, .110, .205, c='#bd6d48'); pot(.03, -.135, .078, .145, c='#aa5a38'); pot(.185, -.10, .062, .115, tilt=38, soil=False, c='#c07a55')

def fire_pit(M):
    S = dict(kind='rust', v=.62, dirt=.6, dirtc='#1d1512', dust=.12); K = dict(kind='dark', c='#26221f', r=.7, rust=.45, dirt=.6, dust=.3); W = dict(kind='wood', t='larch', tint='#c9b496', sat=.7, r=.85, bump=3., dirt=.4, dust=.2, grey=.25, rain=0.); EN = dict(kind='wood', t='larch', tint='#d8c4a4', sat=.7, v=.95, r=.9, dirt=.7); RN = dict(kind='flat', c='#5e3f27', r=.9); BK = dict(kind='bark', dirt=.3, dust=.2); CH = dict(kind='char', dirt=0., dust=.25); R = .38
    M.lathe([(0, .10)] + [(R * math.sin(a), .10 + R * .55 * (1 - math.cos(a))) for a in [1.35 * i / 16 for i in range(1, 17)]] + [(R + .035, .10 + R * .43 + .012), (R + .060, .10 + R * .43 + .010)], S, n=110, caps=(False, False), solid=.004, b=.001)
    M.lathe([(.17, 0), (.175, .002), (.150, .115), (.146, .115)], S, n=72, caps=(False, False), solid=.004)
    for s in (-1, 1): M.tube(fillet([(s * (R + .045), -.075, .268), (s * (R + .105), -.075, .275), (s * (R + .105), .075, .275), (s * (R + .045), .075, .268)], .03, 6), .008, K, n=14)
    M.lathe([(.30, .185), (.25, .172), (.15, .176), (0, .180)], dict(kind='concrete', c='#77726b', bump=9., pits=.6, dirt=1., dirtc='#1a1715', dust=0.), n=72, caps=(False, False), deform=lambda v: v + Vector((0, 0, .016 * mnoise.noise(v * 17) + .009 * mnoise.noise(v * 48))))
    r = M.r
    for i, (a, tl, rad_, L) in enumerate([(10, 14, .040, .44), (75, 17, .036, .42), (140, 15, .043, .40), (-40, 24, .034, .38), (205, 20, .030, .36)]):
        M.push((r.uniform(-.03, .03), r.uniform(-.03, .03), .238 + i * .024), (0, tl if i % 2 else -tl, a)); sd = i * 7.3; n = 40
        def sec(x, k, half): return [(x, k * rad_ * (1 + .10 * mnoise.noise(Vector((math.cos(t) * 1.4 + sd, math.sin(t) * 1.4, x * 4)))) * math.cos(t), k * rad_ * (1 + .10 * mnoise.noise(Vector((math.cos(t) * 1.4 + sd, math.sin(t) * 1.4, x * 4)))) * math.sin(t) * (1 if math.sin(t) < 0 or not half else .25)) for t in [2 * pi * j / n for j in range(n)]]
        xs = [-L / 2 + L * j / 14 for j in range(15)]; M.loft([sec(x, 1, i in (0, 2)) for x in xs], BK if i in (1, 4) else CH if i == 3 else W, b=.002, angle=45)
        if i not in (0, 2):
            for s in (-1, 1):   # sawn ends with growth rings
                xe = s * (L / 2 + .0004); M.loft([sec(xe - s * .001, .925, False), sec(xe + s * .0008, .915, False)][::s], EN if i in (1, 4) else CH, b=0)
                if i != 3: [M.tube([(xe + s * .0008, y_, z_) for _, y_, z_ in sec(xe, q_, False)][::2], .0006, RN, n=4, closed=True) for q_ in (.80, .67, .55, .43, .32, .21, .11)]
        M.pop()
    for i in range(60): a, q = r.uniform(0, 2 * pi), .27 * r.uniform(.05, 1) ** .8; M.box(tuple(v * r.uniform(.35, 1.) for v in (.05, .035, .03)), (q * math.cos(a), q * math.sin(a), .188), CH, rot=(r.uniform(0, 90), r.uniform(0, 90), r.uniform(0, 180)), b=.005, seg=1)

def fence_panel(M):
    T = dict(kind='wood', t='larch', tint='#e4d6b2', sat=.65, grey=.9, rain=.6, r=.78, dirt=.5, dust=.05, vary=.22, ground=.5, bump=1.4); P = dict(T, grey=.5, vary=.08); S = dict(kind='galv', dirt=.6, rust=.5); W, H = 1.83, 1.80
    for s in (-1, 1): M.box((.098, .098, 2.05), (s * (W / 2 + .049), 0, 1.025), P, b=.004, cuts=8, deform=lambda v: v + Vector((.002 * mnoise.noise(v * 1.7), .002 * mnoise.noise(v * 1.9 + Vector((9, 0, 0))), 0))); M.loft([[(x, y, z) for x, y in rrect(w, w, .002, 2)] for w, z in ((.125, 0), (.125, .018), (.012, .050))], P, at=(s * (W / 2 + .049), 0, 2.05), b=.002)
    for z in (.30, .92, 1.56): M.box((W, .038, .080), (0, .030, z), T, b=.003, cuts=6)
    n = 17; w = .125; p = (W - w) / (n - 1)
    for i in range(n):
        o = i % 2; x = -W / 2 + w / 2 + i * p; h = H - .15 + M.rnd(-.003, .003); M.box((w, .015, h), (x + M.rnd(-.002, .002), .0035 - .0155 * o, .155 + h / 2), T, b=.0015, rot=(0, M.rnd(-.15, .15), M.rnd(-1., 1.)), cuts=8, deform=lambda v, q=M.rnd(0, 50): v + Vector((0, .003 * mnoise.noise(Vector((q, v.z * 1.4, v.x * 6))), 0)))
        for z in (.30, .92, 1.56): [M.cyl(.0032, .0012, (x + dx, .0035 - .0155 * o - .0083, z + M.rnd(-.006, .006)), S, axis='y', n=12, b=.0002) for dx in ((-.028, .028) if o else (0,))]
    M.box((W, .024, .150), (0, .004, .075), dict(P, vary=.05), b=.003, cuts=5); M.box((W, .062, .028), (0, .002, H + .018), T, b=.004, cuts=5)

def picket_gate(M):
    T = dict(kind='paint', c='#d9d7cf', r=.5, boards=1., wear=.60, dirt=.75, dirtc='#4d4e38', dust=.08, peel=2., under='larch', er=.006, fade=.1, ground=.5); K = dict(kind='paint', c='#17181a', r=.4, wear=.4, rust=.7, dirt=.4, peel=3.); W = .95
    for s in (-1, 1): M.box((.092, .092, 1.18), (s * (W / 2 + .062), 0, .59), T, b=.004, cuts=4); M.box((.125, .125, .022), (s * (W / 2 + .062), 0, 1.191), T, b=.005, seg=3); M.ball(.043, (s * (W / 2 + .062), 0, 1.245), T, n=36); M.lathe([(.032, 0), (.026, .010), (.024, .016)], T, at=(s * (W / 2 + .062), 0, 1.201), n=32)
    M.part_node('gate', (-W / 2, .03, .55)); n = 8; w = .070
    for z in (.27, .80): M.box((W - .012, .034, .085), (0, .024, z), T, b=.003)
    M.push((0, .024, .535), (0, -28.5, 0)); M.box((.98, .030, .070), (0, 0, 0), T, b=.003); M.pop()
    for i in range(n):
        x = -W / 2 + .045 + i * (W - .09) / (n - 1); h = .93 + .13 * math.sin(pi * i / (n - 1)); o = [(-w / 2, .075), (w / 2, .075), (w / 2, h - .055), (w / 2 - .010, h - .040)] + [(.022 * math.cos(a), h - .022 + .022 * math.sin(a)) for a in [pi * k / 8 for k in range(9)]] + [(-w / 2 + .010, h - .040), (-w / 2, h - .055)]; M.extr(o, .019, T, at=(x, -.0025, 0), rot=(90, 0, 0), b=.003, seg=2); [M.cyl(.003, .0012, (x + dx, -.0124, z), K, axis='y', n=10, b=.0002) for z in (.27, .80) for dx in (-.014, .014)]
    for z in (.27, .80): M.extr([(0, -.016), (.05, -.017), (.30, -.008), (.325, -.011), (.342, 0), (.325, .011), (.30, .008), (.05, .017), (0, .016)], .004, K, at=(-W / 2 + .004, -.0142, z), rot=(90, 0, 0), b=.0008); M.cyl(.008, .055, (-W / 2 - .006, -.0145, z), K, b=.001); [M.lathe([(.007, 0), (.006, .003), (0, .0045)], K, at=(-W / 2 + q, -.0162, z), axis='y', rot=(180, 0, 0), n=14) for q in (.05, .15, .26)]
    M.box((.060, .004, .075), (W / 2 - .045, -.0145, .80), K, b=.001); M.box((.100, .006, .014), (W / 2 - .02, -.020, .815), K, b=.0015); M.torus(.021, .0035, (W / 2 - .050, -.022, .780), K, axis='y', n=32, m=10); M.root(); M.extr([(0, -.02), (.03, -.02), (.03, .02), (0, .02)], .004, K, at=(W / 2 + .018, -.048, .815), rot=(90, 0, 0), b=.001)

def chain_link_fence(M):
    G_ = dict(kind='galv', dirt=.35, rust=.12); P = dict(kind='galv', dirt=.45, ground=.4, rust=.1); W, H = 2.4, 1.83; q = .0635 * 1.0; wr = .0016
    for s in (-1, 1): M.cyl(.030, H + .06, (s * W / 2, 0, (H + .06) / 2), P, n=32); M.lathe([(.033, 0), (.034, .02), (.028, .036), (.012, .048), (0, .050)], P, at=(s * W / 2, 0, H + .052), n=32)
    M.cyl(.0205, W, (0, .0, H - .02), P, axis='x', n=28); M.cyl(.0035, W, (0, -.012, .055), G_, axis='x', n=8)
    n = int((W - .07) / q); z0, z1 = .04, H - .005; hz = q / 2; rows = int((z1 - z0) / hz)
    for i in range(n):   # each wire is a flat spiral that hooks its neighbour
        x0 = -n * q / 2 + i * q; pts = []
        for k in range(rows + 1): z = z0 + k * hz; e = (k + i) % 2; pts += [(x0 + (q * 1.02 if e else 0) - (.0014 if e else -.0014), -.012 - .0024, z - .0016), (x0 + (q * 1.02 if e else 0), -.012 + .0002, z), (x0 + (q * 1.02 if e else 0) - (.0014 if e else -.0014), -.012 + .0024, z + .0016)]
        M.tube(pts, wr, G_, n=4, up=(0, 1, 0))
    for s in (-1, 1):
        M.box((.018, .005, H - .08), (s * (n * q / 2 + .001), -.012, H / 2), G_, b=.001)
        for z in (.25, .70, 1.15, 1.60): M.ring([(.0302, -.010), (.0325, -.010), (.0325, .010), (.0302, .010)], G_, at=(s * W / 2, 0, z), n=32); M.box((.034, .008, .020), (s * (W / 2 - .040), -.006, z), G_, b=.001); M.hexbolt(.005, (s * (W / 2 - .043), -.011, z), G_, axis='y', rot=(180, 0, 0))
        M.ring([(.0302, -.018), (.034, -.018), (.034, .018), (.0302, .018)], P, at=(s * W / 2, 0, H - .02), n=32); M.pipe(.0245, .0207, .05, (s * (W / 2 - .045), 0, H - .02), P, axis='x', n=28)
    for i in range(5): M.torus(.0225, .0013, (-.8 + i * .4, -.002, H - .02), G_, axis='x', m=6, n=24)

ALL = {
    wheelbarrow: ('Wheelbarrow', 'barrow garden building cart galvanised tray'),
    lawn_mower: ('Petrol lawn mower', 'mower grass garden petrol'),
    garden_spade: ('Garden spade', 'shovel spade digging garden tool'),
    garden_fork: ('Digging fork', 'fork digging garden tool'),
    leaf_rake: ('Leaf rake', 'rake leaves lawn garden tool'),
    watering_can: ('Watering can', 'can water garden galvanised'),
    secateurs: ('Secateurs', 'pruning shears pruner garden tool'),
    kettle_grill: ('Kettle barbecue', 'grill bbq charcoal garden patio'),
    patio_table: ('Teak patio table', 'garden furniture table outdoor wood'),
    patio_chair: ('Teak patio chair', 'garden furniture chair outdoor wood seat'),
    parasol: ('Garden parasol', 'umbrella shade patio garden furniture'),
    picnic_table: ('Picnic table', 'bench table park garden wood'),
    adirondack_chair: ('Adirondack chair', 'garden furniture chair painted wood seat'),
    terracotta_pots: ('Terracotta pots', 'plant pot flower pot garden clay'),
    fire_pit: ('Fire pit with logs', 'firepit bowl garden patio logs'),
    fence_panel: ('Closeboard fence panel', 'fence panel garden wood post'),
    picket_gate: ('Picket garden gate', 'gate fence garden painted wood'),
    chain_link_fence: ('Chain-link fence panel', 'fence wire mesh yard street'),
}
