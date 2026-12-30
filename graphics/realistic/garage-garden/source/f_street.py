from shared import *

def park_bench(M):
    W = 1.55; IR = dict(kind='paint', c='#17211c', r=.38, wear=.42, rust=.8, dirt=.6, ground=.6, dust=.25, peel=2.); TK = dict(kind='wood', t='teak_veneer', tint='#e8d6b4', sat=.72, grey=.85, r=.7, dirt=.55, dust=.1, vary=.22, ground=.1)
    BR = dict(kind='galv', dirt=.7)
    for sx in (-1, 1):
        x = sx * (W / 2 - .13); sec = [(a * .5, b * .5) for a, b in rrect(.036, .017, .006, 2)]; ps = lambda pts, k=8: [(x, y, z) for y, z in [(p[1], p[2]) for p in smooth_path([(0, *q) for q in pts], k)]]
        S = [(b, a) for a, b in rrect(.044, .018, .006, 2)][::-1]   # flat bar, always square to the bench
        M.tube(ps([(-.265, .012), (-.262, .06), (-.225, .20), (-.215, .33), (-.232, .425)]), 1, IR, sect=S, up=(1, 0, 0))          # front leg
        M.tube(ps([(.30, .012), (.285, .07), (.205, .22), (.165, .36), (.185, .47), (.235, .66), (.275, .845)]), 1, IR, sect=S, up=(1, 0, 0))  # rear leg and back
        M.tube(ps([(-.235, .42), (-.13, .400), (.02, .388), (.172, .392)]), 1, IR, sect=S, up=(1, 0, 0))
        M.tube(ps([(-.222, .15), (-.09, .235), (.06, .255), (.232, .17)]), 1, IR, sect=[(a * .8, b * .8) for a, b in S], up=(1, 0, 0))
        M.tube(ps([(-.226, .385), (-.232, .425), (-.258, .50), (-.272, .59), (-.235, .645), (-.15, .652), (-.02, .632), (.10, .622), (.228, .632)]), 1, IR, sect=S, up=(1, 0, 0))
        c = [(-.272 + .0, .59)]
        sp = [(-.10 + (.062 - .0022 * i) * math.cos(i * .42), .50 + (.062 - .0022 * i) * math.sin(i * .42)) for i in range(25)]
        M.tube([(x, y, z) for y, z in sp], [.010 - .00015 * i for i in range(25)], IR, n=14)
        M.tube(ps([(-.038, .50), (-.045, .455), (.03, .425), (.10, .46), (.15, .54), (.21, .60)]), .0085, IR, n=10)
        for y, wd in ((-.268, .085), (.302, .085)): M.box((.075, wd, .014), (x, y, .007), IR, b=.004); M.hexbolt(.008, (x, y + (-.022 if y < 0 else .022), .014), BR)
        for y, z in ((-.17, .435), (.0, .415)): pass
    M.tube([(-W / 2 + .13, .06, .245), (W / 2 - .13, .06, .245)], .009, IR)
    # seat slats follow the frame's dip, back slats lean
    seat = [(-.222, .441, 4), (-.142, .4235, 6), (-.060, .4145, 3), (.022, .4095, 0), (.104, .4105, -2)]
    back = [(.170, .485, 72), (.196, .575, 74), (.220, .665, 76), (.243, .755, 77), (.262, .842, 78)]
    for i, (y, z, a) in enumerate(seat + back):
        lean = -a if i < 5 else a; t = .030; dx = M.rnd(-.003, .003); M.push((dx, y, z), (lean + M.rnd(-.5, .5), M.rnd(-.12, .12), M.rnd(-.12, .12)))
        bow = M.rnd(-.002, .002)
        M.box((W, .070, t), (0, 0, 0), TK, b=.0055, seg=3, cuts=8, deform=lambda v, bow=bow: Vector((v.x, v.y, v.z + bow * math.cos(v.x * 2.2) + .0006 * mnoise.noise(v * 14))))
        for sx in (-1, 1): M.lathe([(.0095, 0), (.0088, .003), (.005, .0052), (0, .0058)], BR, at=(sx * (W / 2 - .13), 0, t / 2 - .0004), n=20)
        M.pop()


def street_lamp(M):
    P = dict(kind='galv', c='#9fa5a7', dirt=.45, ground=.35, dust=.1, rust=.06); HD = dict(kind='paint', c='#8d9296', r=.42, dirt=.4, dust=.3, peel=2.); BK = dict(kind='dark', dirt=.4)
    M.lathe([(.084, .02), (.084, 1.30), (.0835, 1.315), (.066, 1.36), (.060, 1.38), (.052, 4.0), (.0385, 6.55)], P, n=56, b=.0)
    M.box((.34, .34, .022), (0, 0, .011), P, b=.004); M.torus(.0865, .006, (0, 0, .024), P, m=8)
    for a in range(4):
        x, y = .125 * (1 if a in (0, 3) else -1), .125 * (1 if a < 2 else -1); M.cyl(.012, .05, (x, y, .04), P, b=.002); M.hexbolt(.017, (x, y, .022), P)
        M.extr([(0, 0), (.055, 0), (0, .09)], .008, P, at=(math.cos(a * pi / 2 + pi / 4) * .082, math.sin(a * pi / 2 + pi / 4) * .082, .022), rot=(90, 0, a * 90 + 45), b=.0015)
    # access door, facing the road side
    f = lambda u, v, r: ((r) * math.sin((v - .5) * 1.25), -(r) * math.cos((v - .5) * 1.25), .55 + .52 * u)
    M.sheet(lambda u, v: f(u, v, .0862), 4, 14, P, th=.003, bevel=.001); M.lathe([(.008, 0), (.008, .003), (.006, .004)], BK, at=(0, -.0872, 1.02), axis='y', rot=(180, 0, 0), n=3)
    M.extr([(x, y) for x, y in rrect(.07, .035, .004, 3)], .001, dict(kind='flat', c='#e7c51f', r=.4), at=(0, -.0785 - .0065, 1.18), rot=(90, 0, 0), b=.0002); M.text('014 227', .013, (0, -.0858, 1.18), dict(kind='flat', c='#111111'), rot=(90, 0, 0), d=.0003)
    arm = curve([(0, 0, 6.35), (0, 0, 6.62), (0, -.06, 6.90), (0, -.28, 7.07), (0, -.62, 7.13), (0, -.98, 7.165)], 9); M.tube(arm, .029, P, n=28); M.pipe(.047, .029, .20, (0, 0, 6.50), P, b=.003, n=40)
    for z in (6.45, 6.55): M.hexbolt(.0065, (.046, 0, z), P, axis='x')
    M.push((0, -1.20, 7.19), (-3.5, 0, 0))
    out = [(x, y) for x, y in superell(.235, .60, 5, 56)]
    M.loft([[(x * k, y * k2 - .0, z) for x, y in out] for k, k2, z in [(.93, .97, -.045), (.99, .995, -.040), (1, 1, -.028), (.97, .985, -.004), (.80, .91, .018), (.55, .80, .026)]], HD, b=.001)
    for i in range(9): M.box((.004, .26, .022), (-.064 + i * .016, .09, .034), HD, b=.0012)
    M.box((.17, .30, .003), (0, -.07, -.0455), BK, b=.001)
    for i in range(4):
        for j in range(8): M.box((.022, .022, .006), (-.054 + i * .036, -.195 + j * .036, -.0485), dict(kind='flat', c='#e9e6d4', r=.2), b=.002); M.ball(.0062, (-.054 + i * .036, -.195 + j * .036, -.052), dict(kind='flat', c='#f3e89a', r=.15), n=12, squash=.6)
    M.box((.185, .315, .003), (0, -.07, -.0585), dict(glass='#dfe8ea', a=.18), b=.001); M.box((.196, .012, .016), (0, .092, -.052), HD, b=.002); M.box((.196, .012, .016), (0, -.232, -.052), HD, b=.002); [M.box((.012, .33, .016), (s * .096, -.07, -.052), HD, b=.002) for s in (-1, 1)]
    M.pipe(.043, .0295, .15, (0, .245, -.004), HD, axis='y', b=.003); M.cyl(.030, .035, (0, .06, .045), BK, b=.004); M.pop()

