from kit import *


def ring(R, r, m, c, axis='y', n=64, k=8, **q):
    P = [(cos(2 * pi * i / n) * R, sin(2 * pi * i / n) * R) for i in range(n)]
    f = {'y': lambda a, b: (c[0] + a, c[1], c[2] + b), 'z': lambda a, b: (c[0] + a, c[1] + b, c[2]), 'x': lambda a, b: (c[0], c[1] + a, c[2] + b)}[axis]
    return tube([f(a, b) for a, b in P], r, m, n=k, closed=True, **q)


def driver(x, y, z, R, cone, sur, dust, frame, tweeter=False):
    """Loudspeaker driver facing -Y: frame, rolled surround, cone and dust cap."""
    L = lambda p, m, n=72: lathe(p, (x, y, z), m, n=n, axis='y')
    L([(R, -.002), (R, .003), (R * .985, .0042), (R * .90, .0042), (R * .885, .003)], frame)
    for i in range(6 if not tweeter else 4): a = 2 * pi * (i + .5) / (6 if not tweeter else 4); screw((x + R * .94 * cos(a), y - .0040, z + R * .94 * sin(a)), R * .032 + .0006, frame, 'y')
    if tweeter:
        L([(R * .885, .003), (R * .6, -.004), (R * .40, -.007), (R * .385, -.006)], frame); L([(R * .385, -.0062), (R * .36, -.0035), (R * .27, .0005), (R * .15, .0032), (0, .0042)], cone, 48)
    else:
        w = R * .15; L([(R * .885, .0028)] + [(R * .80 + w * .55 * cos(t), .0028 + w * .55 * sin(t)) for t in [pi * i / 8 for i in range(9)]] + [(R * .71, .002)], sur)
        d = R * .30; L([(R * .72, .0022)] + [(R * (.72 - .47 * t), .0022 - d * t ** .85) for t in [i / 8 for i in range(1, 9)]], cone); L([(R * .30, -d * .92)] + [(R * .30 * cos(t), -d * .92 + R * .16 * sin(t)) for t in [pi / 2 * i / 6 for i in range(1, 7)]], dust, 48)


def tv():
    blk = mat('shell', 'plastic', '#222326', .45, 0, .08); al = mat('frame', 'brushed', '#5b5e63', .3, 1, .06); rub = mat('pad', 'rubber', '#151516', .8, 0, .05); W, H, cz = 1.228, .706, .433
    part('screen', (0, 0, cz)); prism(rr(W, H, .004, 5), .012, (0, .006, cz), al, axis='y', b=.0012, seg=3); prism(rr(W * .72, H * .62, .02, 6), .034, (0, .028, cz - H * .15), blk, axis='y', b=.010, seg=4)
    prism(rr(W - .003, H - .003, .003, 5), .0008, (0, -.0004, cz), mat('bezel', 'gloss', '#050506', .1, 0, .12), axis='y', b=.0002)
    im = dawn(2048, 1156, 33, ('#274a6b', '#f3b27a'), ('#8a90a8', '#0f1a22')); d = ImageDraw.Draw(im)
    lake = np.asarray(im).astype(float); h0 = int(1156 * .74); refl = lake[h0 - (1156 - h0):h0][::-1]; yy = np.linspace(.78, .35, 1156 - h0)[:, None, None]; sh = (fnoise(2048, 30, 1.2, 4)[:1156 - h0] * 3).astype(int)
    ix = np.clip(np.arange(2048)[None] + sh * 3, 0, 2047); refl = np.take_along_axis(refl, ix[..., None].repeat(3, 2), 1); lake[h0:] = refl * yy + np.array([18, 34, 48]) * (1 - yy); im = Image.fromarray(lake.clip(0, 255).astype('uint8'))
    display(W - .016, H - .018, im, (0, -.0009, cz + .002), estr=1.); box((.05, .006, .006), (0, .003, cz - H / 2 - .003), blk, b=.002); cyl(.0014, .0004, (.012, -.0002, cz - H / 2 - .003), mat('led', 'flat', '#ffd8d0', .4, emit='#ff5a40', estr=2), axis='y', b=0, n=10)
    for i in range(46): box((.007, .0012, .02), ((i - 22.5) * .017, .0451, cz + .045), mat('slot', 'flat', '#050506', .9), b=0)
    for i, w in enumerate((.015, .015, .015, .012, .008)): prism(rr(w, .006, .002, 3), .001, (.18 + i * .024, .0452, cz - .24), mat('slot', 'flat', '#050506', .9), axis='y', b=0)
    for sx in (-1, 1):
        for z in (-.2, .0): screw((sx * .15, .0452, cz + z), .005, al, 'y', -1)
        for z in (-.30, .06): screw((sx * .41, .0452, cz + z), .0035, al, 'y', -1)
    label('HDMI 1     HDMI 2     HDMI 3     USB     OPT'.replace('HDMI', 'IN'), .0055, 'io', (.232, .0453, cz - .226), (0, 0, pi), ink='#c3c5c8', bg='#222326'); prism(rr(.16, .055, .003, 3), .0006, (-.25, .0452, cz - .25), mat('rating_plate', 'paper', '#c9cacb', .6, 0, .05), axis='y', b=0); label('55 inch display   100-240 V   50/60 Hz   110 W', .0052, 'rate', (-.25, .0458, cz - .24), (0, 0, pi), ink='#2b2d30', bg='#c9cacb')
    prism(rr(.030, .022, .003, 4), .002, (-.40, .0452, cz - .25), al, axis='y', b=.0005); part('power_cord'); tube(smoothpath([(-.40, .044, cz - .25), (-.40, .075, cz - .255), (-.395, .092, cz - .31), (-.37, .085, .06), (-.33, .10, .004), (-.18, .16, .0035), (.02, .19, .0035)], 10), .0034, rub, n=10)
    for sx, n in ((-1, 'foot_left'), (1, 'foot_right')):
        part(n, (sx * .42, .02, .09)); x = sx * .42
        tube(fillet([(x + sx * .03, -.115, .007), (x + sx * .004, .012, .062), (x, .02, .10)], .03, 8), .008, al, sec=[(a, b * .8) for a, b in rr(2, 2, .5, 4)], up=(1, 0, 0)); tube(fillet([(x + sx * .03, .145, .007), (x + sx * .004, .03, .062), (x, .02, .10)], .03, 8), .008, al, sec=[(a, b * .8) for a, b in rr(2, 2, .5, 4)], up=(1, 0, 0))
        for y in (-.112, .142): box((.018, .024, .003), (x + sx * .0295, y, .0015), rub, b=.001)


