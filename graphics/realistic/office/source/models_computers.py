from kit import *
from models_input import KEYS, cap


def lowkeys(W, D, z, x0, y0, m_name, col, ink, M=None, rows=KEYS, right=None):
    """Flat scissor keys filling W x D, back-left corner at x0, y0."""
    S = 96; cols = 15; U = W / cols; V = D / len(rows); im, d = picture(S * cols, S * len(rows), col); out = []
    for r, row in enumerate(rows):
        ks = [k for k in row if isinstance(k, tuple)]; tot = sum(k[1] for k in ks); f = cols / tot; x = 0
        for t, w in ks:
            w *= f; short = len(t) > 1; g = font(30 if not short else 17)
            if short and w > 1.3: d.text((x * S + 12, r * S + S * .72), t, font=g, fill=ink, anchor='lm')
            else: d.text(((x + w / 2) * S, (r + .5) * S), t, font=g, fill=ink, anchor='mm')
            out.append((x, r, w)); x += w
    km = mat(m_name, pic=im, rough=.5)
    for x, r, w in out:
        o = cap(x0 + (x + w / 2) * U, y0 - (r + .5) * V, z, w * U - .0026, V - .0026, .0016, km, 0, (x / cols, 1 - (r + 1) / len(rows), (x + w) / cols, 1 - r / len(rows)), taper=.0007, dish=.00015, r=.0014)
        if M: place(o, M)


def port(x, y, z, w, h, blk, axis='x'):
    prism(rr(w + .0009, h + .0009, min(h, w) * .45, 4), .0005, (x, y, z), mat('port_lip', 'gloss', '#a4a7ab', .25, 1, .05), axis=axis, b=0); prism(rr(w, h, min(h, w) * .45, 4), .0008, (x, y, z), blk, axis=axis, b=0)
    if w > .008 and h > .0028: prism(rr(w * .72, h * .24, .0003, 2), .0011, (x, y, z), mat('port_tongue', 'plastic', '#4a4d52', .5, 0, .03), axis=axis, b=0)


def laptop():
    al = mat('anodised', 'blast', '#c2c5c9', .33, 1, .05); blk = mat('black', 'plastic', '#111214', .5, 0, .05); rub = mat('feet', 'rubber', '#1b1b1c', .8, 0, .04)
    W, D = .312, .221
    part('base'); prism(rr(W, D, .011, 8), .0112, (0, 0, .0076), al, b=.0016, seg=3)
    prism(rr(W - .012, D - .012, .009, 6), .001, (0, 0, .0016), blk, b=0)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.008, .0022, (sx * (W / 2 - .024), sy * (D / 2 - .02), .0011), rub, n=24)
    prism(rr(.272, .107, .004, 4), .0004, (0, .036, .0133), mat('well', 'blast', '#6d7075', .4, 1, .05), b=0)
    lowkeys(.270, .105, .0134, -.135, .0885, 'keys', '#17181a', '#d8dade')
    pad = mat('pad', 'gloss', '#babdc1', .28, 1, .1)
    prism(rr(.1316, .0776, .0040, 5), .0003, (0, -.0625, .01325), blk, b=0); prism(rr(.1300, .0760, .0034, 5), .0005, (0, -.0625, .01335), pad, b=.0001)
    prism(rr(.05, .004, .0019, 5), .0008, (0, -D / 2 - .0001, .0128), blk, axis='y', b=0)
    per = mat('speaker_holes', 'perf', '#a4a8ad', .4, 1, .010)
    for sx in (-1, 1): prism(rr(.0095, .10, .002, 4), .0002, (sx * .1465, .036, .01325), per, b=0)
    port(-W / 2, .075, .0078, .0088, .0030, blk); port(-W / 2, .058, .0078, .0088, .0030, blk); port(W / 2, .07, .0078, .0036, .0036, blk); port(W / 2, .052, .0078, .0088, .0030, blk)
    for x, y in ((-.14, .1), (.14, .1), (-.14, -.1), (.14, -.1), (0, .1), (0, -.1)): screw((x, y, .001), .0018, al, s=-1)
    cyl(.0052, .23, (0, D / 2 - .0035, .0118), blk, axis='x', b=.001, n=20)
    ang = math.radians(-22); part('lid', (0, D / 2 - .0035, .0132), (ang, 0, 0)); y, z = D / 2 - .0035, .0132; H = .213
    prism(rr(W, H, .011, 8), .0042, (0, y + .0021, z + H / 2 + .001), al, axis='y', b=.0012, seg=3)
    prism(rr(W - .003, H - .003, .0098, 8), .0008, (0, y - .0002, z + H / 2 + .001), mat('bezel', 'gloss', '#08080a', .12, 0, .1), axis='y', b=.0003)
    display(.300, .1875, desktop(1600, 1000, 4), (0, y - .00065, z + .1115)); cyl(.0016, .0002, (0, y - .0007, z + .2095), mat('lens', 'gloss', '#101a2c', .05, 0, .05), axis='y', b=0, n=20)
    tube([(x, y - .0008, zz) for x, zz in rr(W - .006, H - .006, .0085, 6)], .0004, rub, closed=True, n=6, loc=(0, 0, z + H / 2 + .001))


def monitor_back(W, H, cz, y, blk, cable):
    """Moulded rear hump with vents, ports and a cable."""
    prism(rr(W * .62, H * .56, .03, 8), .022, (0, y + .011, cz - H * .03), blk, axis='y', b=.009, seg=4)
    for i in range(22): box((W * .5 / 22 * .55, .001, .012), ((i - 10.5) * W * .5 / 22, y + .0222, cz + H * .17), mat('slot', 'flat', '#060607', .8), b=0)
    for i, w in enumerate((.015, .015, .016, .009, .006)): port(-.05 + i * .023, y + .0221, cz - H * .24, w, .006, mat('slot', 'flat', '#060607', .8), 'y')