def heritage_lamp(M):
    I = dict(kind='paint', c='#141a17', r=.33, wear=.22, rust=.5, dirt=.55, ground=.4, dust=.25, peel=2.); BR = dict(kind='steel', c='#b28b46', r=.35, dirt=.6)
    # fluted cast column
    M.lathe([(.205, 0), (.205, .05), (.190, .065), (.190, .10), (.165, .125), (.150, .17), (.158, .20), (.158, .62), (.148, .65), (.158, .672), (.152, .70), (.105, .74), (.088, .80), (.094, .82), (.094, .845), (.078, .865)], I, n=72, b=.003)
    M.box((.11, .008, .30), (0, -.157, .41), I, b=.003); M.box((.086, .008, .27), (0, -.160, .41), I, b=.0025); M.hexbolt(.006, (0, -.163, .52), BR, axis='y', rot=(180, 0, 0))
    n = 96; fl = lambda r, z: [((r * (1 - .055 * max(0, math.cos(12 * a)) ** 1.0)) * math.cos(a), (r * (1 - .055 * max(0, math.cos(12 * a)))) * math.sin(a), z) for a in [2 * pi * j / n for j in range(n)]]
    M.loft([fl(.070 - .021 * i / 12, .855 + i * 1.62 / 12) for i in range(13)], I)
    M.lathe([(.052, 2.45), (.068, 2.47), (.072, 2.49), (.068, 2.51), (.050, 2.53), (.046, 2.60), (.060, 2.62), (.060, 2.64), (.040, 2.665), (.034, 2.80), (.050, 2.83), (.052, 2.86), (.030, 2.88), (.030, 2.94)], I, n=56, b=.0015)
    M.tube([(-.30, 0, 2.62), (.30, 0, 2.62)], .0125, I); [M.ball(.022, (s * .305, 0, 2.62), I) for s in (-1, 1)]
    # four sided lantern
    z0, z1, a0, a1 = 2.99, 3.42, .115, .205; sq = lambda a, z: [(a, a, z), (-a, a, z), (-a, -a, z), (a, -a, z)]
    M.box((.27, .27, .022), (0, 0, z0 - .008), I, b=.004); M.box((a1 * 2 + .036, a1 * 2 + .036, .024), (0, 0, z1), I, b=.005)
    for (x, y, _), (u, v, _) in zip(sq(a0, 0), sq(a1, 0)):
        M.tube([(x, y, z0), (u, v, z1)], .0105, I, sect=superell(2, 2, 6, 16)); M.tube(curve([(x * .18, y * .18, 2.90), (x * .8, y * .8, 2.915), (x * 1.02, y * 1.02, z0 - .012)], 6), .008, I, n=12)
        M.ball(.017, (u * 1.03, v * 1.03, z1 + .026), I, squash=1.3)
    for k in range(4):
        M.push(rot=(0, 0, 90 * k)); G_ = dict(glass='#e9efec', a=.16, r=.05)
        M.loft([[(x * (a0 - .006), -a0, z0 + .004), (x * (a1 - .008), -a1, z1 - .008)] for x in (-1, 1)], G_, loop=False, caps=(False, False), solid=.003); 
        M.loft([[(p * w, -d, z) for p in (-1, 1)] for w, d, z in [(a1 + .018, a1 + .018, z1 + .012), (.150, .150, z1 + .085), (.078, .078, z1 + .125)]], I, loop=False, caps=(False, False), solid=.004); M.pop()
    M.lathe([(.088, z1 + .118), (.092, z1 + .13), (.070, z1 + .15), (.066, z1 + .205), (.088, z1 + .215), (.080, z1 + .235), (.035, z1 + .262), (.018, z1 + .275), (.026, z1 + .295), (.018, z1 + .318), (.007, z1 + .335), (.004, z1 + .375), (0, z1 + .378)], I, n=48, b=.0012)
    M.cyl(.030, .07, (0, 0, z0 + .035), dict(kind='flat', c='#d8d2c4', r=.4)); M.lathe([(.020, z0 + .07), (.024, z0 + .09), (.050, z0 + .15), (.054, z0 + .185), (.044, z0 + .22), (.022, z0 + .24), (0, z0 + .243)], dict(kind='flat', c='#f4ecd8', r=.18), n=36)