def soundbar():
    blk = mat('shell', 'plastic', '#1f2023', .42, 0, .06); cl = mat('cloth', 'cloth', '#3a3c40', .9, 0, .014, n=1.4); W, D, H = .90, .085, .062; al = mat('trim', 'brushed', '#a3a6aa', .3, 1, .05)
    part('bar'); prism(rr(D, H, .014, 8), W - .008, (0, 0, H / 2 + .003), cl, axis='x', b=0, smooth=40)
    for sx in (-1, 1): prism(rr(D + .0015, H + .0015, .0145, 8), .008, (sx * (W / 2 - .003), 0, H / 2 + .003), blk, axis='x', b=.002, seg=3)
    prism(rr(.19, .05, .008, 6), .002, (0, .006, H + .0031), blk, b=.0008)
    for i, t in enumerate(('–', '+', 'II', 'O')):
        x = (i - 1.5) * .034; cyl(.0095, .001, (x, .006, H + .0044), blk, b=.0004, n=36); label(t, .005, f'b{i}', (x, .006, H + .00498), FLAT, ink='#c7c9cc', bg='#1f2023', weight='SemiBold')
    for i in range(4): cyl(.0017, .001, ((i - 1.5) * .009, -D / 2 - .0002, .028), mat('led', 'flat', '#ffffff', .4, emit='#e9f2ff', estr=2.5) if i < 3 else blk, axis='y', b=0, n=12)
    box((.12, .003, .022), (0, D / 2 + .0002, .03), blk, b=.001)
    for sx in (-1, 1): box((.09, .05, .004), (sx * .33, 0, .002), mat('foot', 'rubber', '#161617', .8, 0, .04), b=.0015)


def disc(x, z, r, n=56): return [(x + r * cos(2 * pi * i / n), z + r * sin(2 * pi * i / n)) for i in range(n)]


def speaker_box(W, D, H, wood, z0, back, cuts, port=None):
    """Hollow cabinet open where the drivers sit; cuts are (x, z, radius) about the floor."""
    prism(rr(W, H, .003, 4), D, (0, 0, z0 + H / 2), wood, axis='y', b=.0016, seg=3, g=2, holes=[disc(x, z - z0 - H / 2, r * .87) for x, z, r in cuts])
    prism(rr(W - .012, H - .012, .003, 4), .003, (0, D / 2 + .0005, z0 + H / 2), back, axis='y', b=.0008, holes=[disc(port[0], port[1] - z0 - H / 2, port[2])] if port else ())


def bookshelf_speaker():
    wd = mat('walnut', 'walnut_veneer', '#6d4a33', .42, 0, .6, tint=.35); bk = mat('baffle', 'plastic', '#1d1e20', .5, 0, .05); fr = mat('frame', 'blast', '#2a2c2f', .4, .8, .05); pa = mat('cone', 'paper', '#26272a', .8, 0, .03, n=2.5); ru = mat('surround', 'rubber', '#17181a', .5, 0, .04, n=.35); dm = mat('dome', 'cloth', '#2c2d30', .5, 0, .008); br = mat('terminal', 'gloss', '#c09a55', .22, 1, .05); W, D, H = .18, .25, .30
    part('cabinet'); Q = [(0, .107, .068), (0, .235, .044)]; speaker_box(W, D, H, wd, .004, bk, Q, (0, .235, .028)); f = -D / 2; prism(rr(W - .012, H - .012, .004, 5), .006, (0, f - .0015, .004 + H / 2), bk, axis='y', b=.0015, seg=3, holes=[disc(x, z - .004 - H / 2, q * .87) for x, z, q in Q]); f -= .0045
    driver(0, f, .107, .068, pa, ru, dm, fr); driver(0, f, .235, .044, dm, ru, dm, fr, True); label('two-way  8 ohm', .004, 'badge', (0, f - .0001, .0205), ink='#9b9da1', bg='#1d1e20')
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.008, .005, (sx * .07, sy * .105, .0022), ru, n=20)
    b = D / 2; prism(rr(.075, .06, .006, 5), .003, (0, b, .08), bk, axis='y', b=.001); label('120 W   45 Hz - 22 kHz', .0036, 'spec', (0, b + .0022, .135), (0, 0, pi), ink='#b9bbbe', bg='#1d1e20'); [screw((sx * (W / 2 - .016), b + .002, .004 + H / 2 + sz * (H / 2 - .016)), .0032, fr, 'y', -1) for sx in (-1, 1) for sz in (-1, 0, 1)]
    for sx, c in ((-1, '#a32a24'), (1, '#1a1a1b')): cyl(.0085, .006, (sx * .017, b + .004, .08), br, axis='y', b=.001, n=28); cyl(.0078, .012, (sx * .017, b + .012, .08), mat('cap' + c, 'gloss', c, .35, 0, .05), axis='y', b=.0015, n=12)
    lathe([(.032, .0018), (.031, .0032), (.0285, .0034), (.0255, .001), (.0225, -.006), (.0205, -.018), (.0200, -.075)], (0, b, .235), bk, n=64, axis='y'); lathe([(.0200, -.075), (0, -.075)], (0, b, .235), mat('void', 'flat', '#030303', .95), n=64, axis='y'); place(PARTS[-1].obs[-2], Matrix.Translation((0, b, 0)) @ Matrix.Rotation(pi, 4, 'Z') @ Matrix.Translation((0, -b, 0))); place(PARTS[-1].obs[-1], Matrix.Translation((0, b, 0)) @ Matrix.Rotation(pi, 4, 'Z') @ Matrix.Translation((0, -b, 0)))