def monitor():
    blk = mat('shell', 'plastic', '#2a2c30', .48, 0, .06); al = mat('stand', 'blast', '#c4c7ca', .36, 1, .05); rub = mat('pad', 'rubber', '#161617', .8, 0, .05); W, H, cz = .613, .357, .375
    part('base'); prism(rr(.25, .20, .012, 8), .006, (0, .02, .0045), al, b=.0018, seg=3); prism(rr(.23, .18, .01, 6), .002, (0, .02, .001), rub, b=0)
    prism(rr(.058, .030, .009, 6), .36, (0, .085, .186), al, b=.002); cyl(.013, .004, (0, .069, .11), rub, axis='y', b=.001); cyl(.0175, .003, (0, .0695, .11), al, axis='y', b=.001)
    part('head', (0, .068, cz)); box((.075, .03, .075), (0, .057, cz), blk, b=.006, seg=3); cyl(.012, .062, (0, .07, cz), blk, axis='x', b=.002)
    prism(rr(W, H, .006, 6), .018, (0, .009, cz), blk, axis='y', b=.0022, seg=3); monitor_back(W, H, cz, .017, blk, None)
    prism(rr(W - .003, H - .003, .0045, 5), .0008, (0, -.0002, cz), mat('bezel', 'gloss', '#070708', .15, 0, .1), axis='y', b=.0002)
    display(W - .014, H - .022, desktop(2048, 1162, 8), (0, -.00075, cz + .0035)); box((W - .003, .0022, .0095), (0, -.0008, cz - H / 2 + .0062), blk, b=.0008)
    cyl(.0013, .0004, (W / 2 - .025, -.002, cz - H / 2 + .0062), mat('led', 'flat', '#dfe9f2', .4, emit='#cfe6ff', estr=2), axis='y', b=0, n=12)
    for i in range(4): box((.011, .004, .0022), (W / 2 - .04 - i * .019, .008, cz - H / 2 - .0008), rub, b=.0007)
    part('cable'); tube(smoothpath([(-.05, .04, cz - .085), (-.045, .06, cz - .13), (-.01, .108, cz - .19), (0, .108, .12), (.01, .125, .02), (.05, .19, .004), (.14, .21, .0035)], 8), .0033, rub, n=10)


def ultrawide():
    blk = mat('shell', 'plastic', '#17181a', .46, 0, .06); dk = mat('stand', 'blast', '#33363b', .38, 1, .05); rub = mat('pad', 'rubber', '#141415', .8, 0, .05); W, H, cz, R = .81, .352, .385, 1.5
    def cur(r0, h0, h1, w=W): 
        a = w / R; return lambda u, v: Vector((r0 * sin((u - .5) * a), r0 * cos((u - .5) * a) - R * cos(W / R / 2), h0 + (h1 - h0) * v))
    part('base')
    for sx in (-1, 1): tube(smoothpath([(0, .15, .012), (sx * .1, .07, .0095), (sx * .2, -.05, .0065)], 8), lambda t: .017 - .006 * t, dk, sec=[(x, y * .5) for x, y in rr(2, 2, .5, 5)], up=(0, 0, 1))
    prism(rr(.075, .06, .018, 8), .02, (0, .15, .013), dk, b=.004, seg=3); prism(rr(.05, .034, .012, 8), .37, (0, .15, .2), blk, b=.003)
    part('head', (0, .14, cz)); box((.11, .055, .11), (0, .105, cz), blk, b=.012, seg=4)
    # curved shell as a closed ring section swept round the curve
    sec = []; T = .026
    for x, y in rr(H, T, .006, 5): sec.append((x, y))
    N = 48; bm = Skin(); rings = []
    for i in range(N + 1):
        a = (i / N - .5) * (W / R); f = 1
        rings.append([bm.vert((r_ * sin(a), r_ * cos(a) - R * cos(W / R / 2), cz + sx)) for sx, r_ in [(sx, R + T / 2 + sy) for sx, sy in sec]])
    for A, B in zip(rings, rings[1:]):
        for j in range(len(A)): bm.face((A[j], A[(j + 1) % len(A)], B[(j + 1) % len(A)], B[j]))
    bm.face(rings[0]); bm.face(rings[-1]); add(bm.mesh(), blk, smooth=40)
    im = mat('display', pic=Image.new('RGB', (64, 64), '#050506'), rough=.12, emit=desktop(2400, 1005, 12), estr=.9); bez = mat('bezel', 'gloss', '#070708', .18, 0, .1)
    grid(cur(R - .0003, cz - H / 2 + .002, cz + H / 2 - .002, W - .004), 48, 1, bez); grid(cur(R - .0008, cz - H / 2 + .017, cz + H / 2 - .008, W - .016), 48, 1, im, uv='unit')
    yb = (R - R * cos(W / R / 2)) + T; prism(rr(.42, .19, .05, 10), .03, (0, yb + .012 + .0, cz), blk, axis='y', b=.012, seg=4)
    ring = mat('ring', 'gloss', '#b8bcc2', .2, .8, .1); tube([(.075 * cos(2 * pi * i / 64), yb + .0275, cz + .075 * sin(2 * pi * i / 64)) for i in range(64)], .0015, ring, closed=True, n=8)
    for i in range(30): box((.006, .001, .016), ((i - 14.5) * .0125, yb + .0271, cz + .082 - .0), mat('slot', 'flat', '#050506', .8), b=0) if abs(i - 14.5) > 6.5 else None