def wheelie_bin(M):
    P = dict(kind='plastic', scuff=(.6, .5), c='#22492f', r=.55, grain=2.5, fade=.45, dirt=.75, ground=.6, dust=.35); RB = dict(kind='rubber', dirt=.7, ground=.6); BK = dict(BLK, dirt=.7, ground=.5); ST = dict(kind='galv', dirt=.6)
    def sec(t):   # t 0..1 up the body
        w = .43 + .125 * t; d0 = -(.235 + .115 * t); d1 = .255 + .035 * t; return w, d0, d1
    def ring(t, z, grow=0., r=.05):
        w, a, b = sec(t); return [(x, y + (a + b) / 2, z) for x, y in rrect(w + 2 * grow, b - a + 2 * grow, r, 6)]
    H = .93; out = [ring(0, .035, -.02, .04), ring(.0, .055, -.002), ring(.02, .075)] + [ring(t, .075 + t * (H - .075)) for t in (.1, .25, .45, .65, .80, .905)] + [ring(.91, .875, .012), ring(.99, .925, .014), ring(1, .945, .012), ring(1, .945, -.012), ring(.9, .87, -.006), ring(.45, .47, -.006), ring(.02, .085, -.008)]
    M.loft(out, P, b=.0025, angle=40)
    # reinforcing ribs and front lip
    for x in (-.17, .17): M.box((.018, .010, .52), (x * 1.03, -(.235 + .115 * .5) - .002, .50), P, rot=(8 - 1, 0, 0), b=.004, seg=3)
    M.box((.36, .040, .030), (0, -.372, .905), P, b=.008, seg=3); M.text('No. 27', .085, (0, -(.235 + .115 * .567) - .0022, .56), dict(kind='flat', c='#d9d6cc', r=.5), rot=(97.5, 0, 0), d=.0006, w=.006); M.text('NO HOT ASHES', .030, (0, -(.235 + .115 * .85) - .0036, .815), P, rot=(97.5, 0, 0), d=.0022, w=.004); M.text('240 L', .034, (0, -(.235 + .115 * .17) - .0030, .20), P, rot=(97.5, 0, 0), d=.0022, w=.004)
    # hinge handle at the rear
    for s in (-1, 1):
        M.extr([(.0, -.03), (.075, -.004), (.088, .012), (.078, .030), (.0, .035)], .030, P, at=(s * .20, .285, .915), rot=(90, 0, 90), b=.004)
        M.push((s * .245, .235, .10), axis='x'); M.lathe([(.034, -.024), (.075, -.028), (.094, -.024), (.1, -.012), (.1, .012), (.094, .024), (.075, .028), (.034, .024)], RB, n=56, b=.002); M.lathe([(.074, -.0295), (.070, -.022), (.036, -.018), (.030, -.031), (.0, -.032)], BK, n=48, b=.001); M.lathe([(0, .032), (.030, .031), (.036, .018), (.070, .022), (.074, .0295)], BK, n=48, b=.001)
        for i in range(5): M.box((.030, .007, .008), (.052 * math.cos(i * 1.2566), .052 * math.sin(i * 1.2566), s * .022), BK, rot=(0, 0, i * 72), b=.002)
        M.pop()
    M.cyl(.0105, .52, (0, .235, .10), ST, axis='x'); M.cyl(.0135, .44, (0, .362, .928), P, axis='x', b=.002)
    for s in (-1, 1): M.box((.05, .09, .10), (s * .175, .20, .10), P, b=.01, seg=3)
    M.part_node('lid', (0, .362, .928)); hinge = Vector((0, .362, .928)); w = .585
    def lid(u, v):
        x = (u - .5) * w; y = .345 - .745 * v; e = min(1, min(u, 1 - u) * 9) ** .5; q = min(1, min(v, 1 - v) * 11) ** .5
        return (x * (1 - 0), y, .952 + .038 * e * q + .014 * math.sin(pi * v) * e)
    M.sheet(lid, 40, 48, P, th=.005); rim = [lid(i / 20, 0) for i in range(21)] + [lid(1, i / 24) for i in range(1, 25)] + [lid(1 - i / 20, 1) for i in range(1, 21)] + [lid(0, 1 - i / 24) for i in range(1, 24)]
    M.tube([(x, y, z - .006) for x, y, z in rim], 1, P, sect=[(x, y) for x, y in rrect(.010, .026, .003, 3)], up=(0, 0, 1), closed=True)
    for x in (-.17, .17): M.box((.045, .055, .016), (x, -.405, .950), P, b=.006, seg=3)
    for x in (-.12, .12): M.box((.040, .035, .024), (x, .352, .938), P, b=.006)
    M.root()

def litter_bin(M):
    G_ = dict(kind='paint', c='#1b1d1f', r=.38, wear=.35, dirt=.6, ground=.5, dust=.3, peel=2.); W = dict(kind='wood', t='teak_veneer', tint='#e4d2b2', sat=.68, grey=.75, r=.7, dirt=.6, ground=.25, vary=.22); S = dict(kind='steel', c='#c8c7c3', r=.3, dirt=.6); GA = dict(kind='galv', dirt=.8, dust=.3)
    M.lathe([(.20, 0), (.20, .012), (.06, .016), (.06, .10)], G_, n=56, b=.002, at=(0, 0, 0))
    for i in range(4): a = pi / 4 + i * pi / 2; M.hexbolt(.010, (.16 * math.cos(a), .16 * math.sin(a), .013), GA)
    for z in (.12, .80): M.ring([(.232, -.022), (.238, -.022), (.238, .022), (.232, .022)], G_, at=(0, 0, z), n=72, b=.001)
    M.cyl(.236, .012, (0, 0, .104), G_, n=72)
    n = 22
    for i in range(n):
        a = 2 * pi * (i + .5) / n; M.push((.254 * math.cos(a), .254 * math.sin(a), .465 + M.rnd(-.003, .003)), (M.rnd(-.3, .3), 0, math.degrees(a))); M.box((.030, .058, .75), (0, 0, 0), W, b=.006, seg=3, cuts=3)
        for z in (-.345, .335): M.rivet(.0085, (.0148, 0, z), S, axis='x')
        M.pop()
    M.part_node('liner', (0, 0, .11)); M.lathe([(0, .115), (.205, .115), (.212, .125), (.222, .83), (.229, .838), (.229, .842), (.218, .842), (.208, .13), (0, .121)], GA, n=64, b=.0008)
    for s in (-1, 1): M.tube(fillet([(s * .221, -.045, .80), (s * .221, -.045, .775), (s * .221, .045, .775), (s * .221, .045, .80)], .015), .004, GA)
    M.root()
    for i in range(3): a = pi / 2 + i * 2 * pi / 3; M.tube([(.243 * math.cos(a), .243 * math.sin(a), .80), (.243 * math.cos(a), .243 * math.sin(a), 1.035)], .012, G_)
    M.lathe([(.283, 1.02), (.283, 1.045), (.270, 1.062), (.20, 1.098), (.10, 1.122), (0, 1.130), (0, 1.126), (.10, 1.118), (.20, 1.094), (.262, 1.060), (.277, 1.043), (.277, 1.02)], G_, n=80, b=.0012, caps=(False, False))
    M.push((0, 0, 1.128)); M.lathe([(.05, 0), (.05, .006), (.043, .008), (.036, .002), (0, .002)], S, n=48, b=.001); M.pop()
    M.ring([(.236, -.012), (.262, -.012), (.262, .012), (.236, .012)], G_, at=(0, 0, .85), n=72, b=.002)