def floor_speaker():
    wd = mat('oak', 'white_oak_veneer', '#8d6d4c', .45, 0, .9, tint=.35); bk = mat('baffle', 'gloss', '#101113', .16, 0, .15, coat=.5); fr = mat('frame', 'blast', '#7b7e83', .35, 1, .05); pa = mat('cone', 'paper', '#cfc3a2', .75, 0, .03, n=2.5); ru = mat('surround', 'rubber', '#1b1c1d', .5, 0, .04, n=.35); dm = mat('dome', 'gloss', '#b9bcc1', .22, 1, .03); al = mat('spike', 'brushed', '#b7babd', .25, 1, .04); W, D, H = .205, .32, 1.02
    part('cabinet'); Q = [(0, z, .083) for z in (.20, .39, .58)] + [(0, .765, .064), (0, .925, .05)]; speaker_box(W, D, H, wd, .05, bk, Q, (0, .39, .036)); box((W + .07, D + .02, .022), (0, 0, .039), mat('plinth', 'plastic', '#1a1b1d', .45, 0, .06), b=.004, seg=3); f = -D / 2; prism(rr(W, H, .006, 5), .018, (0, f - .005, .05 + H / 2), bk, axis='y', b=.004, seg=4, holes=[disc(x, z - .05 - H / 2, q * .87) for x, z, q in Q]); f -= .0142
    for z in (.20, .39, .58): driver(0, f, z, .083, pa, ru, dm, fr)
    driver(0, f, .765, .064, pa, ru, dm, fr); driver(0, f, .925, .05, dm, ru, dm, fr, True)
    for sx in (-1, 1):
        for sy in (-1, 1): lathe([(0, 0), (.0012, .0005), (.006, .012), (.007, .013), (.007, .03), (0, .03)], (sx * (W / 2 + .02), sy * .145, 0), al, n=20); cyl(.011, .007, (sx * (W / 2 + .02), sy * .145, .053), al, n=28, b=.0015)
    b = D / 2; T_ = Matrix.Translation((0, b, 0)) @ Matrix.Rotation(pi, 4, 'Z') @ Matrix.Translation((0, -b, 0)); sa = mat('satin', 'plastic', '#1a1b1d', .5, 0, .05); prism(rr(.09, .1, .006, 5), .003, (0, b + .0015, .2), mat('terminal_plate', 'brushed', '#4a4d52', .35, 1, .04), axis='y', b=.001)
    place(lathe([(.041, .0018), (.040, .0036), (.037, .0038), (.033, .001), (.0295, -.008), (.027, -.022), (.0265, -.09)], (0, b, .39), sa, n=72, axis='y'), T_); place(lathe([(.0265, -.09), (0, -.09)], (0, b, .39), mat('void', 'flat', '#030303', .95), n=64, axis='y'), T_)
    for z_, t_ in ((.236, 'HF'), (.164, 'LF')): label(t_, .005, 'm' + t_, (0, b + .0031, z_), (0, 0, pi), ink='#d5d7da', bg='#4a4d52', metal=.6)
    for sx in (-1, 1):
        for sz in (-1, 1): screw((sx * .039, b + .003, .2 + sz * .044), .003, al, 'y', -1)
    label('Three-way floorstander   200 W   35 Hz - 25 kHz', .0042, 'plate', (0, b + .0022, .29), (0, 0, pi), ink='#b9bbbe', bg='#101113', rough=.16)
    for sx in (-1, 1):
        for z in (.18, .22): cyl(.008, .018, (sx * .018, D / 2 + .01, z), mat('post', 'gloss', '#c09a55', .22, 1, .05), axis='y', b=.0015, n=14)


def smart_speaker():
    cl = mat('knit', 'cloth', '#8f9092', .95, 0, .020, n=1.8); bk = mat('top', 'plastic', '#2c2d30', .4, 0, .05); led = mat('light', 'flat', '#e7f3ff', .4, emit='#7fc4ff', estr=3); R, H = .052, .148
    part('body'); lathe([(R * .86, .004), (R * .95, .007), (R, .014), (R, H - .012), (R * .985, H - .005), (R * .95, H - .001), (R * .93, H)], (0, 0, 0), cl, n=96); lathe([(0, 0), (R * .84, 0), (R * .87, .002), (R * .87, .005)], (0, 0, 0), mat('foot', 'rubber', '#2a2b2d', .8, 0, .04), n=64)
    lathe([(R * .935, H - .0005), (R * .92, H + .0006), (R * .905, H - .0002)], (0, 0, 0), led, n=96); lathe([(R * .905, H - .0002), (R * .88, H + .0005), (R * .5, H - .0015), (0, H - .002)], (0, 0, 0), bk, n=96)
    ink = mat('marks', 'plastic', '#c9cacc', .5, 0, .05); [box(d, (x, 0, H - .0015), ink, b=0) for d, x in (((.0085, .0013, .0006), .024), ((.0013, .0085, .00062), .024), ((.0085, .0013, .0006), -.024))]
    for i in range(6): a = 2 * pi * i / 6; cyl(.0008, .0002, (.036 * cos(a), .036 * sin(a), H + .0002), mat('hole', 'flat', '#020202', .9), b=0, n=8)
    part('cable'); tube(smoothpath([(0, R - .003, .006), (0, R + .02, .004), (.03, R + .05, .002), (.09, R + .03, .002), (.13, R - .02, .002)], 10), .0019, mat('cord', 'cloth', '#77787a', .9, 0, .012), n=8)


