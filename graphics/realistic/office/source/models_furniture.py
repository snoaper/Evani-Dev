from kit import *
TR = lambda *p: Matrix.Translation(p)


def slab(d, loc, m, b=.002, **k):
    """Board with the grain along its longest side."""
    return box(d, loc, m, b=b, g=max(range(3), key=lambda i: d[i]), **k)


def writing_desk():
    wd = mat('walnut', 'walnut_veneer', '#6b4630', .42, 0, .9, tint=.35); top_ = mat('walnut_top', 'black_walnut_veneer_01', '#6f4a33', .36, 0, 1.0, tint=.4); br = mat('brass', 'brushed', '#b98f4f', .28, 1, .05); W, D, H = 1.30, .62, .75
    part('frame'); slab((W, D, .024), (0, 0, H - .012), top_, b=.004, seg=3); slab((W, .018, .055), (0, D / 2 - .012, H + .026), wd, b=.004)
    for sx in (-1, 1):
        for sy in (-1, 1):
            o = tube([(sx * (W / 2 - .07), sy * (D / 2 - .07), H - .10), (sx * (W / 2 - .025), sy * (D / 2 - .035), .018)], lambda t: .0215 - .0085 * t, wd, n=32); lathe([(0, 0), (.0122, 0), (.0132, .004), (.0148, .04), (.0136, .042)], (sx * (W / 2 - .025 + .002), sy * (D / 2 - .035 + .001), 0), br, n=32)
        slab((.02, D - .10, .10), (sx * (W / 2 - .06), 0, H - .074), wd)
    slab((W - .12, .018, .10), (0, D / 2 - .06, H - .074), wd); slab((W - .12, D - .12, .010), (0, 0, H - .122), wd, b=.001)
    for sx in (-1, 1): slab((.018, D - .12, .085), (sx * .195, 0, H - .074), wd); 
    slab((W - .12, .018, .012), (0, -D / 2 + .05, H - .030), wd); slab((W - .12, .018, .012), (0, -D / 2 + .05, H - .119), wd)
    for i, (x, w, o_) in enumerate(((-.396, .372, 0), (0, .362, .055), (.396, .372, 0))):
        y = -D / 2 + .048 - o_; z = H - .0745; part(f'drawer_{i + 1}', (x, y, z)); slab((w, .018, .074), (x, y, z), wd, b=.0025); lathe([(0, 0), (.0055, 0), (.005, .008), (.0085, .014), (.0105, .018), (.0100, .0215), (0, .0235)], (x, y - .009, z), br, n=36, axis='y')
        for sx in (-1, 1): slab((.012, .42, .06), (x + sx * (w / 2 - .012), y + .215, z - .002), mat('birch', 'white_maple_veneer', '#d9c29c', .55, 0, .8, tint=.4), b=.001)
        slab((w - .03, .42, .006), (x, y + .215, z - .03), mat('birch', 'white_maple_veneer', '#d9c29c', .55, 0, .8, tint=.4), b=.0005)