def dustbin(M):
    G_ = dict(kind='galv', dirt=.7, ground=.5, rust=.2, dust=.3)
    n = 180; H = .62; rows = []
    def dent(a, z):   # knocks from years of collection
        q = Vector((3 * math.cos(a), 3 * math.sin(a), z * 6)); d = .003 * mnoise.noise(q)
        for a0, z0_, r0, k in ((-1.9, .30, .11, .013), (-.75, .16, .07, .009), (.9, .36, .10, .012), (2.4, .22, .09, .010)): da = (a - a0 + pi) % (2 * pi) - pi; e = ((da * .22) ** 2 + (z - z0_) ** 2) / r0 ** 2; d -= k * math.exp(-e * 2.2) * (1 + .5 * mnoise.noise(q * 2))
        return d
    def wall(z, base): return [((base + .0045 * math.cos(30 * a) * min(1, max(0, (z - .06) / .05)) * min(1, max(0, (.545 - z) / .05)) + dent(a, z)) * math.cos(a), (base + .0045 * math.cos(30 * a) * min(1, max(0, (z - .06) / .05)) * min(1, max(0, (.545 - z) / .05)) + dent(a, z)) * math.sin(a), z) for a in [2 * pi * j / n for j in range(n)]]
    r = lambda z: .200 + .034 * z / H
    zs = [.0, .03, .034, .045, .06, .08, .10, .13, .16, .19, .22, .25, .28, .31, .34, .37, .40, .44, .48, .50, .52, .545, .57, .62]
    M.loft([wall(z, r(z) + (.004 if z in (.03, .034) else 0)) for z in zs], G_, caps=(False, False), solid=.0014)
    M.torus(.2355, .0055, (0, 0, H), G_, n=96); M.cyl(.199, .002, (0, 0, .032), G_, n=72); M.torus(.2025, .004, (0, 0, .005), G_, n=72, m=8)
    for z in (.575,): M.torus(.2325, .0035, (0, 0, z), G_, n=96, m=8)
    for s in (-1, 1):
        for y in (-.05, .05): M.box((.004, .026, .055), (s * .2295, y, .50), G_, b=.001); M.rivet(.005, (s * .2315, y, .515), G_, axis='x', rot=(0, 0, 0 if s > 0 else 180)); M.rivet(.005, (s * .2315, y, .487), G_, axis='x', rot=(0, 0, 0 if s > 0 else 180)); M.pipe(.0075, .0045, .024, (s * .2350, y, .500), G_, axis='y', n=16)
        M.tube(fillet([(s * .2355, -.05, .50), (s * .262, -.052, .458), (s * .262, .052, .458), (s * .2355, .05, .50)], .02), .0042, G_, n=12)
    M.part_node('lid', (0, 0, .63)); M.push((.004, -.003, .012), (1.2, -.8, 0))
    prof = [(.2475, .596), (.2495, .600), (.2485, .628), (.240, .640), (.215, .646), (.205, .654), (.180, .661), (.170, .670), (.10, .690), (.05, .697), (0, .698)]
    M.lathe(prof, G_, n=96, caps=(False, False), solid=.0014); M.torus(.2485, .0035, (0, 0, .597), G_, n=96, m=8)
    M.tube(fillet([(-.055, 0, .694), (-.050, 0, .735), (.050, 0, .735), (.055, 0, .694)], .02), .0045, G_, n=12); [M.box((.028, .024, .003), (s * .062, 0, .6965), G_, b=.001) for s in (-1, 1)]; [M.rivet(.004, (s * .068, 0, .6975), G_) for s in (-1, 1)]
    M.pop(); M.root()