def headphones():
    lea = mat('pads', 'leather_white', '#2b2522', .5, 0, .024, n=.8, tint=1); sh = mat('cups', 'blast', '#3a3d42', .4, .8, .05); al = mat('yoke', 'gloss', '#c3c6ca', .27, 1, .1); blk = mat('inner', 'cloth', '#111112', .95, 0, .02); st = mat('stitch', 'cloth', '#8a7f74', .8, 0, .01)
    Hc, R = .10, .078; part('headband')
    arc = lambda t, r, y=0.: Vector((r * .98 * sin(t), y, Hc + r * 1.03 * cos(t)))
    pts = [arc(t, R) for t in np.linspace(-1.42, 1.42, 40)]; tube(pts, 1, sh, sec=[(x * .0145, y * .0011) for x, y in rr(2, 2, .8, 4)], up=(0, 0, 1), smooth=40)
    pad = [arc(t, R - .0065) for t in np.linspace(-.95, .95, 40)]; tube(pad, lambda t: min(1, .35 + 6 * min(t, 1 - t)), lea, sec=[(.0165 * cos(a) * (abs(cos(a)) ** -.3 if abs(cos(a)) > .01 else 1), .0068 * sin(a)) for a in [2 * pi * i / 24 for i in range(24)]], up=(0, 0, 1), smooth=60)
    for sy in (-1, 1): tube([arc(t, R - .0014, sy * .0135) for t in np.linspace(-.93, .93, 60)], .0005, st, n=6)
    for sx, n in ((-1, 'cup_left'), (1, 'cup_right')):
        part(n, (sx * .076, 0, .11)); X = sx * .076
        box((.0068, .0325, .024), (sx * .0765, 0, .119), sh, b=.0028, seg=4); prism(rr(.0135, .044, .004, 5), .0022, (X, 0, .098), al, axis='x', b=.0006); [box((.0004, .006, .0005), (X + sx * .0012, 0, .0905 + i * .0034), blk, b=0) for i in range(5)]; cyl(.0068, .0075, (X, 0, .0995 + .0), al, axis='x', b=.0012, n=32); tube([(X + sx * .006 * cos(a) ** 2 * 0, .0435 * cos(a), .05 + .052 * sin(a)) for a in np.linspace(-.12, pi + .12, 40)], .0032, al, sec=[(x * .55, y * 1.3) for x, y in rr(2, 2, .6, 4)], up=(1, 0, 0), smooth=50)
        for sy in (-1, 1): cyl(.0045, .006, (X, sy * .0425, .046), al, axis='y', b=.001, n=24)
        ov = [(.036 * cos(a), .046 * sin(a)) for a in [2 * pi * i / 64 for i in range(64)]]; M = Matrix.Translation((X - sx * .004, 0, .05)) @ Matrix.Rotation(sx * math.radians(-6), 4, 'Y')
        place(prism(ov, .019, (0, 0, 0), sh, axis='x', b=.005, seg=5), M); place(prism([(a * .72, b * .72) for a, b in ov], .0008, (sx * .0095, 0, 0), al, axis='x', b=.0003), M); place(prism([(a * .69, b * .69) for a, b in ov], .0008, (sx * .0099, 0, 0), sh, axis='x', b=.0003), M)
        place(tube([(-sx * .019, a * .80, b * .82) for a, b in ov], .0098, lea, sec=[(cos(q) * 1.05, sin(q) * 1.0) for q in [2 * pi * i / 18 for i in range(18)]], closed=True, up=(1, 0, 0), smooth=60), M); place(prism([(a * .62, b * .66) for a, b in ov], .002, (-sx * .014, 0, 0), blk, axis='x', b=0), M)
        place(tube([(-sx * .0105, a * 1.0, b * 1.0) for a, b in ov], .0012, blk, closed=True, n=6, up=(1, 0, 0)), M)
        if sx > 0:
            for i in range(3): place(cyl(.0022, .0016, (0, -.026 + i * .002, -.036 - i * .0035 + .006), blk, axis='y', b=.0004, n=16), M)