def tower():
    blk = mat('steel', 'plastic', '#17181a', .42, 0, .05); mid = mat('inner', 'plastic', '#565b63', .5, 0, .05); gl = glass('tinted_glass', (.97, .975, .98)); mesh_ = mat('front_mesh', 'perf', '#1d1f22', .5, .2, .012); rub = mat('feet', 'rubber', '#121213', .8, 0, .05)
    pcb = mat('board', 'gloss', '#2c3a40', .42, 0, .1); al = mat('heatsink', 'brushed', '#a9adb2', .3, 1, .04); W, D, H = .215, .44, .455
    part('case')
    box((W, D, .012), (0, 0, .026), blk, b=.003); box((W, D, .014), (0, 0, H), blk, b=.004, seg=3); box((.003, D - .004, H - .03), (W / 2 - .0015, 0, H / 2 + .012), blk, b=.001)
    prism(rr(W, H - .02, .008, 6), .02, (0, -D / 2 + .008, H / 2 + .016), blk, axis='y', b=.003, seg=3, holes=[rr(W - .034, H - .06, .006, 5)]); prism(rr(W - .03, H - .056, .006, 5), .002, (0, -D / 2 + .002, H / 2 + .016), mesh_, axis='y', b=0)
    box((W, .002, H - .03), (0, D / 2 - .002, H / 2 + .012), blk, b=.0005)
    for sy in (-1, 1): box((.012, .012, H - .03), (-W / 2 + .007, sy * (D / 2 - .009), H / 2 + .012), blk, b=.002)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.017, .02, (sx * .078, sy * .17, .01), rub, b=.003, n=28)
    prism(rr(W - .05, D - .1, .006, 5), .0008, (0, .02, H + .0072), mesh_, b=0)
    for i, w in enumerate((.013, .013, .009)): port(-.02 + i * .021, -D / 2 + .03, H + .0071, w, .0055, mid, 'z')
    cyl(.0065, .002, (.055, -D / 2 + .03, H + .0077), al, b=.0005); 
    # inside, seen through the left glass panel (-X)
    box((.004, D - .03, H - .05), (W / 2 - .02, 0, H / 2 + .015), mid, b=0); box((W - .02, D - .03, .095), (.004, 0, .082), mid, b=.002)
    X = W / 2 - .0235; box((.002, .245, .305), (X, .055, .285), pcb, b=.0003)
    r = random.Random(5)
    for i in range(90): box((r.uniform(.002, .008), r.uniform(.003, .012), r.uniform(.003, .012)), (X - .003, .055 + r.uniform(-.115, .115), .285 + r.uniform(-.145, .145)), r.choice([mid, al, pcb, mat('gold', 'gloss', '#b08a45', .3, 1, .05)]), b=.0004, seg=1)
    box((.03, .04, .13), (X - .015, .155, .33), mid, b=.003); box((.024, .09, .022), (X - .012, .10, .428), mid, b=.003)
    for i in range(4): box((.042, .0045, .133), (X - .022, -.005 - i * .0095, .355), mid if i % 2 else blk, b=.001); box((.004, .0052, .13), (X - .045, -.005 - i * .0095, .355), mat('glow', 'flat', '#e9eef5', .5, emit='#a9c8ff', estr=5), b=.001)
    # tower cooler with fins, heat pipes and fan
    cy, cz = .078, .345
    for i in range(34): box((.0006, .052, .12), (X - .035 - i * .0021, cy, cz), al, b=0)
    for k in range(4): tube(fillet([(X - .012, cy - .018 + k * .012, cz), (X - .11, cy - .018 + k * .012, cz)], .01), .003, mat('copper', 'gloss', '#b9775a', .25, 1, .05), n=10)
    def fan(c, ax, r, ledc='#a9c8ff', d=.025):
        sq = rr(r * 2.08, r * 2.08, .006, 4); hole = [((r - .002) * cos(2 * pi * i / 48), (r - .002) * sin(2 * pi * i / 48)) for i in range(48)]; M = Matrix.Translation(c) @ (Matrix.Rotation(pi / 2, 4, 'Z') if ax == 'x' else Matrix.Identity(4))
        o = [prism(sq, d, (0, 0, 0), mid, axis='y', b=.001, holes=[hole]), cyl(r * .34, d * .9, (0, 0, 0), mid, axis='y', b=.003)]
        for i in range(9):
            a0 = 2 * pi * i / 9
            def f(u, v, a0=a0): q = r * (.33 + .62 * u); a = a0 + .75 * v + .35 * u; return (q * cos(a), (v - .5) * d * .62, q * sin(a))
            o.append(grid(f, 6, 5, blk, thick=.0012))
        o.append(tube([((r + .0015) * cos(2 * pi * i / 64), -d * .5 - .0006, (r + .0015) * sin(2 * pi * i / 64)) for i in range(64)], .0012, mat('ring_light', 'flat', '#e9eef5', .5, emit=ledc, estr=6), closed=True, n=6))
        for a in o: place(a, M)
    fan((X - .068, cy - .04, cz), 'y', .056); fan((0, D / 2 - .02, .37), 'y', .056)
    for z in (.18, .305): fan((0, -D / 2 + .034, z + .04), 'y', .06)
    # board heatsinks and combed power cables
    for y, z, w, h in ((.10, .40, .05, .03), (.155, .36, .022, .09), (.02, .16, .05, .045)): box((.016, w, h), (X - .01, y, z), al, b=.002)
    sl = mat('sleeve', 'cloth', '#3a3d43', .85, 0, .02)
    for i in range(10): tube(smoothpath([(X - .004, -.075, .30 + i * .0052), (X - .03, -.095, .30 + i * .0052), (X - .034, -.125, .298 + i * .005), (X - .006, -.158, .296 + i * .005)], 5), .0021, sl, n=6)
    for i in range(2): box((.004, .004, .056), (X - .032, -.100 - i * .02, .3235), mid, b=.001)
    # graphics card
    box((.115, .27, .042), (X - .062, .035, .205), mat('gpu', 'blast', '#8d9298', .35, .8, .05), b=.004, seg=3); box((.112, .268, .0022), (X - .062, .035, .2275), al, b=.0005)
    label('VX 80', .010, 'gpu_name', (X - .1198, .06, .205), (0, 0, -pi / 2), ink='#17181a', bg='#8d9298', metal=.8)
    tube(smoothpath([(X - .1, -.06, .225), (X - .11, -.085, .26), (X - .05, -.1, .27), (X - .002, -.1, .25)], 8), .006, mat('sleeve', 'cloth', '#2a2c30', .85, 0, .02), n=10)
    box((.006, .36, .003), (X - .01, 0, H - .012), mat('light_bar', 'flat', '#ffffff', .5, emit='#dfe9ff', estr=9), b=.001)
    part('glass_panel', (-W / 2, D / 2 - .01, .04)); box((.004, D - .012, H - .035), (-W / 2 - .002, 0, H / 2 + .013), gl, b=.0008)
    for sy in (-1, 1):
        for z in (.055, H - .032): cyl(.0075, .006, (-W / 2 - .006, sy * (D / 2 - .022), z), al, axis='x', b=.001)
    part('back')
    y = D / 2 - .0005; box((.045, .002, .16), (.045, y, .33), al, b=.0004)
    for i in range(6): port(.045 + (.01 if i % 2 else -.01), y + .0012, .27 + (i // 2) * .02, .013, .006, mid, 'y')
    for i in range(7): box((.11, .002, .016), (.02, y + .0005, .13 + i * .019), blk, b=.0006)
    g_ = [(.056 * cos(2 * pi * i / 64), .056 * sin(2 * pi * i / 64)) for i in range(64)]; prism(g_, .002, (-.045, y + .0006, .37), mesh_, axis='y', b=0)
    for r_ in (.057, .038, .019): tube([(-.045 + r_ * cos(2 * pi * i / 48), y + .0024, .37 + r_ * sin(2 * pi * i / 48)) for i in range(48)], .0011, blk, closed=True, n=6)
    for sx in (-1, 1):
        for sz in (-1, 1): screw((-.045 + sx * .0525, y + .0016, .37 + sz * .0525), .0035, al, 'y', -1)
    for i, c in enumerate(('#5fa86a', '#4f86c0', '#c9677a')): cyl(.0036, .0022, (.045, y + .0014, .345 + i * .013), mat('jack' + c, 'plastic', c, .5, 0, .03), axis='y', b=.0004, n=20); cyl(.0018, .0006, (.045, y + .0026, .345 + i * .013), mid, axis='y', b=0, n=14)
    box((.016, .002, .013), (.045, y + .001, .392), mid, b=.0005); box((.108, .0024, .033), (.021, y + .001, .2065), al, b=.0004); [port(-.014 + i * .023, y + .0024, .2065, .016, .0055, mid, 'y') for i in range(4)]
    for i in range(7): screw((.080, y + .0016, .13 + i * .019), .003, al, 'y', -1)
    box((.14, .002, .078), (0, y + .0005, .078), mid, b=.0005); prism(rr(.03, .022, .003, 4), .002, (-.04, y + .002, .078), blk, axis='y', b=.0004)


def mini_pc():
    al = mat('shell', 'blast', '#c6c8ca', .33, 1, .05); blk = mat('black', 'plastic', '#0e0f10', .45, 0, .05); S = .142
    part('body'); prism(rr(S, S, .026, 14), .040, (0, 0, .0245), al, b=.0022, seg=4); cyl(.058, .006, (0, 0, .003), blk, b=.0015, n=64); prism(rr(S * .985, S * .985, .0255, 12), .0012, (0, 0, .0062), blk, b=0)
    for i in range(48):
        a = 2 * pi * i / 48; place(box((.0045, .0008, .0025), (0, -.0582, .003), mat('slot', 'flat', '#030303', .9), b=0), Matrix.Rotation(a, 4, 'Z'))
    y = S / 2 + .0001
    for x, w, h in ((-.045, .0088, .0036), (-.03, .0088, .0036), (-.012, .0145, .0062), (.010, .0145, .0062), (.032, .0155, .0125), (.052, .004, .004)): port(x, y, .022, w + .0008, h + .0008, blk, 'y')
    port(.052, y, .032, .010, .006, blk, 'y'); y = -y
    port(-.04, y, .021, .0088, .0034, blk, 'y'); port(-.022, y, .021, .0088, .0034, blk, 'y'); port(-.006, y, .021, .0038, .0038, blk, 'y'); cyl(.0011, .0005, (.045, y, .021), mat('led', 'flat', '#ffffff', .4, emit='#eef6ff', estr=3), axis='y', b=0, n=12)
    part('usb_stick'); box((.012, .018, .0045), (-.04, y - .016, .021), blk, b=.0012, seg=3); box((.0084, .008, .0025), (-.04, y - .004, .021), al, b=.0008)


def slim_keyboard():
    al = mat('deck', 'blast', '#c9cbcd', .34, 1, .05); wh = '#eceded'; W, D = .287, .118
    part('body'); prism(rr(W, D, .009, 8), .0042, (0, 0, .0052), al, b=.0014, seg=3); cyl(.0065, W - .02, (0, D / 2 - .008, .0056), al, axis='x', b=.002, n=32); prism(rr(W - .006, D - .006, .007, 6), .002, (0, 0, .0025), mat('under', 'plastic', '#d9dadb', .5, 0, .05), b=.0006)
    for sx in (-1, 1): box((.05, .006, .0012), (sx * .1, -D / 2 + .012, .001), mat('feet', 'rubber', '#c9c9c9', .8, 0, .04), b=.0005)
    part('keys'); lowkeys(.279, .109, .0072, -.1395, D / 2 - .0055, 'keycaps', wh, '#55585c'); 


def mouse():
    blk = mat('shell', 'plastic', '#2b2d31', .46, 0, .035, n=.45); rub = mat('side_grip', 'rubber', '#17181a', .75, 0, .02); al = mat('wheel', 'brushed', '#b5b8bc', .3, 1, .02); W, L, H = .068, .121, .041
    def z(x, y): 
        t = (y / (L / 2) + 1) / 2; return H * (.34 + .66 * sin(pi * min(1, t * .74 + .13)) ** .9) * (1 - .30 * abs(x / (W / 2)) ** 2.6)
    def out(a):
        c, s = cos(a), sin(a); k = 1 / (abs(c) ** 2.7 + abs(s) ** 2.7) ** (1 / 2.7); y = s * k * L / 2; wx = W / 2 * (1 - .10 * math.exp(-((y + .008) / .024) ** 2) + .03 * (y > 0)); return c * k * wx, y
    N = 96; nr = 14
    def skin(rs, dz=0.):
        def f(u, v):
            x, y = out(2 * pi * u); r = rs[0] + (rs[1] - rs[0]) * v; return x, y, r
        return f
    part('shell'); bm = Skin(); prof = [(.90, .003), (.955, .0045), (.985, .009), (1, .015)]; rings = []
    for k, zz in prof: rings.append([bm.vert((out(2 * pi * i / N)[0] * k, out(2 * pi * i / N)[1] * k, zz)) for i in range(N)])
    for r in [.995, .985, .97, .94, .9, .84, .76, .66, .54, .4, .25, .1]:
        q = []
        for i in range(N):
            x, y = out(2 * pi * i / N); x *= r; y *= r; top = z(x, y); e = (1 - r ** 14) ** .42; q.append(bm.vert((x, y, .015 + (top - .015) * e)))
        rings.append(q)
    for A, B in zip(rings, rings[1:]):
        for i in range(N): bm.face((A[i], A[(i + 1) % N], B[(i + 1) % N], B[i]))
    bm.face(rings[-1]); bm.face(rings[0]); add(bm.mesh(), blk, smooth=40)
    seam = mat('seam', 'flat', '#050506', .9); surf = lambda x, y, o=.0001: (x, y, z(x, y) * 1. - (.0 if abs(x) < .02 else .0) + o)
    tube([surf(0, y, -.0002) for y in np.linspace(-.054, .012, 16)], .0005, seam, n=6)
    for sx in (-1, 1): tube([surf(sx * x, .012 + .004 * (x / .03) ** 2, -.0003) for x in np.linspace(0, .025, 10)], .0004, seam, n=6)
    st_ = rr(.0112, .030, .0054, 8); K = len(st_)
    def well(u, v): p = st_[int(round(u * K)) % K]; x, y = p[0] * v, -.033 + p[1] * v; return (x, y, z(x, y) + .00025)
    grid(well, K, 5, seam); tube([(x, y - .033, z(x, y - .033) + .0002) for x, y in st_], .0005, rub, closed=True, n=6, up=(0, 0, 1))
    part('wheel', (0, -.033, z(0, -.033) - .0062)); cz = z(0, -.033) - .0062; cyl(.0095, .0072, (0, -.033, cz), rub, axis='x', b=.0012, n=40)
    for i in range(30): a = 2 * pi * i / 30; box((.0058, .0008, .0008), (0, -.033 + .0094 * cos(a), cz + .0094 * sin(a)), rub, b=.0002, seg=1)
    part('side_buttons')
    for y0, y1 in ((-.014, .002), (.0035, .0195)):
        def f(u, v, y0=y0, y1=y1):
            y = y0 + (y1 - y0) * u; a = math.acos(max(-1, min(1, -1))); zz = .0195 + .0055 * v
            # find the side of the shell at this height
            lo, hi = 0, 1
            for _ in range(24):
                k = (lo + hi) / 2; xx = -W / 2 * (1 - .10 * math.exp(-((y + .008) / .024) ** 2)) * (1 - abs(y / (L / 2)) ** 2.7) ** (1 / 2.7); e = (1 - k ** 14) ** .42; h_ = .015 + (z(xx * k, y) - .015) * e
                if h_ > zz: lo = k
                else: hi = k
            return (xx * k - .0002, y, zz)
        grid(f, 8, 4, rub, thick=.0016)
    part('underside'); prism([(x * .9, y * .9) for x, y in [out(2 * pi * i / 48) for i in range(48)]], .002, (0, 0, .0022), seam, b=0)
    for y in (-.045, .045): prism(rr(.03, .008, .0038, 6), .001, (0, y, .0008), mat('glide', 'plastic', '#3a3b3d', .3, 0, .02), b=.0003)


def webcam():
    blk = mat('shell', 'plastic', '#1a1b1d', .42, 0, .05); gl = mat('front', 'gloss', '#08080a', .06, 0, .1, coat=1); rub = mat('pad', 'rubber', '#151516', .8, 0, .04); al = mat('ring', 'gloss', '#8d9196', .25, 1, .05)
    part('camera', (0, 0, .04)); z = .056; prism(rr(.098, .034, .0168, 14), .024, (0, 0, z), blk, axis='y', b=.004, seg=4); prism(rr(.092, .028, .0139, 14), .0014, (0, -.0121, z), gl, axis='y', b=.0004)
    L = lambda p, m: lathe(p, (0, -.0122, z), m, n=56, axis='y'); L([(.0125, 0), (.0125, .0025), (.0118, .003), (.0106, .003), (.0100, .0018), (.0075, .0006)], al); L([(.0078, .0008), (.005, .0019), (0, .0024)], gl)
    for sx in (-1, 1):
        for i in range(9): cyl(.0007, .0003, (sx * (.028 + (i % 3) * .0025), -.0129, z + (i // 3 - 1) * .0025), mat('hole', 'flat', '#020202', .9), axis='y', b=0, n=8)
    cyl(.0011, .0003, (.0, -.0130, z + .0112), mat('led', 'flat', '#ddffff', .4, emit='#bfe4ff', estr=3), axis='y', b=0, n=10)
    part('clip', (0, .012, .035)); cyl(.006, .02, (0, .004, .036), blk, b=.001); cyl(.0055, .046, (0, .012, .031), blk, axis='x', b=.001)
    box((.044, .042, .006), (0, -.004, .0275), blk, b=.002, seg=3); box((.044, .005, .012), (0, -.0235, .0245), blk, b=.0015); box((.038, .034, .001), (0, -.003, .024), rub, b=.0003)
    box((.044, .006, .03), (0, .017, .016), blk, b=.002); box((.044, .034, .004), (0, .034, .002), blk, b=.0015); box((.036, .001, .02), (0, .0136, .013), rub, b=.0003)
    part('cable'); tube(smoothpath([(.02, .011, .052), (.024, .035, .045), (.03, .06, .01), (.06, .085, .0024), (.11, .07, .0022), (.13, .03, .0022)], 10), .0019, rub, n=8); box((.013, .03, .0065), (.131, .012, .0033), blk, b=.0015); box((.012, .013, .0045), (.131, -.008, .0033), al, b=.0004)


def router():
    wh = mat('shell', 'plastic', '#e7e7e4', .45, 0, .06); gr = mat('grey', 'plastic', '#c9cac8', .5, 0, .06); dk = mat('dark', 'flat', '#0c0c0d', .7); led = mat('led', 'flat', '#dfffe8', .4, emit='#7dffb0', estr=2.5); W, D = .235, .145
    part('body'); prism(rr(W, D, .018, 10), .026, (0, 0, .017), wh, b=.006, seg=5)
    for i in range(26):
        for sx in (-1, 1): place(box((.0022, .042, .0016), (0, 0, 0), dk, b=0), Matrix.Translation((sx * (.012 + i * .0036), .018, .0301)))
    for i, t in enumerate(('power', 'internet', '2.4', '5', 'lan')):
        x = -.04 + i * .02; cyl(.0014, .0004, (x, -.052, .0301), led, b=0, n=14); label(t, .0022, 'mark_' + t.replace('.', ''), (x, -.0585, .03015), FLAT, ink='#8a8c8c', bg='#e7e7e4', rough=.5)
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.008, .005, (sx * .095, sy * .05, .0025), mat('feet', 'rubber', '#77787a', .8, 0, .04), n=20)
    y = D / 2; blue = mat('blue', 'plastic', '#2f6fb3', .5, 0, .04)
    for i in range(5):
        x = -.060 + i * .0205; m = blue if i == 0 else gr; box((.0165, .004, .0145), (x, y - .001, .0165), m, b=.0008); box((.0125, .001, .0085), (x, y + .0012, .0155), dk, b=0); box((.006, .001, .003), (x, y + .0012, .0215), dk, b=0)
    cyl(.004, .003, (.041, y, .0165), dk, axis='y'); box((.009, .003, .006), (.058, y, .0165), gr, b=.0008)
    ant = [(-.106, -.17), (-.083, -.02), (.083, .02), (.106, .17)]
    for i, (x, t) in enumerate(ant):
        part(f'antenna_{i + 1}', (x, y + .006, .02), (math.radians(-6), t, 0)); cyl(.0055, .013, (x, y + .004, .02), gr, axis='y', b=.001, n=24); cyl(.0062, .014, (x, y + .008, .026), wh, b=.002, n=24)
        o = prism(rr(.0165, .009, .0035, 6), .15, (x, y + .008, .105), wh, b=.0025, seg=3)
        warp(o, lambda V: V * np.column_stack([1 - .22 * np.maximum(0, V[:, 2] / .075)] * 2 + [np.ones(len(V))]))


def drive():
    al = mat('shell', 'blast', '#50555c', .36, 1, .05); rub = mat('bumper', 'rubber', '#d2622a', .6, 0, .05); blk = mat('black', 'plastic', '#111214', .5, 0, .05); W, L, H = .075, .115, .0135
    part('drive'); prism(rr(W, L, .008, 8), H, (0, 0, H / 2 + .0006), al, b=.0022, seg=4); tube([(x, y, H / 2 + .0006) for x, y in rr(W + .001, L + .001, .0085, 8)], .0036, rub, sec=[(x * .45, y * 1.25) for x, y in rr(2, 2, .7, 4)], closed=True, up=(0, 0, 1), smooth=50)
    label('2 TB', .0055, 'capacity', (-.022, -.043, H + .00068), FLAT, ink='#dfe2e6', bg='#50555c', rough=.36, metal=1); cyl(.001, .0002, (.028, -.048, H + .0007), mat('led', 'flat', '#ffffff', .4, emit='#eaf4ff', estr=3), b=0, n=10)
    port(0, L / 2 + .0042, H / 2 + .0006, .010, .0045, blk, 'y')
    part('cable'); y = L / 2 + .004; box((.0125, .022, .0065), (0, y + .012, H / 2), blk, b=.0018, seg=3); box((.0084, .006, .0025), (0, y, H / 2), al, b=.0008)
    c = mat('braid', 'cloth', '#2b2d31', .85, 0, .012); tube(smoothpath([(0, y + .02, H / 2), (0, y + .04, .005), (.04, y + .055, .0022), (.085, y + .02, .0022), (.075, y - .04, .0022), (.062, -.03, .0022)], 12), .0021, c, n=10)
    box((.0125, .022, .0065), (.0605, -.043, .0034), blk, b=.0018, seg=3); box((.0084, .008, .0025), (.0597, -.057, .0034), al, b=.0008)


def printer():
    wh = mat('shell', 'plastic', '#dcdcd9', .47, 0, .07); dk = mat('dark', 'plastic', '#2a2c2f', .5, 0, .07); blk = mat('black', 'plastic', '#101112', .55, 0, .06); gl = mat('gloss_black', 'gloss', '#0b0b0d', .1, 0, .1, coat=.6); W, D, H = .43, .35, .15
    pg, d = picture(724, 1024, '#f7f6f2'); d.text((80, 80), 'Quarterly summary', font=font(44, 'Bold'), fill='#23252b'); text_block(d, 80, 170, 560, 17, 20, seed=4); d.rectangle([80, 720, 640, 722], fill='#777')
    for i, h in enumerate((120, 90, 150, 60, 180, 130, 100)): d.rectangle([100 + i * 76, 950 - h, 146 + i * 76, 950], fill=('#5a84b5', '#c97c50')[i % 2])
    pm = mat('printed', pic=pg, rough=.8); pap = mat('paper', 'paper', '#f4f3ef', .85, 0, .1); edge = mat('sheets', 'pages', '#efeee9', .85, 0, .03)
    part('body')
    prism(rr(W, D, .02, 8), .062, (0, 0, .038), wh, b=.004, seg=3); prism(rr(W, D, .02, 8), .050, (0, .0, .110), wh, b=.004, seg=3); box((W - .014, D - .014, .02), (0, .004, .077), dk, b=0)
    box((.30, .02, .040), (0, -D / 2 + .006, .083), blk, b=.002); box((.27, .004, .024), (0, -D / 2 - .0035, .081), mat('void', 'flat', '#030303', .9), b=0)
    for sx in (-1, 1): 
        for sy in (-1, 1): cyl(.012, .008, (sx * .18, sy * .14, .004), blk, n=24)
    # control panel, tilted
    M = Matrix.Translation((.0, -D / 2 - .003, .118)) @ Matrix.Rotation(math.radians(-24), 4, 'X'); place(box((.34, .012, .044), (0, 0, 0), gl, b=.003, seg=3), M)
    ui, d = picture(480, 270, '#101828'); d.text((24, 18), 'Ready', font=font(38, 'SemiBold'), fill='#f2f4f8'); d.text((456, 24), '9:42', font=font(26), fill='#b8c2d4', anchor='ra')
    for i, (c, t) in enumerate((('#4c86c6', 'Copy'), ('#5aa57d', 'Scan'), ('#cf8a4a', 'Print'))): d.rounded_rectangle([24 + i * 148, 90, 156 + i * 148, 240], 16, fill=c); d.text((90 + i * 148, 212), t, font=font(24, 'SemiBold'), fill='white', anchor='mm')
    place(display(.062, .035, ui, (0, -.0062, 0)), M)
    for i, x in enumerate((-.13, -.10, .06, .09, .13)): place(cyl(.0065, .0012, (x, -.0062, 0), dk, axis='y', b=.0004, n=28), M)
    part('lid', (0, D / 2 - .02, .136)); prism(rr(W - .004, D - .02, .018, 8), .014, (0, .006, .1435), dk, b=.0035, seg=3); prism(rr(W - .06, D - .09, .012, 6), .002, (0, .0, .1512), wh, b=.0008)
    part('paper_tray', (0, -D / 2, .038)); box((.29, .012, .036), (0, -D / 2 - .003, .036), dk, b=.003, seg=3); prism(rr(.09, .014, .006, 6), .004, (0, -D / 2 - .009, .046), blk, axis='y', b=.001)
    part('output_tray', (0, -D / 2, .06)); box((.24, .19, .004), (0, -D / 2 - .09, .060), blk, b=.0015); box((.23, .006, .014), (0, -D / 2 - .183, .067), blk, b=.002)
    def sheet(u, v, dx=0, a=0, dz=0): x = (u - .5) * .21; y = -(v) * .19; return (x * cos(a) - y * sin(a) + dx, x * sin(a) + y * cos(a) - D / 2 + .012, .0635 + dz + .013 * (1 - v) ** 2 + .004 * (abs(u - .5) * 2) ** 2)
    grid(lambda u, v: sheet(u, v, .002, .012), 10, 16, pap, thick=.0002); grid(lambda u, v: sheet(u, v, -.001, -.01, .0009), 10, 16, pap, thick=.0002); o = grid(lambda u, v: sheet(u, 1 - v, 0, 0, .0016), 10, 16, pm, uv='unit')
    part('back'); box((.3, .004, .05), (0, D / 2 + .001, .10), dk, b=.0015); [box((.012, .004, .02), (sx * .11, D / 2 + .004, .10), blk, b=.0015) for sx in (-1, 1)]; label('100-240 V  50/60 Hz  0.6 A', .0032, 'rating', (-.10, D / 2 + .00015, .04), (0, 0, pi), ink='#5a5c5e', bg='#dcdcd9'); prism(rr(.02, .012, .003, 4), .002, (-.16, D / 2 + .001, .04), blk, axis='y', b=.0003)


def tablet():
    al = mat('shell', 'blast', '#8a8d93', .34, 1, .05); gl = mat('bezel', 'gloss', '#070708', .07, 0, .1, coat=.6); wh = mat('pen_body', 'plastic', '#eeeeec', .38, 0, .04); W, L, T = .1785, .2476, .0061
    M = Matrix.Rotation(math.radians(4), 4, 'Z'); part('tablet'); prism(rr(W, L, .011, 10), T, (0, 0, T / 2), al, b=.0014, seg=4); prism(rr(W - .0022, L - .0022, .0101, 10), .0006, (0, 0, T + .0001), gl, b=.0002)
    im = dawn(1190, 1660, 21, ('#22384f', '#f0c39a'), ('#7f8fa3', '#1b2733')); d = ImageDraw.Draw(im); d.rounded_rectangle([70, 90, 1120, 1180], 36, fill='#faf8f3'); d.text((130, 140), 'Kitchen plan', font=font(54, 'Bold'), fill='#26282e')
    r = random.Random(3)
    def sk(p, w=5, c='#33415c'):
        q = []
        for (a, b), (e, f) in zip(p, p[1:]):
            for i in range(14): q.append((a + (e - a) * i / 14 + r.uniform(-1.5, 1.5), b + (f - b) * i / 14 + r.uniform(-1.5, 1.5)))
        d.line(q + [p[-1]], fill=c, width=w, joint='curve')
    sk([(180, 300), (1000, 300), (1000, 1050), (180, 1050), (180, 300)], 9); sk([(180, 430), (720, 430), (720, 300)]); sk([(330, 430), (330, 300)]); sk([(520, 430), (520, 300)]); sk([(430, 640), (800, 640), (800, 840), (430, 840), (430, 640)], 6, '#b1573a'); sk([(1000, 780), (880, 780), (880, 1050)])
    for x, y, t in ((600, 260, '4.2 m'), (1050, 660, '3.6 m')): d.text((x, y), t, font=font(32), fill='#b1573a', anchor='mm')
    for x in (500, 620, 740): d.ellipse([x - 28, 870, x + 28, 926], outline='#b1573a', width=5); d.ellipse([x - 28, 560, x + 28, 616], outline='#b1573a', width=5)
    for i, c in enumerate(('#d9dde6', '#5f8fce', '#d58a55', '#77a981', '#9b7fc0', '#c96a66')): d.rounded_rectangle([190 + i * 140, 1470, 300 + i * 140, 1580], 28, fill=c)
    display(W - .017, L - .017, im, (0, 0, T + .00055), rot=FLAT); cyl(.0016, .0002, (0, L / 2 - .0045, T + .0005), mat('lens', 'gloss', '#141f33', .05, 0, .05), b=0, n=16); box((.0014, .022, .0024), (W / 2 + .0002, L / 2 - .045, T / 2), al, b=.0006)
    port(0, -L / 2, T / 2, .009, .0029, mat('port', 'flat', '#050505', .8), 'y'); cyl(.0055, .0012, (-W / 2 + .014, L / 2 - .014, -.0001), gl, b=.0003)
    for o in PARTS[-1].obs: place(o, M)
    part('stylus'); P = Matrix.Translation((W / 2 + .022, -.01, .0045)) @ Matrix.Rotation(math.radians(7), 4, 'Z')
    prof = [(0, -.083), (.0006, -.0828), (.0011, -.0815), (.0033, -.074), (.0043, -.069), (.0045, -.066), (.0045, .076), (.0042, .0775), (0, .0777)]
    place(lathe([(a, -b) for a, b in prof[::-1]], (0, 0, 0), wh, n=40, axis='y'), P); place(cyl(.00455, .0008, (0, -.066, 0), mat('seam', 'flat', '#9a9a98', .6), axis='y', b=0, n=40), P)


def shredder():
    blk = mat('shell', 'plastic', '#1d1e20', .46, 0, .07); gr = mat('bin', 'plastic', '#2f3134', .5, 0, .07); gl = mat('window', 'gloss', '#6d7479', .06, 0, .1, alpha=.10, coat=.3); W, D, H = .33, .215, .39; dk = mat('void', 'flat', '#040404', .9); pap = mat('paper', 'paper', '#f1f0eb', .85, 0, .05); edge_ = mat('paper_ink', 'paper', '#b9b9b8', .85, 0, .05)
    part('bin'); o = prism(rr(W, D, .03, 8), .285, (0, 0, .1525), gr, b=.003, seg=3)
    warp(o, lambda V: V * np.column_stack([1 - .05 * (.5 - V[:, 2] / .285)] * 2 + [np.ones(len(V))]))
    prism(rr(.15, .13, .014, 6), .003, (0, -D / 2 + .0035, .16), dk, axis='y', b=.0008); r = random.Random(4)
    for i in range(210):      # cross-cut ribbons that settle in a loose, curling heap
        x, z = r.uniform(-.061, .061), .112 + r.random() ** 1.3 * (.062 + .010 * sin(i)); a, L_, k = r.uniform(0, pi), r.uniform(.018, .042), r.uniform(-70, 70); y = -D / 2 + .0022 - r.random() * .0034; tw = r.uniform(-.9, .9)
        def f(u, v, k=k, L_=L_, tw=tw): s = (u - .5) * L_; q = k * s; w = (v - .5) * .0036; return (s - q * q * s / 6 - w * sin(q), w * sin(tw * u) * .35, s * q / 2 + w * cos(q))
        o = grid(f, 8, 1, pap if i % 4 else edge_, thick=.00015); M = Matrix.Translation((x, y, z)) @ Matrix.Rotation(a, 4, 'Y'); place(o, M)
    prism(rr(.144, .124, .012, 6), .0015, (0, -D / 2 - .0028, .16), gl, axis='y', b=.0004); prism(rr(.156, .136, .016, 6), .003, (0, -D / 2 + .0005, .16), blk, axis='y', b=.0008, holes=[rr(.143, .123, .011, 6)])
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.012, .012, (sx * .12, sy * .07, .006), blk, n=20)
    part('head', (0, 0, .3)); prism(rr(W + .004, D + .004, .03, 8), .088, (0, 0, .345), blk, b=.01, seg=5); prism(rr(.236, .020, .004, 5), .0012, (0, -.01, .3888), mat('trim', 'gloss', '#3a3c40', .2, .2, .1), b=.0004); prism(rr(.224, .006, .0025, 4), .0008, (0, -.01, .3897), dk, b=0)
    box((.03, .014, .004), (.1, -.055, .3895), gr, b=.0015); cyl(.002, .0008, (.07, -.055, .3892), mat('led', 'flat', '#c8ffd8', .4, emit='#58f08c', estr=3), b=0, n=14); label('AUTO   OFF   REV', .0035, 'switch_marks', (.1, -.068, .38912), FLAT, ink='#a9acb0', bg='#1d1e20')
    prism(rr(.10, .022, .009, 6), .006, (0, -D / 2 - .001, .312), dk, axis='y', b=.001)
    part('sheet'); im, d = picture(700, 640, '#f6f5f0'); d.text((70, 60), 'Statement of account', font=font(36, 'Bold'), fill='#24262b'); text_block(d, 70, 140, 560, 18, 17, seed=9)
    grid(lambda u, v: ((u - .5) * .21, -.01 + .05 * v ** 2, .39 + .19 * v), 4, 16, mat('printed', pic=im, rough=.8), uv='unit'); grid(lambda u, v: ((u - .5) * .21, -.0097 + .05 * v ** 2, .39 + .19 * v), 4, 16, pap)


MODELS = {
    'open-laptop': (laptop, 'Open laptop', ['laptop', 'computer', 'notebook computer', 'screen']),
    'desktop-monitor': (monitor, '27-inch desktop monitor', ['monitor', 'screen', 'display', 'computer']),
    'curved-ultrawide-monitor': (ultrawide, 'Curved ultrawide monitor', ['monitor', 'screen', 'ultrawide', 'curved']),
    'glass-tower-pc': (tower, 'Tower computer with glass side', ['computer', 'pc', 'tower', 'gaming']),
    'mini-desktop-computer': (mini_pc, 'Mini desktop computer', ['computer', 'mini pc', 'desktop']),
    'slim-keyboard': (slim_keyboard, 'Slim wireless keyboard', ['keyboard', 'computer', 'wireless']),
    'wireless-mouse': (mouse, 'Wireless mouse', ['mouse', 'computer', 'pointer']),
    'desktop-webcam': (webcam, 'Webcam with clip', ['webcam', 'camera', 'computer', 'video call']),
    'wifi-router': (router, 'Wi-Fi router with four antennas', ['router', 'network', 'wifi', 'modem']),
    'portable-drive': (drive, 'Portable drive with cable', ['drive', 'storage', 'disk', 'usb']),
    'inkjet-printer': (printer, 'All-in-one inkjet printer', ['printer', 'scanner', 'copier', 'office']),
    'tablet-and-stylus': (tablet, 'Tablet with stylus', ['tablet', 'stylus', 'drawing', 'screen']),
    'paper-shredder': (shredder, 'Paper shredder', ['shredder', 'paper', 'office', 'bin']),
}