def fire_hydrant(M):
    R = dict(kind='paint', c='#a81d14', r=.36, wear=.5, rust=.85, dirt=.65, ground=.55, dust=.25, peel=5., er=.010); W = dict(R, c='#c9c5b8'); IR = dict(kind='cast', dirt=.6, rust=.35, ground=.5)
    M.lathe([(.165, 0), (.165, .032), (.158, .036), (.112, .040), (.104, .055), (.098, .075), (.094, .10), (.092, .30), (.094, .36), (.110, .385), (.118, .41), (.118, .56), (.110, .585), (.108, .60), (.146, .606), (.148, .610), (.148, .634), (.144, .638)], R, n=72, b=.002)
    for i in range(8):
        a = 2 * pi * (i + .5) / 8; M.hexbolt(.0125, (.138 * math.cos(a), .138 * math.sin(a), .035), IR, h=.012); M.hexbolt(.0105, (.130 * math.cos(a), .130 * math.sin(a), .667), R, h=.011)
    M.lathe([(.148, .638), (.149, .642), (.149, .662), (.144, .667), (.112, .669), (.106, .69), (.098, .72), (.078, .755), (.050, .778), (.036, .786), (.034, .800), (.040, .803), (.040, .812), (.030, .816), (0, .816)], R, n=72, b=.0018)
    for i in range(6): a = 2 * pi * i / 6; M.tube(curve([(.108 * math.cos(a), .108 * math.sin(a), .690), (.099 * math.cos(a), .099 * math.sin(a), .722), (.079 * math.cos(a), .079 * math.sin(a), .757), (.048 * math.cos(a), .048 * math.sin(a), .781)], 4), .0065, R, n=10)
    M.lathe([(.0205, .814), (.019, .852), (.0165, .855)], IR, n=5, smooth=False, b=.0015)
    def outlet(at, rot, r, cap):
        M.push(at, rot, 'y'); M.lathe([(r * 1.12, .0), (r * 1.08, .052), (r * 1.45, .056), (r * 1.45, .072), (r * 1.02, .076), (r * 1.02, .082)], R, n=56, b=.0015)
        c = [(r * 1.24, .080), (r * 1.26, .084), (r * 1.26, .118), (r * 1.18, .127), (r * .62, .133), (r * .60, .136)]; M.lathe(c, cap, n=56, b=.0015)
        for i in range(10): a = 2 * pi * i / 10; M.box((.010, .012, .030), (r * 1.27 * math.cos(a), r * 1.27 * math.sin(a), .100), cap, rot=(0, 0, math.degrees(a)), b=.0025)
        M.lathe([(.0175, .134), (.0165, .166), (.0145, .169)], cap, n=5, smooth=False, b=.0014); M.pop()
    # side hose outlets and the large front one; axis y after rot points outward
    outlet((-.085, 0, .485), (0, 0, 90), .038, W); outlet((.085, 0, .485), (0, 0, -90), .038, W); outlet((0, -.085, .470), (0, 0, 180), .062, W)
    for s, y in ((-1, .0), (1, .0)):
        a, b = Vector((s * .188, -.004, .438)), Vector((s * .087, -.068, .392)); N = 17
        for i in range(N):
            t = i / (N - 1); p = a.lerp(b, t); p.z -= .060 * 4 * t * (1 - t); q = a.lerp(b, min(1, t + .04)); q.z -= .060 * 4 * min(1, t + .04) * (1 - min(1, t + .04)); d = (q - p) if i < N - 1 else (b - a)
            e = d.to_track_quat('X', 'Z').to_euler(); M.push(p, tuple(math.degrees(v) for v in e)); M.tube([(x, y_, 0) for x, y_ in rr2(.0052, .0036)], .0014, IR, n=8, closed=True, rot=(90 if i % 2 else 0, 0, 0)); M.pop()

def rr2(L, r): return [(L * (1 if -pi / 2 < t <= pi / 2 else -1) + r * math.cos(t), r * math.sin(t)) for t in [-pi / 2 + .01 + pi * i / 6 for i in range(7)] + [pi / 2 + .01 + pi * i / 6 for i in range(7)]]

def traffic_cone(M):
    O = dict(kind='plastic', scuff=(.6, .7), c='#d9430f', r=.5, grain=1.5, fade=.35, dirt=.8, ground=.5, dust=.2); W = dict(kind='plastic', scuff=(.8, .6), c='#dcdcd6', r=.35, grain=.4, dirt=.75, dust=.1, fade=.2); B = dict(kind='rubber', c='#232222', dirt=.8, ground=.7)
    M.loft([[(x, y, z) for x, y in rrect(w, w, r, 6)] for w, r, z in [(.39, .045, 0), (.40, .05, .006), (.40, .05, .026), (.385, .05, .036), (.32, .06, .040)]], B, b=.002)
    for i in range(4):
        a = i * pi / 2; M.box((.07, .022, .012), (.165 * math.cos(a), .165 * math.sin(a), .040), B, rot=(0, 0, math.degrees(a)), b=.004)
    r = lambda z: .142 - (z - .045) * .1665; lean = lambda v: Vector((v.x + .006 * (v.z / .7) ** 2, v.y - .004 * (v.z / .7) ** 2, v.z))
    M.lathe([(.158, .036), (.156, .048), (.146, .054), (r(.075), .075)] + [(r(z), z) for z in (.15, .235, .3, .4, .5, .6, .70)] + [(.0325, .735), (.030, .742), (.0245, .744), (.0225, .738), (.026, .70), (r(.4) - .005, .4)], O, n=72, caps=(False, False), b=.0008, deform=lean)
    for a, b in ((.255, .375), (.475, .575)): M.lathe([(r(a) - .0005, a - .0004), (r(a) + .0011, a), (r(b) + .0011, b), (r(b) - .0005, b + .0004)], W, n=72, caps=(False, False), deform=lean)

def bollard(M):
    I = dict(kind='paint', c='#15181a', r=.36, wear=.45, rust=.7, dirt=.6, ground=.6, dust=.3, peel=4., er=.010); W = dict(kind='paint', scuff=(1.2, .5), c='#d8d6cf', r=.4, dirt=.6, wear=.3, under='rust')
    M.lathe([(.122, 0), (.122, .05), (.112, .062), (.108, .10), (.100, .115), (.090, .135), (.082, .17), (.080, .62)], I, n=72, b=.003)
    M.lathe([(.080, .62), (.0815, .621), (.0808, .70), (.079, .701)], W, n=72, caps=(False, False)); M.lathe([(.079, .70), (.078, .84), (.088, .85), (.092, .862), (.088, .875), (.078, .885), (.072, .90), (.082, .925), (.088, .955), (.082, .985), (.062, 1.010), (.030, 1.022), (.022, 1.03), (.020, 1.045), (.012, 1.056), (0, 1.058)], I, n=72, b=.0015)
    for i in range(8): a = i * pi / 4; M.tube([(.0815 * math.cos(a), .0815 * math.sin(a), .18), (.0800 * math.cos(a), .0800 * math.sin(a), .60)], .0065, I, n=12)