def turntable():
    wd = mat('walnut', 'walnut_veneer', '#6b452e', .38, 0, .7, tint=.35); al = mat('platter', 'brushed', '#c6c8ca', .22, 1, .05); blk = mat('black', 'plastic', '#1a1b1d', .45, 0, .05); dk = mat('deck', 'blast', '#26282b', .4, .6, .05); W, D, z = .43, .35, .0; red = mat('cart', 'gloss', '#a3352b', .3, 0, .05); gl = glass('lid_acrylic', (.96, .97, .97), .03)
    part('plinth'); box((W, D, .052), (0, 0, .046), wd, b=.003, seg=3, g=0); box((W - .004, D - .004, .004), (0, 0, .0735), dk, b=.001)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.022, .018, (sx * .17, sy * .13, .010), al, b=.003, n=40); cyl(.021, .003, (sx * .17, sy * .13, .0012), blk, n=32)
    cx, cy = -.045, -.005; part('platter', (cx, cy, .08)); lathe([(0, .0765), (.146, .0765), (.1505, .079), (.1505, .0905), (.149, .092), (.143, .092), (.1425, .0905), (0, .0905)], (cx, cy, 0), al, n=128); lathe([(0, .0905), (.142, .0905), (.142, .0932), (0, .0932)], (cx, cy, 0), mat('slipmat', 'rubber', '#1c1c1d', .85, 0, .05), n=96)
    n = 2048; y, x = np.mgrid[0:n, 0:n] / n * 2 - 1; r = np.hypot(x, y); g = np.random.default_rng(2).standard_normal(4000).cumsum(); rr_ = np.interp(r, np.linspace(0, 1.5, 4000), np.random.default_rng(3).standard_normal(4000)); base = .055 + .012 * rr_
    for a in (.52, .63, .74, .86): base = np.where(abs(r - a) < .004, .10, base)
    im = np.dstack([base] * 3); lab = r < .33; im[lab] = np.array(lin('#c8893f')); P = Image.fromarray((np.clip(im, 0, 1) * 255).astype('uint8')); d = ImageDraw.Draw(P); c = n // 2; d.ellipse([c - 300, c - 300, c + 300, c + 300], outline='#5a3413', width=5)
    d.text((c, c - 180), 'SIDE A', font=font(58, 'Bold'), fill='#3c220c', anchor='mm'); d.text((c, c + 140), 'Harbour Lights', font=font(50, 'SemiBold'), fill='#3c220c', anchor='mm'); d.text((c, c + 200), '33 1/3 RPM   STEREO', font=font(28), fill='#3c220c', anchor='mm')
    N = 128; C = lambda q: [(q * cos(2 * pi * i / N), q * sin(2 * pi * i / N)) for i in range(N)]; vin = mat('vinyl', pic=P, rough=.24)
    lathe([(0, .0934), (.1495, .0934), (.1505, .0944), (.1495, .0953), (0, .0953)], (cx, cy, 0), blk, n=128); o = decal(.301, .301, (cx, cy, .09545), vin, (-pi / 2, 0, .5), poly=C(.1488)); cyl(.0035, .016, (cx, cy, .1), al, b=.0012, n=24)
    part('tonearm', (.155, .085, .10)); px, py = .155, .085; cyl(.032, .006, (px, py, .0785), blk, b=.001, n=56); cyl(.021, .02, (px, py, .09), al, b=.002, n=48); cyl(.0085, .034, (px, py, .112), al, b=.001, n=32); box((.034, .016, .014), (px, py, .116), blk, b=.002)
    hx, hy = cx + .098, cy - .055; arm = smoothpath([(px + .008, py + .055, .118), (px, py, .118), (px - .008, py - .08, .1165), (px - .002, py - .13, .115), (hx + .028, hy + .018, .110), (hx + .012, hy + .006, .1075)], 10); tube(arm, .0042, mat('arm_chrome', 'gloss', '#d2d4d6', .16, 1, .1), n=20)
    v = Vector((-.62, -.46, 0)).normalized(); cw = Vector((px + .010, py + .068, .118)); place(cyl(.0145, .024, (0, 0, 0), blk, axis='y', b=.002, n=48), Matrix.Translation(cw) @ Matrix.Rotation(-.13, 4, 'Z')); place(cyl(.0148, .006, (0, -.012, 0), al, axis='y', b=.001, n=48), Matrix.Translation(cw) @ Matrix.Rotation(-.13, 4, 'Z'))
    M = Matrix.Translation((hx, hy, .1045)) @ Matrix.Rotation(math.atan2(-.46, -.62) + pi, 4, 'Z'); place(box((.034, .015, .003), (-.002, 0, .0035), blk, b=.001), M); place(box((.018, .011, .006), (-.006, 0, -.001), red, b=.001), M); place(box((.008, .003, .0045), (-.011, 0, -.0055), al, b=.0005), M); place(tube([(-.016, .007, .004), (-.022, .018, .008)], .0011, al, n=8), M)
    part('controls'); cyl(.0165, .009, (.17, -.135, .079), al, b=.0015, n=56); box((.002, .012, .0005), (.17, -.128, .0838), blk, b=0); label('33     45', .0045, 'speed', (.17, -.108, .07562), FLAT, ink='#c9cbce', bg='#26282b'); cyl(.012, .005, (-.19, -.15, .077), al, b=.001, n=40); box((.012, .12, .0016), (.198, -.03, .0757), blk, b=.0004); box((.018, .010, .008), (.198, -.03, .079), al, b=.0015)
    part('lid', (0, D / 2 - .005, .085), (math.radians(-68), 0, 0)); y0, zz = -.005, .078; T = .003
    box((W - .004, D - .006, T), (0, y0 + .003, zz + .055), gl, b=.001)
    for sx in (-1, 1): box((T, D - .006, .055), (sx * (W / 2 - .0035), y0 + .003, zz + .0265), gl, b=.001)
    for sy in (-1, 1): box((W - .010, T, .055), (0, y0 + .003 + sy * (D / 2 - .0045), zz + .0265), gl, b=.001)
    for sx in (-1, 1): box((.03, .014, .03), (sx * .14, D / 2 - .001, zz + .012), blk, b=.002)