def standing_desk():
    top_ = mat('oak', 'oak_veneer_01', '#b88f5e', .42, 0, 1.2, tint=.3); st = mat('powder_coat', 'paint', '#dcdddb', .48, 0, .10); dk = mat('dark', 'plastic', '#1e1f21', .45, 0, .05); al = mat('inner_tube', 'gloss', '#c4c7c9', .34, 1, .3, n=0); W, D, H = 1.40, .70, .98
    part('top', (0, 0, H)); prism(rr(W, D, .03, 8), .025, (0, 0, H - .0125), top_, b=.004, seg=3, g=0); cyl(.032, .003, (.52, .27, H + .0005), dk, b=.001, n=48); cyl(.022, .001, (.52, .27, H + .0025), mat('void', 'flat', '#060606', .9), b=0, n=36)
    for sx in (-1, 1): slab((.05, D - .12, .025), (sx * .53, 0, H - .038), st)
    for y in (-.05, .05): slab((1.06, .03, .035), (0, y, H - .045), st)
    prism(rr(.13, .022, .006, 5), .026, (.44, -D / 2 + .035, H - .036), dk, axis='y', b=.003); im, d = picture(260, 110, '#060809'); d.text((130, 55), '98.0', font=ImageFont.truetype('/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Bold.ttf', 72), fill='#9fe0ff', anchor='mm'); display(.036, .0152, im, (.402, -D / 2 + .0218, H - .036), 'readout', estr=1.5)
    for i in range(5): cyl(.0045, .002, (.436 + i * .0145, -D / 2 + .0212, H - .036), mat('btn', 'plastic', '#55585c', .5, 0, .03), axis='y', b=.0005, n=20)
    slab((.24, .11, .045), (0, .0, H - .085), dk, b=.004)
    for sx, n in ((-1, 'leg_left'), (1, 'leg_right')):
        part(n); x = sx * .53; prism(rr(.055, .085, .010, 5), .46, (x, 0, .27), st, b=.0015); prism(rr(.047, .077, .008, 5), .34, (x, 0, .60), al, b=.001); prism(rr(.039, .069, .006, 5), .30, (x, 0, .81), al, b=.001); slab((.085, .12, .008), (x, 0, H - .056), st)
        prism([(-.33, .012), (.33, .012), (.33, .028), (.06, .046), (-.06, .046), (-.33, .028)], .075, (x, 0, 0), st, axis='x', b=.004, seg=3)
        for y in (-.30, .30): cyl(.021, .012, (x, y, .006), dk, b=.002, n=32)
    part('cable_tray')
    for pts in ([(.12, -.03), (.12, -.10), (.25, -.10), (.25, -.05)],): 
        for i in range(15): tube(fillet([(-.35 + i * .05, y, H + z) for y, z in pts], .01), .0022, st, n=8)
        for y, z in ((.12, -.06), (.12, -.10), (.155, -.10), (.19, -.10), (.225, -.10), (.25, -.075)): tube([(-.36, y, H + z), (.36, y, H + z)], .0022, st, n=8)
    box((.34, .05, .035), (.02, .185, H - .078), dk, b=.004); tube(smoothpath([(.19, .185, H - .07), (.30, .20, H - .09), (.40, .16, H - .07), (.50, .06, H - .10), (.505, .056, .5), (.505, .06, .06), (.46, .16, .006), (.40, .30, .005)], 10), .0036, dk, n=10)


def handle(x, y, z, w, m, r=.0045, out=.026):
    tube(fillet([(x - w / 2, y, z), (x - w / 2, y - out, z), (x + w / 2, y - out, z), (x + w / 2, y, z)], .010, 6), r, m, n=14); [cyl(r * 1.9, .003, (x + s * w / 2, y - .001, z), m, axis='y', b=.0008, n=24) for s in (-1, 1)]