def stop_sign(M):
    P = dict(kind='galv', dirt=.5, ground=.4, rust=.1); RED = dict(kind='paint', c='#a5131a', r=.34, fade=.3, dirt=.45, dust=.05, peel=.4); WH = dict(kind='paint', c='#dedcd6', r=.34, dirt=.4, dust=.05, peel=.3); H = 2.9; AL = dict(kind='steel', c='#b5b7b8', r=.42, dirt=.4)
    # perforated square post
    s = .0255; M.loft([[(x, y, z) for x, y in rrect(2 * s, 2 * s, .004, 3)] for z in (0, H * .33, H * .66, H)], P, b=.0005)
    for i in range(57):
        for k in range(4): M.push((0, 0, .05 + i * .05), (0, 0, 90 * k)); M.cyl(.0056, .0012, (0, -s - .0001, 0), dict(kind='flat', c='#141414', r=.9), axis='y', n=16, b=.0001); M.pop()
    M.loft([[(x, y, z) for x, y in rrect(.063, .063, .005, 3)] for z in (0, .30)], P, b=.001); M.hexbolt(.008, (0, -.0315, .2), P, axis='y', rot=(180, 0, 0))
    z = 2.50; oc = lambda r: [(r / math.cos(pi / 8) * math.cos(pi / 8 + i * pi / 4), r / math.cos(pi / 8) * math.sin(pi / 8 + i * pi / 4)) for i in range(8)]; oct_ = lambda r, c: [(p.x, p.y) for p in fillet([(x, y, 0) for x, y in oc(r)], c, 5, True)]
    M.push((0, -s - .0022, z), (90, 0, 0)); M.extr(oct_(.381, .04), .0032, AL, b=.0005); M.extr(oct_(.3795, .039), .0004, WH, at=(0, 0, .0018), b=0); M.extr(oct_(.361, .032), .0004, RED, at=(0, 0, .0021), b=0)
    M.text('STOP', .335, (0, .004, .0024), WH, d=.0004, sx=.66, w=.016)
    for y in (-.24, .24): M.hexbolt(.008, (0, y, .0022), AL)
    M.pop(); [M.hexbolt(.008, (0, s, z + y), P, axis='y') for y in (-.24, .24)]

def bike_rack(M):
    S = dict(kind='steel', c='#c5c6c6', r=.33, dirt=.5, brush=.8, dust=.05, ground=.15)
    for i in range(3):
        x = (i - 1) * .80; p = fillet([(x, -.375, .006), (x, -.375, .80), (x, .375, .80), (x, .375, .006)], .16, 12); M.tube(p, .0242, S, n=28)
        M.tube([(x, -.375, .42), (x, .375, .42)], .0168, S, n=20)
        for y in (-.375, .375):
            M.cyl(.075, .008, (x, y, .010), S, b=.0015, n=48); M.lathe([(.034, .014), (.031, .016), (.0245, .024)], S, at=(x, y, 0), n=40)
            for k in range(3): a = k * 2 * pi / 3 + .5; M.hexbolt(.0075, (x + .053 * math.cos(a), y + .053 * math.sin(a), .013), S)
    for y in (-.375, .375): M.extr([(-1.02, -.05), (1.02, -.05), (1.02, .05), (-1.02, .05)], .006, S, at=(0, y, .003), b=.0015)

def concrete_barrier(M):
    C = dict(kind='concrete', c='#aaa69b', dirt=.6, ground=.75, dust=.1, bump=1.3, rain=.9, dirtc='#4b463d', scuff=(.62, .85)); ST = dict(kind='galv', rust=.5, dirt=.6); L = 2.4
    pr = [(-.305, 0), (-.305, .075), (-.13, .33), (-.078, .80), (.078, .80), (.13, .33), (.305, .075), (.305, 0)]
    def chip(v):
        n = mnoise.noise(v * 7) + .5 * mnoise.noise(v * 19); e = max(0, n - .32); q = .0025 * mnoise.noise(v * 3); d = .05 * e if v.z < .10 or v.z > .76 or abs(v.x) > L / 2 - .04 else 0
        return Vector((v.x - math.copysign(d, v.x) * (abs(v.x) > L / 2 - .04), v.y * (1 - d * 1.5) + q, v.z - (d * .7 if v.z > .7 else 0)))
    sl = [M.box((.45, 1, .10), (x, 0, .02), tool=True) for x in (-.62, .62)]; sl += [M.box((.09, .06, .9), (s * L / 2, 0, .4), tool=True) for s in (-1, 1)]
    P = [(p.x, p.y) for p in fillet([(x, y, 0) for x, y in pr], [0, .02, .10, .02, .02, .10, .02, 0], 4)]
    rows = 60; M.loft([[(-L / 2 + L * i / rows, y, z) for y, z in resample(P, 90)] for i in range(rows + 1)], C, b=.006, angle=50, cut=sl, deform=chip)
    for s in (-1, 1):
        for z in (.20, .60): M.torus(.030, .008, (s * (L / 2 + .002), 0, z), ST, n=28)
    for x in (-.75, .75): M.tube(fillet([(x - .07, 0, .77), (x - .06, 0, .845), (x + .06, 0, .845), (x + .07, 0, .77)], .03), .008, ST)

def resample(P, n):
    P = [Vector((*p, 0)) for p in P]; P.append(P[0]); D = [0.]
    for a, b in zip(P, P[1:]): D.append(D[-1] + (b - a).length)
    keep = list(D[:-1]); extra = [D[-1] * i / n for i in range(n)]; ts = sorted(set([round(x, 5) for x in keep] + [round(x, 5) for x in extra if min(abs(x - k) for k in keep) > D[-1] / n * .4])); o = []; i = 0
    for t in ts:
        while i < len(D) - 2 and D[i + 1] < t: i += 1
        p = P[i].lerp(P[i + 1], (t - D[i]) / max(1e-9, D[i + 1] - D[i])); o.append((p.x, p.y))
    return o