def receiver():
    blk = mat('case', 'plastic', '#1b1c1e', .42, 0, .05); fc = mat('face', 'brushed', '#a9abae', .27, 1, .07); al = mat('knob', 'brushed', '#c3c5c7', .2, 1, .04); dk = mat('slot', 'flat', '#040405', .9); gl = mat('window', 'gloss', '#060708', .06, 0, .1, coat=1); W, D, H = .435, .33, .148
    part('case'); z = .014 + H / 2; box((W, D - .01, H), (0, .005, z), blk, b=.002); box((W + .002, .010, H + .002), (0, -D / 2 + .002, z), fc, b=.0018, seg=3, g=0)
    for row in range(7):
        for i in range(44): prism(rr(.0055, .024, .0024, 3), .0005, ((i - 21.5) * .0088, -.11 + row * .037, z + H / 2 + .0001), dk, b=0)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.021, .012, (sx * .17, sy * .12, .008), blk, b=.002, n=36); lathe([(.0215, .007), (.0222, .008), (.0222, .011), (.0215, .012)], (sx * .17, sy * .12, 0), al, n=48)
    f = -D / 2 - .003; prism(rr(.225, .052, .003, 5), .002, (0, f - .0002, z + .032), gl, axis='y', b=.0006)
    im, d = picture(1100, 200, '#020304')
    def seg(t, x, y, s, c='#8fd8ff'): d.text((x, y), t, font=ImageFont.truetype('/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Bold.ttf', s), fill=c)
    seg('PHONO', 60, 30, 84); seg('-28.5 dB', 640, 30, 84); seg('STEREO   PURE   48 kHz', 64, 142, 32, '#4f93b5'); display(.215, .0385, im, (0, f - .00125, z + .032), 'vfd', estr=1.4)
    for x, r, n, a in ((-.17, .026, 'volume', .6), (.17, .026, 'input', -.5)):
        part(n, (x, f, z + .012)); lathe([(r + .004, 0), (r + .004, .0015), (r + .002, .002)], (x, f, z + .012), blk, n=64, axis='y'); lathe([(r, .001), (r, .021), (r - .0015, .0228), (r - .004, .023), (0, .0226)], (x, f, z + .012), al, n=96, axis='y'); place(box((.0016, .0006, .010), (0, 0, r - .008), blk, b=0), Matrix.Translation((x, f - .0231, z + .012)) @ Matrix.Rotation(a, 4, 'Y')); label(n.upper(), .0038, n, (x, f - .0001, z - .026), ink='#2a2b2d', bg='#a9abae', rough=.27, metal=1)
    part('buttons')
    for i in range(8): box((.017, .005, .006), ((i - 3.5) * .027, f - .0015, z - .018), al, b=.001)
    for i, x in enumerate((-.09, -.045)): cyl(.0085, .010, (x, f - .004, z - .049), al, axis='y', b=.001, n=48)
    lathe([(.0062, 0), (.0062, .003), (.005, .0035), (.0033, .0032), (.0032, -.004), (0, -.004)], (.10, f, z - .049), al, n=32, axis='y'); cyl(.008, .004, (-.17, f - .001, z - .049), al, axis='y', b=.001, n=40); cyl(.0012, .0006, (-.152, f - .0002, z - .049), mat('led', 'flat', '#dcffe5', .4, emit='#5cf08e', estr=3), axis='y', b=0, n=10)
    label('PHONES', .003, 'phones', (.10, f - .0001, z - .062), ink='#2a2b2d', bg='#a9abae', rough=.27, metal=1)
    part('rear'); y = D / 2 + .0002; box((W - .01, .002, H - .01), (0, y, z), mat('rear_plate', 'plastic', '#2b2d30', .5, 0, .05), b=.0004); br = mat('gold', 'gloss', '#c09a55', .25, 1, .04)
    for i in range(10):
        for k, c in enumerate(('#b0342b', '#e3e2de')): cyl(.0052, .003, (-.18 + i * .017, y + .002, z + .045 - k * .017), mat('rca' + c, 'plastic', c, .5, 0, .03), axis='y', b=.0005, n=20); cyl(.0036, .010, (-.18 + i * .017, y + .005, z + .045 - k * .017), br, axis='y', b=.0005, n=16)
    [label(t, .0036, 'r_' + t.split()[0], (x, y + .00105, zz), (0, 0, pi), ink='#c9cbce', bg='#2b2d30') for t, x, zz in (('LINE INPUTS', -.09, z + .062), ('DIGITAL', .09, z + .062), ('SPEAKERS  8 ohm', .045, z - .020), ('AC 230 V  50 Hz', -.15, z - .020))]; prism(rr(.027, .020, .003, 4), .004, (-.15, y + .002, z - .042), dk, axis='y', b=.0008)
    for i in range(6): prism(rr(.0155, .006, .0018, 3), .001, (.03 + i * .024, y + .0012, z + .045), dk, axis='y', b=0)
    for i in range(10): cyl(.007, .016, (-.05 + i * .021, y + .008, z - .035), mat('post' + '#b0342b' if i % 2 else 'post_black', 'gloss', '#b0342b' if i % 2 else '#19191a', .3, 0, .04), axis='y', b=.0012, n=12)


def console():
    wh = mat('shell', 'plastic', '#e6e6e4', .42, 0, .06); dk = mat('core', 'plastic', '#17181a', .4, 0, .05); led = mat('light', 'flat', '#eaf3ff', .4, emit='#9fc6ff', estr=3); vent = mat('vent', 'perf', '#1d1e20', .5, .2, .018); W, D, H = .30, .26, .052
    part('core'); prism(rr(W - .012, D - .012, .02, 8), H - .016, (0, 0, H / 2), dk, b=.002); box((.19, .003, .0036), (-.035, -D / 2 + .0045, H / 2), mat('slot', 'flat', '#020202', .9), b=0)
    for z, n in ((.0085, 'under'), (H - .0085, 'cover')):
        part(n); prism(rr(W, D, .026, 10), .013, (0, 0, z), wh, b=.004, seg=4)
    part('details'); prism(rr(.09, D - .06, .012, 6), .0008, (.085, 0, H - .0017), vent, b=0); box((W - .10, .0014, .0014), (0, -D / 2 + .0055, H - .0165), led, b=.0004)
    for i, x in enumerate((.068, .085)): prism(rr(.0092 if i else .0125, .0036 if i else .0052, .0014, 4), .001, (x, -D / 2 + .0057, H / 2), mat('port', 'flat', '#4a4c50', .6), axis='y', b=0)
    cyl(.005, .002, (.107, -D / 2 + .0062, H / 2), wh, axis='y', b=.0008, n=32)
    for i in range(20): box((.006, .002, .014), ((i - 9.5) * .0125, D / 2 - .0055, H / 2), mat('slot', 'flat', '#020202', .9), b=0)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.01, .003, (sx * .11, sy * .09, .001), mat('feet', 'rubber', '#5a5b5d', .8, 0, .04), n=20)