def executive_desk():
    wd = mat('mahogany', 'black_walnut_veneer_01', '#5a3426', .34, 0, .9, tint=.5, coat=.25); bur = mat('panel', 'american_walnut_veneer', '#61392a', .34, 0, .8, tint=.7, coat=.25); lea = mat('leather_top', 'brown_leather', '#274235', .55, 0, .5, tint=.95, n=1.3); br = mat('brass', 'gloss', '#b88b48', .22, 1, .05); W, D, H = 1.70, .85, .765
    prof = [(0, 0), (.010, .001), (.018, .006), (.020, .012), (.016, .018), (.018, .024), (.012, .030), (0, .030)]
    part('top'); slab((W - .04, D - .04, .030), (0, 0, H - .015), wd, b=.001)
    def mould(w, d, z, p, m):      # sweep a moulding profile round a rectangle
        bm = Skin(); R = []
        for ox, oz in p: R.append([bm.vert((sx * (w / 2 + ox), sy * (d / 2 + ox), z + oz)) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
        run = [0]
        for q0, q1 in zip(p, p[1:]): run.append(run[-1] + math.dist(q0, q1))
        for i in range(len(p) - 1):
            for j in range(4):
                k = (j + 1) % 4; f = bm.face((R[i][j], R[i][k], R[i + 1][k], R[i + 1][j])); L = w if j % 2 == 0 else d; s, s1 = run[i] + j * .13, run[i + 1] + j * .13
                for l, q in zip(f, ((s, 0), (s, L), (s1, L), (s1, 0))): l.uv = (q[0] / .9, q[1] / .9)
        add(bm.mesh(), m, uv=None, smooth=50)
    mould(W - .04, D - .04, H - .030, prof, wd); prism(rr(W - .30, D - .24, .002, 2), .0014, (0, -.01, H + .0002), lea, b=.0004, g=0)
    gold = mat('tooling', 'gloss', '#b08a45', .3, 1, .05); a_, b_ = W - .325, D - .265
    for sx, sy, w, d in ((0, -1, a_, .003), (0, 1, a_, .003), (-1, 0, .003, b_), (1, 0, .003, b_)): box((w, d, .0003), (sx * a_ / 2, sy * b_ / 2 - .01, H + .001), gold, b=0)
    part('carcass'); pw = .44; yb = D / 2 - .05
    for sx in (-1, 1):
        cx = sx * (W / 2 - .06 - pw / 2)
        for s in (-1, 1): box((.022, D - .12, .625), (cx + s * (pw / 2 - .011), 0, .39), wd, b=.003); box((.018, D - .126, .036), (cx + s * (pw / 2 - .012), 0, .7185), wd, b=.001)
        box((pw - .008, .016, .036), (cx, yb - .001, .7185), wd, b=.001); box((pw - .044, .016, .036), (cx, -D / 2 + .066, .7185), wd, b=.001, g=0)
        box((pw, .020, .625), (cx, yb, .39), wd, b=.002); box((pw - .02, D - .16, .02), (cx, 0, .10), wd, b=0); base = [(.012, 0), (.012, .055), (.006, .066), (.002, .078), (0, .08)]
        box((pw - .004, D - .124, .08), (cx, 0, .04), wd, b=0, g=0); tmp = [(o, z) for o, z in base]
        bm_ = [(cx, 0)]; o0 = len(PARTS[-1].obs); mould(pw, D - .12, 0, tmp, wd); [place(o, TR(cx, 0, 0)) for o in PARTS[-1].obs[o0:]]
        for s in (-1, 1): box((.022, .006, .60), (cx + s * (pw / 2 - .011), -D / 2 + .058, .40), wd, b=.002)
        for z in (.70, .535, .372, .088): box((pw - .04, .018, .014), (cx, -D / 2 + .068, z), wd, b=.001, g=0)
        # raised end panel
        ex = cx + sx * (pw / 2 + .001); box((.006, D - .26, .46), (ex, 0, .40), bur, b=.0055, seg=3); 
        for zz, h in ((.155, .012), (.645, .012)): box((.010, D - .20, h), (ex, 0, zz), wd, b=.004, seg=3, g=1)
        for y in (-1, 1): box((.010, .012, .50), (ex, y * (D - .21) / 2, .40), wd, b=.004, seg=3)
    for cx, w, y in [(sx * (W / 2 - .06 - pw / 2), pw - .10, yb + .0105) for sx in (-1, 1)] + [((i - .5) * .345, .27, yb - .0105) for i in (0, 1)]:   # panelled back
        z0_, h_ = (.40, .46) if w > .3 else (.44, .40); box((w, .006, h_), (cx, y, z0_), bur, b=.0055, seg=3, g=2)
        for s in (-1, 1): box((w + .036, .010, .012), (cx, y, z0_ + s * (h_ / 2 + .012)), wd, b=.004, seg=3, g=0); box((.012, .010, h_ + .024), (cx + s * (w / 2 + .012), y, z0_), wd, b=.004, seg=3, g=2)
    box((W - .12 - 2 * pw + .01, .016, .036), (0, yb - .0195, .7185), wd, b=.001, g=0); kw = W - .12 - 2 * pw; box((kw + .01, .018, .56), (0, yb - .02, .44), bur, b=.001); box((kw + .01, D - .14, .012), (0, 0, .632), wd, b=.001, g=0); box((kw + .01, .018, .012), (0, -D / 2 + .066, .726), wd, b=.001, g=0)
    def drawer(n, x, z, w, h, hs):
        y = -D / 2 + .058; part(n, (x, y, z)); box((w, .020, h), (x, y, z), wd, b=.004, seg=3, g=0); box((w - .036, .006, h - .036), (x, y - .0105, z), bur, b=.0045, seg=3, g=0); box((w - .03, .40, h - .03), (x, y + .21, z), mat('birch', 'white_maple_veneer', '#cbb189', .55, 0, .8, tint=.4), b=.001, g=1)
        for hx in hs:
            for s in (-1, 1): lathe([(0, 0), (.011, 0), (.0115, .0015), (.006, .003), (.0045, .008), (.0055, .012), (0, .0135)], (x + hx + s * .038, y - .0133, z + .004), br, n=28, axis='y')
            tube(smoothpath([(x + hx - .038, y - .0235, z + .004), (x + hx - .036, y - .0245, z - .012), (x + hx - .018, y - .0245, z - .021), (x + hx, y - .0245, z - .0225), (x + hx + .018, y - .0245, z - .021), (x + hx + .036, y - .0245, z - .012), (x + hx + .038, y - .0235, z + .004)], 5), lambda t: .0021 + .0014 * sin(pi * t), br, n=10)
        lathe([(0, 0), (.0062, 0), (.0062, .0012), (0, .0014)], (x, y - .0133, z + h * .5 - .030), br, n=24, axis='y') if h > .08 else None
    for sx, n in ((-1, 'left'), (1, 'right')):
        cx = sx * (W / 2 - .06 - pw / 2); drawer(f'drawer_{n}_top', cx, .6175, pw - .05, .146, (0,)); drawer(f'drawer_{n}_middle', cx, .4535, pw - .05, .145, (0,)); drawer(f'drawer_{n}_bottom', cx, .230, pw - .05, .266, (0,))
    drawer('drawer_centre', 0, .679, kw - .012, .078, (-.17, .17))


def leather_chair():
    lea = mat('leather', 'brown_leather', '#4a2c1e', .46, 0, .30, tint=.55, n=1.0); pip = mat('piping', 'gloss', '#321c12', .45, 0, .05); wd = mat('shell', 'walnut_veneer', '#5a3a28', .32, 0, .6, tint=.35, coat=.3); al = mat('alloy', 'gloss', '#c9ccd0', .15, 1, .1); blk = mat('nylon', 'plastic', '#1a1b1d', .5, 0, .06); rub = mat('tyre', 'rubber', '#222324', .7, 0, .04)
    import models_input as mi
    part('base'); lathe([(0, .085), (.036, .085), (.04, .09), (.042, .13), (.034, .144), (0, .144)], (0, 0, 0), al)
    for i in range(5):
        part('base') if not i else None; a = 2 * pi * i / 5 + .25; c, s = cos(a), sin(a); R = .32
        tube([(c * (.02 + (R - .02) * t / 14), s * (.02 + (R - .02) * t / 14), .122 - .036 * (t / 14) ** 1.6) for t in range(15)], lambda t: .024 - .009 * t, al, sec=[(x * 1.2, y) for x, y in rr(1.8, 1.8, .7, 5)], up=(0, 0, 1), smooth=60); cyl(.02, .02, (c * R, s * R, .084), al, b=.005, n=28)
    base = PARTS[-1]
    for i in range(5):
        a = 2 * pi * i / 5 + .25; x, y = cos(a) * .32, sin(a) * .32; part(f'caster_{i + 1}', (x, y, .08)); M = TR(x, y, 0) @ Matrix.Rotation(a + rng.uniform(-2.5, 2.5), 4, 'Z'); o = [cyl(.0055, .03, (0, 0, .066), al, n=16)]
        for sx in (-1, 1): o += [cyl(.0285, .017, (sx * .0135, -.018, .0285), rub, axis='x', b=.004, n=40), cyl(.018, .0185, (sx * .0138, -.018, .0285), al, axis='x', b=.002, n=32)]
        A = [(-.018 + q * cos(t), .0285 + q * sin(t)) for q, rg in ((.0335, range(21)), (.0302, range(20, -1, -1))) for t in [math.radians(-12 + 204 * k / 20) for k in rg]]; o.append(prism(A, .034, (0, 0, 0), blk, axis='x', b=.0008)); [place(q, M) for q in o]
    part('column', (0, 0, .13)); lathe([(0, .13), (.0265, .13), (.0265, .25), (.024, .254), (.0142, .254), (.0142, .43), (0, .43)], (0, 0, 0), al)
    part('seat', (0, 0, .43)); box((.17, .24, .04), (0, .02, .435), blk, b=.01, seg=3); tube([(.05, -.02, .438), (.27, -.05, .435)], .0045, al, n=12); tube([(.225, -.045, .4355), (.285, -.052, .4345)], .0085, blk, n=16)
    dish = lambda c: Vector((c.x, c.y, c.z + .032 * (abs(c.x) / .28) ** 2.4 - .05 * max(0, (-c.y - .12) / .14) ** 2)); sh = lambda u, v: Vector(((u - .5) * .56, (v - .5) * .50, .466 + .034 * abs(2 * u - 1) ** 2.4 - .045 * max(0, (.5 - v) * 2 - .5) ** 2 * 4 * .5)); grid(sh, 28, 20, wd, thick=.012)
    cushion(.54, .475, .115, (0, -.0375, .532), lea, puff=.42, wrinkle=.012, seam=pip, shape=dish, dimple=[(-.1, .03, .11, .012), (.1, .03, .11, .012), (0, .16, .16, .006)])
    part('back', (0, .22, .47)); T = math.radians(-13); M = TR(0, .222, .555) @ Matrix.Rotation(T, 4, 'X') @ Matrix.Rotation(pi / 2, 4, 'X')
    curve = lambda c: Vector((c.x, c.y, max(c.z, -.028) + .05 * (abs(c.x) / .28) ** 2.2)); n = 5; hh = .147
    for i in range(n):
        w = (.53, .545, .54, .52, .49)[i]; o = cushion(w, hh + .004, (.115, .105, .095, .10, .125)[i], (0, 0, 0), lea, puff=.55, n=24, wrinkle=.011, seam=pip, shape=curve, g=0); [place(q, M @ TR(0, i * hh + .02, .012)) for q in PARTS[-1].obs[-2:]]
    o = grid(lambda u, v: Vector(((u - .5) * (.565 - .05 * v), -.065 + .735 * v, -.036 + .05 * abs(2 * u - 1) ** 2.2)), 30, 24, wd, thick=.012); place(o, M)
    tube(smoothpath([(0, .06, .440), (0, .20, .438), (0, .272, .475), (0, .305, .60), (0, .345, .74)], 8), lambda t: .032 - .008 * t, al, sec=[(x * 1.2, y * .32) for x, y in rr(2, 2, .7, 5)], up=(0, 0, 1), smooth=60)
    for sx, nme in ((-1, 'arm_left'), (1, 'arm_right')):
        part(nme, (sx * .30, 0, .47)); tube(fillet([(sx * .20, -.10, .462), (sx * .325, -.10, .470), (sx * .325, -.13, .675), (sx * .325, .19, .690), (sx * .262, .275, .735)], .05, 8), .0115, al, sec=[(x * 1.5, y * .7) for x, y in rr(2, 2, .7, 5)], smooth=60); o = cushion(.075, .29, .042, (sx * .325, .015, .712), lea, rot=(math.radians(2.6), 0, 0), puff=.3, n=14, wrinkle=.0025)


def file_cabinet(W, D, H, n, col, lock=True, casters=False):
    en = mat('enamel', 'paint', col, .40, 0, .12); dk = mat('gap', 'flat', '#0e0f10', .9); al = mat('nickel', 'gloss', '#c4c7ca', .24, 1, .1); z0 = .055 if casters else .03
    part('case'); f = -D / 2; box((W, D, .012), (0, 0, H - .006), en, b=.003, seg=3)
    for sx in (-1, 1): box((.010, D - .0006, H - z0 - .0125), (sx * (W / 2 - .0053), 0, (H + z0 - .0125) / 2), en, b=.003, seg=3)
    box((W - .008, .008, H - z0 - .01), (0, D / 2 - .0045, (H + z0) / 2 - .006), en, b=.001); box((W - .02, D - .03, H - z0 - .03), (0, .006, (H + z0) / 2), dk, b=0); box((W - .006, D - .006, .02), (0, 0, z0 + .01), en, b=.002); 
    if not casters: box((W - .03, D - .05, .032), (0, .01, .015), dk, b=.001)
    h = (H - z0 - .034) / n
    for i in range(n):
        z = H - .020 - h * (i + .5); o_ = (0, 0, .07, 0)[i] if n == 4 else (.05 if i == 1 else 0); part(f'drawer_{i + 1}', (0, f, z)); y = f - o_ + .006; box((W - .028, .018, h - .006), (0, y, z), en, b=.004, seg=4); y -= .009
        if o_:
            for sx in (-1, 1): box((.004, .30, h * .55), (sx * (W / 2 - .024), y + .16, z - h * .12), en, b=.0008)
            box((W - .05, .30, .003), (0, y + .16, z - h * .39), en, b=.0005); 
            for k in range(9): box((W - .075, .0012, h * .72), (0, y + .025 + k * .011, z - .01 + rng.uniform(-.002, .002)), mat('folder' + str(k % 3), 'paper', ('#c9a871', '#b9945c', '#d0b483')[k % 3], .8, 0, .06), b=.0002)
        handle(0, y, z + h * .06, .115 if W > .43 else .10, al); 
        prism(rr(.074, .034, .002, 3), .003, (0, y - .0008, z + h * .28), al, axis='y', b=.0008, holes=[rr(.066, .022, .001, 2)]); im, d = picture(660, 220, '#f2efe6'); d.text((330, 110), (('A - F', 'G - M', 'N - S', 'T - Z') if n == 4 else ('Desk', 'Post', 'Files'))[i], font=font(110, 'SemiBold'), fill='#2b2d31', anchor='mm'); decal(.066, .022, (0, y - .0006, z + h * .28), mat(f'card{i}', pic=im, rough=.8))
    rv = mat('rivet', 'gloss', '#a9adb0', .3, 1, .1)
    for sx in (-1, 1):
        for z in (z0 + .05, H - .05): cyl(.004, .002, (sx * (W / 2 - .02), D / 2 + .0004, z), rv, axis='y', b=.0008, n=16)
    if lock: lathe([(0, 0), (.0085, 0), (.0085, .003), (.007, .0042), (0, .0042)], (W / 2 - .045, f - .003, H - .045), al, n=36, axis='y'); box((.0012, .0008, .006), (W / 2 - .045, f - .0074, H - .045), dk, b=0)
    if casters:
        blk = mat('caster', 'plastic', '#1c1d1f', .5, 0, .05); part('casters')
        for sx in (-1, 1):
            for sy in (-1, 1):
                M = TR(sx * (W / 2 - .05), sy * (D / 2 - .06), 0) @ Matrix.Rotation(sx + sy * .7, 4, 'Z'); [place(q, M) for q in (cyl(.022, .012, (.010, -.012, .022), blk, axis='x', b=.003, n=32), cyl(.022, .012, (-.010, -.012, .022), blk, axis='x', b=.003, n=32), box((.034, .034, .014), (0, -.006, .046), blk, b=.004), cyl(.006, .02, (0, 0, .05), al, n=16))]


def filing_cabinet(): file_cabinet(.46, .62, 1.32, 4, '#7d8783')
def pedestal(): file_cabinet(.40, .52, .58, 3, '#d6d5cf', casters=True)


def bookcase():
    wd = mat('oak', 'oak_veneer_01', '#a57c4e', .45, 0, 1.0, tint=.3); pg = mat('pages', 'pages', '#e9e0c8', .88, 0, .03); W, D, H, t = .90, .32, 1.98, .024; A = spine_atlas(32, 3); r = random.Random(12); bag = []
    def pick():               # every cover once before any repeats, never the same order
        if not bag: bag.extend(r.sample(range(32), 32))
        return bag.pop()
    part('case')
    for sx in (-1, 1): slab((t, D, H), (sx * (W / 2 - t / 2), 0, H / 2), wd, b=.0025)
    slab((W - 2 * t, D - .012, t), (0, 0, H - t / 2 - .001), wd, b=.002); slab((W - 2 * t, .008, H - .08), (0, D / 2 - .010, H / 2 + .035), wd, b=0); slab((W - 2 * t, .018, .07), (0, -D / 2 + .022, .035), wd, b=.002)
    zs = [.07, .45, .80, 1.14, 1.47, 1.77]
    for z in zs: slab((W - 2 * t, D - .016, t), (0, 0, z + t / 2), wd, b=.002)
    X0, X1 = -W / 2 + t + .004, W / 2 - t - .004; 
    for s, z in enumerate(zs):
        z += t; top = (zs[s + 1] if s + 1 < len(zs) else H - t) - z; x = X0; end = (X1, X0 + .52, X1 - .03, X0 + .60, X1 - .22, X0 + .40)[s]; part(f'books_{s + 1}')
        while x < end - .05:
            T = r.uniform(.016, .046); Hb = min(top - .02, r.choice((.20, .215, .235, .255, .285, .30)) + r.uniform(-.006, .006)); Db = min(.24, Hb * r.uniform(.66, .78)); lean = r.random() < .06
            y = -D / 2 + .030 + Db / 2 + r.uniform(0, .014); M = TR(x + T / 2, y, z); book(pick(), A, T, Hb, Db, M, pg, hard=T > .024); x += T + r.uniform(.0003, .0016)
        if end < X1 - .02 and s != 2:      # last one leans
            T, Hb = .026, min(top - .04, .225); a = -.24; M = TR(x + Hb * sin(-a) + T * .0 + .003, -D / 2 + .11, z) @ Matrix.Rotation(a, 4, 'Y') @ TR(T / 2, 0, 0); book(pick(), A, T, Hb, .155, M, pg)
        if s in (1, 3):                     # a flat pile
            zz = z; cx = X1 - .13
            for q in range(3 if s == 1 else 2): T = r.uniform(.022, .038); book(pick(), A, T, .225 - q * .012, .16, TR(cx, -.03, zz + T / 2) @ Matrix.Rotation(r.uniform(-.12, .12), 4, 'Z') @ Matrix(((0, 0, -1, .1125), (0, 1, 0, 0), (1, 0, 0, 0), (0, 0, 0, 1))), pg); zz += T + .0003
        if s in (5, 3, 4):
            part(('', '', '', 'bowl', 'clay_vase', 'storage_box')[s])
            if s == 4: lathe([(0, 0), (.036, 0), (.040, .004), (.062, .05), (.066, .085), (.05, .13), (.026, .155), (.022, .175), (.027, .19), (.0245, .191), (.0195, .175), (.022, .155), (0, .14)], (X1 - .10, -.02, z), mat('stoneware', 'gloss', '#7f8f8a', .35, 0, .1, coat=.3), n=64)
            elif s == 3: lathe([(0, .004), (.028, 0), (.03, .006), (.058, .024), (.072, .046), (.0695, .0468), (.055, .028), (.02, .012), (0, .010)], (X1 - .13, -.03, zz), mat('turned_wood', 'walnut_veneer', '#6d4a33', .45, 0, .3, tint=.35), n=64)
            else:
                b_ = mat('linen_box', 'rough_linen', '#a69c88', .9, 0, .25, n=1.5, tint=1); prism(rr(.27, .25, .006, 4), .125, (X1 - .15, -.005, z + .063), b_, b=.003); prism(rr(.276, .256, .007, 4), .04, (X1 - .15, -.005, z + .128), b_, b=.003); prism(rr(.06, .028, .003, 3), .002, (X1 - .15, -.1345, z + .070), mat('tag', 'blast', '#b98f4f', .3, 1, .05), axis='y', b=.0005, holes=[rr(.050, .018, .001, 2)]); decal(.05, .018, (X1 - .15, -.1316, z + .070), mat('tag_card', pic=Image.new('RGB', (64, 32), '#efe9da'), rough=.8))


MODELS = {
    'walnut-writing-desk': (writing_desk, 'Walnut writing desk', ['desk', 'writing desk', 'walnut', 'drawers']),
    'height-adjustable-desk': (standing_desk, 'Height-adjustable standing desk', ['desk', 'standing desk', 'oak', 'office']),
    'executive-pedestal-desk': (executive_desk, 'Executive pedestal desk with leather top', ['desk', 'executive', 'mahogany', 'drawers']),
    'leather-executive-chair': (leather_chair, 'Leather executive chair', ['chair', 'office chair', 'leather', 'swivel']),
    'steel-filing-cabinet': (filing_cabinet, 'Four-drawer steel filing cabinet', ['filing cabinet', 'drawers', 'steel', 'office']),
    'mobile-drawer-unit': (pedestal, 'Mobile drawer unit', ['drawers', 'pedestal', 'casters', 'office']),
    'filled-oak-bookcase': (bookcase, 'Oak bookcase filled with books', ['bookcase', 'shelves', 'books', 'library']),
}