def parking_meter(M):
    P = dict(kind='galv', dirt=.5, ground=.4); G_ = dict(kind='paint', c='#4b5458', r=.38, wear=.4, dirt=.6, dust=.25, peel=3.); S = dict(kind='steel', c='#c9c8c4', r=.28, dirt=.6); BK = dict(kind='dark', dirt=.3); Y = dict(kind='flat', c='#d9b51c', r=.4)
    M.lathe([(.075, 0), (.075, .010), (.035, .016), (.030, .022)], P, n=48, b=.001); M.cyl(.0302, 1.12, (0, 0, .57), P, n=40); [M.hexbolt(.008, (.056 * math.cos(a), .056 * math.sin(a), .010), P) for a in (pi / 4, 3 * pi / 4, 5 * pi / 4, 7 * pi / 4)]
    M.lathe([(.040, 1.08), (.042, 1.085), (.042, 1.145), (.052, 1.155), (.052, 1.165)], G_, n=48, b=.0015)
    # body with domed head, front face -Y
    o = [(-.075, 1.16), (.075, 1.16), (.088, 1.20), (.092, 1.32), (.092, 1.38)] + [(.092 * math.cos(a), 1.40 + .088 * math.sin(a)) for a in [pi * i / 20 for i in range(1, 20)]] + [(-.092, 1.38), (-.092, 1.32), (-.088, 1.20)]
    M.extr(o, .105, G_, rot=(90, 0, 0), b=.014, seg=5, angle=50); M.extr([(x * .84, (y - 1.32) * .88 + 1.325) for x, y in o], .008, G_, at=(0, -.054, 0), rot=(90, 0, 0), b=.003, seg=3)
    win = [(-.062, 1.395), (.062, 1.395)] + [(.062 * math.cos(a), 1.40 + .058 * math.sin(a)) for a in [pi * i / 16 for i in range(17)]]
    M.extr(win, .004, BK, at=(0, -.0575, 0), rot=(90, 0, 0), b=.001); M.box((.082, .003, .030), (0, -.0595, 1.418), dict(kind='flat', c='#8d9a83', r=.25), b=.0006); M.text('1:45', .024, (0, -.0612, 1.418), dict(kind='flat', c='#1d231b'), rot=(90, 0, 0), d=.0002); M.extr(win, .002, dict(glass='#dfe6e6', a=.07), at=(0, -.0635, 0), rot=(90, 0, 0), b=.0005)
    M.box((.110, .005, .034), (0, -.0585, 1.348), S, b=.001); M.box((.0035, .004, .024), (.028, -.0615, 1.348), BK, b=.0004); M.box((.044, .004, .0035), (-.022, -.0615, 1.352), BK, b=.0004)
    M.box((.110, .003, .046), (0, -.0578, 1.292), Y, b=.0006); M.text('PAY HERE', .0175, (0, -.0594, 1.300), BK, rot=(90, 0, 0), d=.0002); M.text('2 HOUR LIMIT', .0105, (0, -.0594, 1.281), BK, rot=(90, 0, 0), d=.0002)
    M.box((.120, .010, .060), (0, -.055, 1.215), G_, b=.004, seg=3); M.lathe([(.017, 0), (.0165, .006), (.012, .008), (.010, .006), (0, .006)], S, at=(0, -.060, 1.215), rot=(180, 0, 0), axis='y', n=32); M.box((.002, .004, .010), (0, -.0665, 1.215), BK, b=.0003)

def manhole_cover(M):
    I = dict(kind='cast', c='#38352f', r=.52, wear=.45, er=.004, polish=.95, rust=.12, rain=0., dirt=.9, dust=.12, dirtc='#5d5142')
    M.ring([(.332, 0), (.40, 0), (.40, .012), (.385, .050), (.345, .052), (.345, .034), (.332, .034)], I, n=120, b=.002)
    M.part_node('cover', (0, 0, .034)); M.lathe([(0, .020), (.3425, .020), (.3435, .046), (.340, .0485), (.322, .0485), (.320, .0455), (0, .0455)], I, n=120, b=.0008)
    q = .0225
    for i in range(-14, 15):
        for j in range(-14, 15):
            x, y = i * q + (j % 2) * q / 2, j * q * .9; r = math.hypot(x, y)
            if r < .300 and not (r < .085) and not (.150 < r < .178) and not (abs(r - .245) < .001): M.lathe([(.0078, .0452), (.0070, .0485), (.0064, .049)], I, at=(x, y, 0), n=6, smooth=False, rot=(0, 0, 30))
    M.ring([(.153, .0450), (.153, .0485), (.175, .0485), (.175, .0450)], I, n=96, b=.0008); M.ring([(.066, .0450), (.066, .0485), (.082, .0485), (.082, .0450)], I, n=64, b=.0008); M.text('WATER', .030, (0, 0, .0468), I, d=.0036)
    for s in (-1, 1): M.box((.034, .014, .006), (s * .286, 0, .0475), I, b=.001); M.box((.024, .006, .0065), (s * .286, 0, .0477), dict(kind='flat', c='#0d0c0b', r=.9), b=.0002)
    M.root()

def mailbox(M):
    G_ = dict(kind='galv', c='#aeb3b4', dirt=.6, dust=.3, rust=.14, ground=.0); W = dict(kind='wood', t='oak_veneer_03', tint='#c9b494', sat=.65, grey=.9, r=.75, dirt=.5, ground=.6, vary=.1); R = dict(kind='paint', c='#b01c17', r=.35, wear=.5, dirt=.4); BT_ = dict(kind='galv', dirt=.6, rust=.3)
    M.box((.09, .09, 1.06), (0, .02, .53), W, b=.005, seg=3, cuts=6, deform=lambda v: v + Vector((.002 * math.sin(v.z * 3), .0015 * mnoise.noise(v * 6), 0))); M.box((.14, .50, .022), (0, 0, 1.071), W, b=.003); M.tube([(0, .055, .74), (0, .21, 1.05)], 1, W, sect=[(x, y) for x, y in rrect(.045, .045, .003, 2)]) if False else M.box((.045, .045, .36), (0, .135, .905), W, rot=(-38, 0, 0), b=.003)
    w, h, L = .083, .110, .48; arch = [(-w, 0), (w, 0), (w, h)] + [(w * math.cos(a), h + w * math.sin(a)) for a in [pi * i / 24 for i in range(1, 25)]]; z = 1.084
    n = 26
    sh = [[(x, y, z + q) for x, q in resample(arch, 80)] for y in [-L / 2 + L * i / 12 for i in range(13)]]; M.loft(sh, G_, caps=(False, True), solid=.0012)
    for y in (-L / 2 + .02, -L / 2 + .06, L / 2 - .02): M.loft([[(x * k, y + d, z + .001 + (q - .001) * (1 + (k - 1) * .5)) for x, q in resample(arch, 80)] for d, k in ((-.005, 1.0), (-.002, 1.028), (.002, 1.028), (.005, 1.0))], G_, caps=(False, False))
    M.part_node('door', (0, -L / 2, z)); M.push((0, -L / 2 - .004, z), (9, 0, 0)); M.extr([(x * 1.03, q * 1.01) for x, q in arch], .0016, G_, rot=(90, 0, 0), b=.0004); M.extr([(x * .80, q * .80 + .02) for x, q in arch], .004, G_, rot=(90, 0, 0), at=(0, -.001, 0), b=.0018, seg=3)
    M.loft([[(x * 1.035, y, q * 1.012) for x, q in arch[2:]] for y in (-.0008, .014)], G_, loop=False, caps=(False, False), solid=.0012); M.box((.024, .018, .0016), (0, -.010, .196), G_, b=.0004); M.tube(fillet([(-.012, -.016, .196), (-.012, -.016, .178), (.012, -.016, .178), (.012, -.016, .196)], .005), .0016, G_, n=8); M.pop(); M.root()
    M.part_node('flag', (w + .004, -.10, z + .06)); M.push((w + .003, -.10, z + .06), (0, 0, 0)); M.box((.0022, .016, .175), (.001, 0, .070), R, b=.0008); M.box((.0022, .062, .042), (.001, .030, .150), R, b=.0008); M.hexbolt(.0045, (.002, 0, 0), BT_, axis='x'); M.pop(); M.root()
    M.text('418', .062, (-w - .0014, 0, z + .062), dict(kind='flat', c='#141414', r=.5), rot=(90, 0, -90), d=.0006); [M.screw(.004, (s * .055, y, 1.082), BT_, kind='pan') for s in (-1, 1) for y in (-.246, .246)]