def gamepad():
    wh = mat('shell', 'plastic', '#d9d9d6', .45, 0, .035, n=.6); dk = mat('dark', 'plastic', '#1d1e20', .45, 0, .04); rub = mat('stick', 'rubber', '#1a1a1c', .75, 0, .02); al = mat('ring', 'gloss', '#9b9ea3', .25, 1, .04)
    part('shell'); balls = []
    def chain(P, R, n):          # closely spaced ellipsoids leave no lumps
        p = smoothpath(P, 12); q = smoothpath(R, 12)
        for i in range(n): k = round(i * (len(p) - 1) / (n - 1)); balls.append((p[k], q[k]))
    chain([(-.052, .006, .030), (0, .004, .030), (.052, .006, .030)], [(.030, .034, .0170), (.030, .029, .0162), (.030, .034, .0170)], 13)
    for sx in (-1, 1): chain([(sx * .050, .004, .030), (sx * .060, -.014, .0285), (sx * .070, -.036, .025), (sx * .0755, -.056, .0205)], [(.031, .034, .0172), (.0245, .026, .0172), (.0185, .020, .0160), (.0135, .0145, .0125)], 16)
    blob(balls, wh, voxel=.0017, smooth=22)
    top = .0452; o = PARTS[-1].obs[-1]; SV = o.V @ o.M.a[:3, :3].T + o.M.a[:3, 3]; SV = SV[SV[:, 2] > .034]
    def seat(x, y, r, n0, ease=1., q_=50, up=.0004, collar=0):       # sit controls on the shell, tilted to its surface
        q = SV[np.hypot(SV[:, 0] - x, SV[:, 1] - y) < r]; A = np.column_stack([q[:, 0] - x, q[:, 1] - y, np.ones(len(q))]); gx, gy, h = np.linalg.lstsq(A, q[:, 2], rcond=None)[0]
        gx, gy = gx * ease, gy * ease; h = np.percentile(q[:, 2] - gx * (q[:, 0] - x) - gy * (q[:, 1] - y), q_); part_ = PARTS[-1]
        if collar: lathe([(collar + .0060, top - .0110), (collar + .0034, top - .0050), (collar + .0016, top - .0018), (collar + .0006, top - .0006), (collar - .001, top - .0004)], (x, y, 0), wh, n=64, smooth=60)
        M = Matrix.Translation((x, y, h + up)) @ Matrix.Rotation(math.atan(gy), 4, 'X') @ Matrix.Rotation(-math.atan(gx), 4, 'Y') @ Matrix.Translation((-x, -y, -top))
        for s in PARTS[-1].obs[n0:]: place(s, M)
    def press(x, y, z, r, h, m, **k): return cyl(r, h, (x, y, z), m, b=min(.0008, h * .4), n=36, **k)
    part('sticks')
    for x, y in ((-.047, .009), (.024, -.018)):
        n0 = len(PARTS[-1].obs)
        lathe([(.0152, top - .008), (.0152, top - .001), (.0148, top + .0006), (.0135, top + .0016), (.0122, top + .0004), (.0118, top - .001)], (x, y, 0), al, n=56); lathe([(0, top - .0006), (.0125, top - .0006)], (x, y, 0), dk, n=48); lathe([(0, top - .0005), (.0108, top - .0005), (.0088, top + .0014), (.0045, top + .003), (.0045, top + .0075)], (x, y, 0), rub, n=40); lathe([(.0045, top + .0065), (.0085, top + .0072), (.0095, top + .0085), (.0095, top + .0102), (.0088, top + .0113), (.0078, top + .0115), (.006, top + .0100), (0, top + .0094)], (x, y, 0), rub, n=48); seat(x, y, .0135, n0, .3, 94, .0014, .0152)
    part('buttons')
    for i, (dx, dy, t, c) in enumerate(((0, 1, 'N', '#d9a63c'), (1, 0, 'E', '#c0473c'), (0, -1, 'S', '#4f9a62'), (-1, 0, 'W', '#4676b8'))):
        x, y = .049 + dx * .0105, .011 + dy * .0105; press(x, y, top + .0003, .0054, .007, dk); im, d = picture(128, 128, '#1d1e20'); d.text((64, 64), t, font=font(70, 'Bold'), fill=c, anchor='mm'); decal(.0086, .0086, (x, y, top + .00385), mat('btn' + t, pic=im, rough=.35), FLAT, poly=[(.0042 * cos(2 * pi * j / 28), .0042 * sin(2 * pi * j / 28)) for j in range(28)])
    seat(.049, .011, .015, 0); n0 = len(PARTS[-1].obs)
    prism([(a, b) for a, b in ((.0036, .0036), (.0036, .0103), (-.0036, .0103), (-.0036, .0036), (-.0103, .0036), (-.0103, -.0036), (-.0036, -.0036), (-.0036, -.0103), (.0036, -.0103), (.0036, -.0036), (.0103, -.0036), (.0103, .0036))], .0052, (-.024, -.018, top + .0008), dk, b=.0009, seg=3)
    cyl(.0142, .008, (-.024, -.018, top - .0039), dk, b=.0008, n=48); seat(-.024, -.018, .0135, n0, .3, 88, .0010, .0142); n0 = len(PARTS[-1].obs)
    for x in (-.0125, .0125): prism(rr(.0085, .0042, .002, 5), .002, (x, .010, top + .0008), dk, b=.0006)
    seat(0, .010, .014, n0); n0 = len(PARTS[-1].obs)
    press(0, .023, top - .0030, .0066, .0050, al); press(0, .023, top - .0026, .0056, .0050, mat('home', 'plastic', '#c9ccd2', .4, 0, .03, emit='#cfdcff', estr=.25)); seat(0, .023, .006, n0, .8, 90, .0024)
    part('shoulders')
    for sx in (-1, 1):
        tube(smoothpath([(sx * .019, .0290, .0340), (sx * .046, .0335, .0350), (sx * .073, .0245, .0335)], 10), lambda t: .0062 * (.55 + .45 * sin(pi * t) ** .5), dk, sec=[(x * 1.15, y) for x, y in rr(2, 2, .8, 5)], up=(0, 0, 1), smooth=50); place(prism([(p.x, p.y) for p in smoothpath([(-.014, .0270), (.002, .0285), (.0090, .0262), (.0130, .0215), (.0150, .0150), (.0140, .0128), (.0115, .0142), (.0065, .0172), (-.002, .0180), (-.014, .0175)], 5)], .0265, (0, 0, 0), dk, axis='x', b=.0042, seg=5, smooth=50), Matrix.Translation((sx * .0525, .0325, .0)) @ Matrix.Rotation(-sx * .16, 4, 'Z'))
    prism(rr(.0092, .0036, .0016, 4), .002, (0, .0325, .030), mat('port', 'flat', '#030303', .9), axis='y', b=0)


def remote():
    blk = mat('shell', 'plastic', '#232427', .45, 0, .04, n=.8); btn = mat('button', 'rubber', '#37393d', .65, 0, .03); W, L, T = .042, .172, .0165; z = T
    part('shell'); prism(rr(W, L, .012, 8), T, (0, 0, T / 2), blk, b=.0045, seg=5); tube([(x * .998, y * .999, T * .46) for x, y in rr(W + .0002, L + .0002, .012, 8)], .0003, mat('seam', 'flat', '#050505', .9), closed=True, n=5, up=(0, 0, 1))
    part('buttons')
    def key(x, y, w, h, t, s=.0027, bg='#37393d', ink='#d6d8db', m=btn): prism(rr(w, h, min(w, h) * .42, 5), .0026, (x, y, z + .0004), m, b=.0007, seg=2); t and label(t, s, f'k{x:.3f}{y:.3f}', (x, y, z + .00175), FLAT, ink=ink, bg=bg, rough=.6, pad=.05)
    key(-.012, .073, .0085, .0085, '', m=mat('power', 'rubber', '#b3372e', .55, 0, .03)); key(.012, .073, .0085, .0085, 'IN')
    for i in range(12): key((i % 3 - 1) * .0118, .056 - (i // 3) * .0098, .0088, .0066, ('1', '2', '3', '4', '5', '6', '7', '8', '9', '-', '0', 'TXT')[i], .0024 if i != 11 else .0018)
    cy = -.002; lathe([(.0078, z + .0004), (.0084, z + .0020), (.0148, z + .0020), (.0155, z + .0010), (.0155, z - .001)], (0, cy, 0), btn, n=56); key(0, cy, .0125, .0125, 'OK', .0028)
    for i, x in enumerate((-.0128, .0128)): prism(rr(.0082, .025, .0038, 6), .0030, (x, -.0345, z + .0005), btn, b=.0009); label(('+', '+')[i], .003, f'u{i}', (x, -.026, z + .00205), FLAT, ink='#d6d8db', bg='#37393d'); label('–', .003, f'd{i}', (x, -.043, z + .00205), FLAT, ink='#d6d8db', bg='#37393d')
    key(0, -.028, .0086, .0066, 'MUTE', .0014); key(0, -.041, .0086, .0066, 'HOME', .0014)
    for i, c in enumerate(('#b3372e', '#3f8f58', '#d1a23a', '#3f6db3')): key((i - 1.5) * .0092, -.056, .0070, .0042, '', m=mat('c' + c, 'rubber', c, .55, 0, .03))
    for i in range(3): key((i - 1) * .0118, -.066, .0088, .0054, ('<<', '>', '>>')[i], .0022)
    cyl(.0033, .002, (0, L / 2 - .0005, T / 2), mat('ir', 'gloss', '#1a0508', .1, 0, .05, coat=1), axis='y', b=.0008, n=24)
    for o in [o for p in PARTS for o in p.obs]: place(o, Matrix.Rotation(-.12, 4, 'Z'))


MODELS = {
    'flat-screen-tv': (tv, '55-inch flat screen TV on feet', ['tv', 'television', 'screen', 'living room']),
    'soundbar': (soundbar, 'Fabric soundbar', ['soundbar', 'speaker', 'audio', 'tv']),
    'bookshelf-speaker': (bookshelf_speaker, 'Walnut bookshelf speaker', ['speaker', 'audio', 'hifi', 'walnut']),
    'floor-standing-speaker': (floor_speaker, 'Floor-standing speaker', ['speaker', 'audio', 'hifi', 'tower']),
    'smart-speaker': (smart_speaker, 'Fabric smart speaker', ['speaker', 'smart home', 'voice', 'audio']),
    'over-ear-headphones': (headphones, 'Over-ear headphones', ['headphones', 'audio', 'music', 'headset']),
    'record-player': (turntable, 'Record player with vinyl', ['turntable', 'record player', 'vinyl', 'music']),
    'stereo-receiver': (receiver, 'Stereo receiver', ['receiver', 'amplifier', 'hifi', 'audio']),
    'game-console': (console, 'Game console', ['console', 'gaming', 'video game']),
    'game-controller': (gamepad, 'Game controller', ['controller', 'gamepad', 'gaming', 'joystick']),
    'tv-remote': (remote, 'TV remote control', ['remote', 'tv', 'control']),
}