def traffic_light(M):
    P = dict(kind='galv', dirt=.45, ground=.35, rust=.06); B = dict(kind='plastic', c='#161718', r=.5, dirt=.5, dust=.35, fade=.4); BK = dict(kind='dark', dirt=.3); H = 3.2
    M.lathe([(.057, 0), (.057, 3.05), (.055, 3.056), (.058, 3.06), (.058, 3.075), (.040, 3.09), (0, 3.095)], P, n=48); M.lathe([(.12, 0), (.12, .014), (.062, .02), (.058, .05)], P, n=48, b=.002); [M.hexbolt(.011, (.095 * math.cos(a), .095 * math.sin(a), .013), P) for a in (.8, 2.37, 3.94, 5.5)]
    z0 = 2.45; w = .30; hh = .30; M.push((0, -.24, z0))
    M.extr([(x, y) for x, y in rrect(.52, 1.16, .07, 8)], .003, dict(kind='paint', c='#101112', r=.6, dirt=.4, dust=.2), at=(0, .02, .0), rot=(90, 0, 0), b=.0008); M.extr([(x, y) for x, y in rrect(.50, 1.14, .062, 8)], .0008, dict(kind='flat', c='#d9d8d2', r=.5), at=(0, .0180, 0), rot=(90, 0, 0), b=0, holes=[[(x, y) for x, y in rrect(.468, 1.108, .05, 8)]])
    lens = [('#c40f12', '#5e0a0b'), ('#c98a10', '#6a4a08'), ('#0fa06c', '#075a3e')]
    for i, (c, d) in enumerate(lens):
        z = .305 - i * .305; M.extr([(x, y) for x, y in rrect(.300, .300, .035, 6)], .135, B, at=(0, .055, z), rot=(90, 0, 0), b=.010, seg=3); M.extr([(x, y) for x, y in rrect(.286, .286, .03, 6)], .022, B, at=(0, -.022, z), rot=(90, 0, 0), b=.005, seg=3)
        M.push((0, -.034, z), (180, 0, 0), 'y'); M.ring([(.100, -.004), (.116, -.004), (.116, .008), (.108, .012), (.100, .010)], B, n=64); M.lathe([(.102, .002), (.095, .010), (.075, .019), (.045, .026), (0, .029)], dict(kind='flat', c=c if i == 0 else d, r=.12), n=64)
        for q in range(-7, 8):
            for p in range(-7, 8):
                x, y = q * .0125, p * .0125
                if x * x + y * y < .0085: rr_ = math.hypot(x, y); M.lathe([(.0056, 0), (.0040, .0014), (0, .0021)], dict(kind='flat', c=c if i == 0 else d, r=.1), at=(x, y, .0285 - .0275 * (rr_ / .102) ** 2.3), n=6)
        M.pop()
        def visor(u, v, z=z): a = -.62 + (pi + 1.24) * v; L = .02 + .185 * u * (.55 + .45 * math.sin(max(0, min(pi, a)))) ; return (.1165 * math.cos(a), -.036 - L, z + .1165 * math.sin(a) - .035 * u * .9)
        M.sheet(visor, 10, 44, B, th=.0025); [M.box((.012, .010, .03), (-.152, -.012, z + s * .09), BK, b=.002) for s in (-1, 1)]; [M.cyl(.004, .04, (.143, -.03, z + s * .10), P, axis='y') for s in (-1, 1)]
    for z in (-.40, .40): M.tube(fillet([(0, .09, z), (0, .24, z)], 0), .021, P); M.pipe(.068, .0572, .06, (0, .24, z), P, b=.003, n=40); M.box((.12, .05, .05), (0, .115, z), P, b=.005)
    M.tube(curve([(.06, .11, -.44), (.07, .15, -.52), (.05, .20, -.55), (.02, .215, -.50)], 6), .007, dict(kind='rubber')); M.pop()

ALL = {
    park_bench: ('Park bench', 'bench seat street park teak cast iron'),
    street_lamp: ('LED street lamp', 'lamp post light column street road'),
    heritage_lamp: ('Heritage lamp post', 'lamp lantern victorian light street park'),
    wheelie_bin: ('Wheelie bin', 'trash garbage bin rubbish recycling cart'),
    litter_bin: ('Slatted litter bin', 'trash can park street rubbish wood'),
    dustbin: ('Galvanised dustbin', 'trash can garbage metal bin alley'),
    fire_hydrant: ('Fire hydrant', 'hydrant water street cast iron'),
    traffic_cone: ('Traffic cone', 'cone road works safety'),
    bollard: ('Cast iron bollard', 'post bollard street pavement'),
    stop_sign: ('Stop sign', 'sign road street traffic'),
    traffic_light: ('Traffic light', 'signal road street junction'),
    bike_rack: ('Bike rack', 'cycle stand hoop steel street'),
    concrete_barrier: ('Concrete road barrier', 'jersey barrier road works block'),
    parking_meter: ('Parking meter', 'meter street parking coin'),
    manhole_cover: ('Manhole cover', 'utility cover cast iron road drain'),
    mailbox: ('Kerbside mailbox', 'letter box post mail garden street'),
}
