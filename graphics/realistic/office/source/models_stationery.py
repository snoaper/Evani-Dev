from kit import *
RZ = lambda a: Matrix.Rotation(a, 4, 'Z')
TR = lambda *p: Matrix.Translation(p)


def book_stack():
    pg = mat('pages', 'pages', '#e9e0c8', .88, 0, .03); A = spine_atlas(6, 2, 3); z = 0
    for i, (T, H, D, a, dx) in enumerate(((.041, .245, .175, .05, 0), (.028, .235, .165, -.10, .006), (.034, .215, .15, .12, -.006), (.019, .205, .14, -.03, .004), (.024, .19, .125, .24, -.004))):
        part(f'book_{i + 1}'); book(i, A, T, H, D, TR(dx, 0, z + T / 2) @ RZ(a) @ Matrix(((0, 0, -1, H / 2), (0, 1, 0, 0), (1, 0, 0, 0), (0, 0, 0, 1))), pg, hard=i != 3); z += T + .0003


def notebook():
    pap = mat('page_edge', 'pages', '#f1eee4', .85, 0, .02); wire = mat('wire', 'gloss', '#c4c7ca', .2, 1, .05); cov = mat('cover', 'leather_white', '#27313c', .6, 0, .06, n=1.6, tint=1); W, L = .148, .21
    def page(seed, title):
        im, d = picture(1050, 1490, '#f7f4ea'); r = random.Random(seed)
        for y in range(170, 1460, 52): d.line([(0, y), (1050, y)], fill='#cfd8e2', width=2)
        d.line([(120, 0), (120, 1490)], fill='#e3b9b3', width=2); handwrite(d, 150, 146, title.lower(), 30, '#26345c', r, 5); y = 218
        for i in range(r.randint(13, 16)):
            x = 150 + (40 if r.random() < .4 else 0); lim = r.uniform(620, 980)
            while x < lim: x = handwrite(d, x, y, r.choice(WORDS), 19, ('#26345c', '#2c3b66', '#223056')[r.randrange(3)], r, 3) + 24
            y += 52 * (2 if r.random() < .2 else 1)
        x0, y0 = r.randint(180, 480), 1180; q = [(x0 + 170 * cos(t) * (1 + .02 * sin(9 * t)), y0 + 110 * sin(t) + 60) for t in np.linspace(0, 6.6, 70)]; d.line(q, fill='#26345c', width=4, joint='curve'); d.line([(x0 + 180, y0 + 40), (x0 + 330, y0 - 20)], fill='#26345c', width=4); return im
    for sx, t, n in ((-1, 'Tuesday', .0036), (1, 'To do', .0070)):
        part('left_pages' if sx < 0 else 'right_pages'); X = sx * (W / 2 + .007)
        prism(rr(W + .003, L + .004, .004, 5), .0012, (X, 0, .0006), cov, b=.0004); prism(rr(W, L, .003, 4), n, (X, 0, .0012 + n / 2), pap, b=0, g=2)
        top = .0014 + n; h = lambda u, v, sx=sx, k=.006: (X + (u - .5) * W * .999, (v - .5) * L * .999, top + k * max(0, (sx * (u - .5) * 2 - .55) / .45) ** 2 * (v if sx > 0 else .3) + .0003 * (1.1 + sin(u * 5)))
        grid(h, 24, 8, mat(f'page{sx}', pic=page(5 + sx, t), rough=.85), uv='unit')
    part('binding')
    for i in range(30):
        y = -L / 2 + .012 + i * (L - .024) / 29
        for d in (-.0011, .0011): tube([(.0108 * cos(a), y + d, .0052 + .0072 * sin(a)) for a in np.linspace(-.5, pi + .5, 18)], .00045, wire, n=6)
        for sx in (-1, 1): prism(rr(.0035, .0042, .0006, 2), .0002, (sx * .0100, y, .0048 if sx < 0 else .0083), mat('hole', 'flat', '#1c2229', .8), b=0)
    part('pen'); pen(TR(.078, -.045, .0165) @ RZ(.55) @ Matrix.Rotation(.02, 4, 'X'))


def pen(M, col='#1d2733', gold=False):
    b = mat('pen' + col, 'gloss', col, .22, 0, .05, coat=.6); al = mat('pen_metal', 'gloss', '#d6b46c' if gold else '#cfd2d5', .16, 1, .05); o = []; L = lambda p, m: o.append(lathe(p, (0, 0, 0), m, n=32, axis='y'))
    L([(.0004, .0702), (.0011, .0688), (.0014, .066), (.0034, .056), (.0043, .05), (.0045, .046)][::-1], al); L([(.0045, .046), (.0048, .03), (.0052, .005), (.0052, .002)][::-1], b); L([(.0055, .002), (.0055, -.001)][::-1], al); L([(.0052, -.001), (.0051, -.04), (.0046, -.066), (.0040, -.068)][::-1], b); L([(.0024, -.067), (.0024, -.074), (.0018, -.075), (0, -.075)][::-1], al)
    o.append(box((.0022, .042, .0009), (0, .046, .0068), al, b=.0004)); o.append(box((.0022, .0035, .0035), (0, .0655, .0053), al, b=.0004)); [place(q, M) for q in o]


def pencil(M, col, worn=0.):
    b = mat('pencil' + col, 'gloss', col, .32, 0, .05); w = mat('cedar', 'white_maple_veneer', '#d6b182', .7, 0, .10, tint=.6); g = mat('graphite', 'gloss', '#2c2c2e', .35, .3, .05); br = mat('ferrule', 'gloss', '#c9a45c', .25, 1, .05); rb = mat('eraser', 'rubber', '#c9786f', .8, 0, .03); L = .165 - worn; o = []
    hx = [(.0037 * cos(pi / 3 * i), .0037 * sin(pi / 3 * i)) for i in range(6)]; a_ = .0033; hex_ = lambda t: min(.0036, a_ / cos((t + pi / 6) % (pi / 3) - pi / 6)); zc = lambda q: L + (.00355 - q) / .0037 * .0212 * 1.0      # the sharpener's cone meets the flats in scallops
    o.append(grid(lambda u, v: (hex_(2 * pi * u) * cos(2 * pi * u), hex_(2 * pi * u) * sin(2 * pi * u), zc(hex_(2 * pi * u)) * v), 48, 1, b, smooth=25)); o.append(grid(lambda u, v: ((hex_(2 * pi * u) * (1 - v) + .0011 * v) * cos(2 * pi * u), (hex_(2 * pi * u) * (1 - v) + .0011 * v) * sin(2 * pi * u), zc(hex_(2 * pi * u) * (1 - v) + .0011 * v)), 48, 4, w)); o.append(lathe([(.0013, zc(.0013)), (.0004, zc(.0004)), (0, zc(.0002))], (0, 0, 0), g, n=12)); o.append(lathe([(.0036, -.001), (.0039, 0), (.0037, .002), (.0039, .004), (.0037, .006), (.0039, .011), (.0036, .012)], (0, 0, 0), br, n=20)); o.append(cyl(.0034, .009, (0, 0, -.004), rb, b=.0014, n=20)); [place(q, M) for q in o]


def pen_cup():
    cup = mat('glaze', 'gloss', '#cfd3cd', .2, 0, .08, coat=.5); raw = mat('raw_clay', 'paper', '#b79a7c', .85, 0, .04, n=2); R, H = .041, .102
    part('cup'); lathe([(0, 0), (R - .004, 0), (R - .001, .002), (R, .006), (R, .022)], (0, 0, 0), raw, n=72); lathe([(R, .022), (R + .0006, .0235), (R + .0004, .06), (R + .0008, H - .004), (R, H - .001), (R - .0018, H), (R - .0036, H - .0012), (R - .0042, H - .004), (R - .0044, .008), (0, .006)], (0, 0, 0), cup, n=72)
    part('contents'); r = random.Random(8)
    def lean(a, t, z=.012): return TR(.026 * cos(a), .026 * sin(a), z) @ RZ(a) @ Matrix.Rotation(t, 4, 'Y') @ RZ(r.random() * 3)
    for a, c, w in ((.3, '#d39a2b', 0), (1.4, '#2f4a6b', .02), (2.3, '#d39a2b', .035), (3.4, '#8e2f2a', .01), (4.2, '#2f5a46', .028)): pencil(lean(a, -.03 - .10 * r.random()) @ TR(0, 0, .004), c, w)
    for a, c in ((5.1, '#1d2733'), (5.9, '#7b2a2a')): pen(lean(a, -.02, .088) @ Matrix.Rotation(-pi / 2, 4, 'X'), c)
    st = mat('ruler', 'brushed', '#c9ccce', .25, 1, .05); ru, d = picture(200, 1600, '#c4c7ca')
    for i in range(160): d.line([(0, 1590 - i * 10), (90 if i % 10 == 0 else 60 if i % 5 == 0 else 38, 1590 - i * 10)], fill='#1f2022', width=2); i % 10 == 0 and d.text((120, 1590 - i * 10), str(i // 10), font=font(34, 'SemiBold'), fill='#1f2022', anchor='mm')
    M = TR(-.004, .024, .008) @ Matrix.Rotation(-.10, 4, 'X') @ Matrix.Rotation(.09, 4, 'Y'); place(box((.026, .0008, .2), (0, 0, .1), st, b=.0002), M); place(decal(.0252, .199, (0, -.0005, .1), mat('ruler_marks', pic=ru, rough=.28, metal=.9)), M)


def stapler():
    en = mat('enamel', 'gloss', '#7e2b27', .24, 0, .08, coat=.7); al = mat('steel', 'brushed', '#c2c5c8', .24, 1, .018, n=.6); rub = mat('base_pad', 'rubber', '#1a1a1b', .8, 0, .04); dk = mat('dark', 'plastic', '#222326', .5, 0, .05); L = .152
    part('base'); prof = [(-.076, .003), (-.074, .0095), (-.068, .0115), (.045, .0115), (.066, .015), (.075, .013), (.077, .003)]
    prism(prof, .036, (0, 0, 0), en, axis='x', b=.0025, seg=4); prism(rr(.034, .148, .008, 6), .004, (0, 0, .002), rub, b=.0012); prism(rr(.017, .015, .002, 4), .0022, (0, -.062, .0123), al, b=.0005)
    for s in (-1, 1): box((.0035, .0016, .0006), (s * .0028, -.0625, .0135), dk, b=.0002)
    for sx in (-1, 1): prism([(.038, .010), (.072, .010), (.072, .030), (.064, .040), (.050, .040), (.042, .030)], .0018, (sx * .0135, 0, 0), al, axis='x', b=.0004)
    ang = math.radians(-9); piv = (0, .058, .031); part('arm', piv, (ang, 0, 0)); cyl(.0036, .032, piv, al, axis='x', b=.0008, n=24)
    box((.0155, .135, .010), (0, -.009, .0285), al, b=.001); box((.012, .006, .012), (0, -.0745, .0285), al, b=.0008); box((.0125, .11, .0008), (0, -.015, .0338), dk, b=.0002)
    top = [(-.080, .0325)] + [(p.x, p.y) for p in smoothpath([(-.082, .036), (-.0805, .0425), (-.072, .0475), (-.052, .0518), (-.02, .0552), (.025, .0563), (.055, .0540), (.0715, .0475), (.0785, .037)], 6)] + [(.077, .0325)]
    prism(top, .031, (0, 0, .001), en, axis='x', b=.0062, seg=6); tube([(s * .0157, y, .0365) for s in (1,) for y in (-.07, .068)], .0006, al, n=6); tube([(-.0157, y, .0365) for y in (-.07, .068)], .0006, al, n=6); part('staples')
    for i in range(3): M = TR(.055 + i * .012, -.03 + i * .017, .0004) @ RZ(i * 1.3); place(tube(fillet([(-.006, .006, 0), (-.006, 0, 0), (.006, 0, 0), (.006, .006, 0)], .0008, 3), .0003, al, n=6), M)


def tape_dispenser():
    blk = mat('shell', 'plastic', '#232528', .4, 0, .05); al = mat('blade', 'brushed', '#c9ccce', .22, 1, .04); tp = mat('tape', 'gloss', '#d9c79a', .12, 0, .05, coat=.6); core = mat('core', 'paper', '#e4e0d4', .8, 0, .04); rub = mat('pad', 'rubber', '#3b3c3e', .85, 0, .03)
    part('body'); prof = smoothpath([(.066, .002), (.071, .02), (.066, .040), (.052, .046), (.030, .030), (.004, .021), (-.022, .025), (-.046, .040), (-.060, .044), (-.071, .040), (-.077, .020), (-.078, .002)], 6)
    for sx in (-1, 1): prism([(y, z) for y, z, *_ in [(p.x, p.y) for p in [Vector((a[0], a[1])) for a in prof]]], .009, (sx * .0195, 0, 0), blk, axis='x', b=.0032, seg=4)
    prism([(-.0775, .002), (-.0765, .020), (-.070, .0385), (-.055, .036), (-.03, .016), (.03, .016), (.055, .034), (.066, .036), (.069, .020), (.065, .002)], .034, (0, 0, 0), blk, axis='x', b=.001); prism(rr(.044, .14, .01, 6), .003, (0, -.003, .0012), rub, b=.0008)
    box((.024, .010, .0012), (0, -.0735, .0435), al, b=.0003); 
    for i in range(16): prism([(-.00068, .001), (.00068, .001), (0, -.0014)], .0012, (-.0112 + i * .0015, -.0785, .0435), al, b=0)
    part('roll', (0, .012, .052)); c = (0, .012, .052); lathe([(.0132, -.0095), (.0145, -.0095), (.0145, .0095), (.0132, .0095), (.0132, -.0095)], c, core, n=64, axis='x'); lathe([(.0145, -.0093), (.0335, -.0093), (.0338, -.009), (.0338, .009), (.0335, .0093), (.0145, .0093)], c, tp, n=96, axis='x'); cyl(.0128, .024, c, blk, axis='x', b=.002, n=48); cyl(.004, .046, c, blk, axis='x', b=.001, n=24)
    part('tongue'); grid(lambda u, v: ((u - .5) * .018, .012 - .0338 * .86 + (-.0795 + .0171) * v, .052 + .0338 * .5 * (1 - v) + (-.0077) * v - .0 + .001 * sin(pi * v)), 4, 14, tp, thick=.0001)


def calculator():
    sh = mat('shell', 'plastic', '#d9d8d2', .45, 0, .05); dk = mat('face', 'plastic', '#3a3d42', .42, 0, .05); W, L = .105, .148; M = Matrix.Rotation(math.radians(5), 4, 'X')
    part('body'); prism(rr(W, L, .01, 8), .012, (0, 0, .010), sh, b=.003, seg=4); prism(rr(W - .008, .046, .006, 6), .0016, (0, .046, .0163), dk, b=.0006)
    im, d = picture(900, 260, '#aab5a2'); f = ImageFont.truetype('/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Bold.ttf', 150); d.text((862, 140), '48 162.75', font=f, fill='#1b211b', anchor='rm'); d.text((868, 146), '48 162.75', font=f, fill='#8f9a88', anchor='rm'); d.text((862, 140), '48 162.75', font=f, fill='#1b211b', anchor='rm'); d.text((26, 24), 'M', font=font(40, 'Bold'), fill='#1b211b')
    prism(rr(.086, .0275, .002, 4), .0008, (0, .040, .0173), mat('lcd_frame', 'gloss', '#17191b', .25, 0, .1), b=.0002); decal(.082, .0237, (0, .040, .01775), mat('lcd', pic=im, rough=.32), FLAT)
    prism(rr(.034, .008, .001, 3), .0005, (.022, .062, .0172), mat('solar', 'gloss', '#1a1012', .1, .2, .05), b=0); [box((.0004, .008, .0003), (.0135 + i * .0085, .062, .01755), sh, b=0) for i in range(3)]
    part('keys'); K = [['MC', 'MR', 'M-', 'M+', 'C'], ['7', '8', '9', '%', 'AC'], ['4', '5', '6', 'x', '/'], ['1', '2', '3', '+', '-'], ['0', '00', '.', '', '=']]; S = 128; at, d = picture(S * 5, S * 5)
    for r, row in enumerate(K):
        for c, t in enumerate(row):
            bg = '#c4552f' if t in ('C', 'AC') else '#5c6067' if c > 2 or r == 0 else '#33363b'; d.rectangle([c * S, r * S, c * S + S, r * S + S], fill=bg); g = {'x': '×', '/': '÷', '-': '−'}.get(t, t)
            if t == '': d.rectangle([c * S, (r - 1) * S, c * S + S, r * S + S], fill=bg); d.text((c * S + 64, r * S), '+', font=font(74, 'SemiBold'), fill='#f4f3ef', anchor='mm')
            else: d.text((c * S + 64, r * S + 64), g, font=font(66 if len(t) < 2 else 44, 'SemiBold'), fill='#f4f3ef', anchor='mm')
    km = mat('keycaps', pic=at, rough=.5); sys_cap = __import__('models_input').cap
    for r, row in enumerate(K):
        for c, t in enumerate(row):
            if (r, c) == (3, 3): continue
            tall = (r, c) == (4, 3); w, h = .0162, .0132; x, y = (c - 2) * .0192, .0125 - r * .0168
            prism(rr(w + .0012, (h + (.0168 if tall else 0)) + .0012, .003, 5), .0004, (x, y + (.0084 if tall else 0), .0161), mat('gap', 'flat', '#4b4b49', .8), b=0)
            sys_cap(x, y + (.0084 if tall else 0), .0158, w, h + (.0168 if tall else 0), .0036, km, 0, (c / 5, 1 - (r + 1) / 5, (c + 1) / 5, 1 - (r - (1 if tall else 0)) / 5), taper=.0016, dish=.0004, r=.003)
    [place(o, M) for p in PARTS for o in p.obs]; box((.08, .012, .013), (0, .052, .0105), mat('foot', 'rubber', '#2a2b2d', .8, 0, .04), b=.002)


def doc(seed, title, w=724, h=1024):
    im, d = picture(w, h, '#f6f4ee'); d.text((70, 70), title, font=font(40, 'Bold'), fill='#25272c'); d.text((70, 130), f'Ref {seed * 137 + 1204}   12 March', font=font(18), fill='#666'); text_block(d, 70, 200, w - 140, 17, 22, seed=seed); d.rectangle([70, 800, w - 70, 802], fill='#999'); text_block(d, 70, 830, w - 140, 15, 5, seed=seed + 9); return im


def letter_tray():
    wire = mat('wire', 'plastic', '#26282b', .4, .1, .05); pap = mat('sheets', 'pages', '#efece2', .85, 0, .02); W, D = .255, .34; pmats = [mat(f'doc{i}', pic=doc(i + 3, t), rough=.85) for i, t in enumerate(('Lease renewal', 'Travel claim', 'Parts order'))]
    for t in range(3):
        z = .012 + t * .085; part(f'tray_{t + 1}'); fr = lambda z_, w=W, d=D: [(x, y, z_) for x, y in rr(w, d, .016, 6)]
        tube(fr(z), .0022, wire, closed=True, n=8, up=(0, 0, 1)); y0, y1 = -D / 2, D / 2
        tube(fillet([(-W / 2, y0 + .05, z), (-W / 2, y0 + .05, z + .048), (-W / 2, y1, z + .048), (W / 2, y1, z + .048), (W / 2, y0 + .05, z + .048), (W / 2, y0 + .05, z)], .016), .0022, wire, n=8)
        for i in range(27): x = (i - 13) * .009; tube(fillet([(x, y0, z), (x, y1, z), (x, y1, z + .048)], .004, 3), .0008, wire, n=6)
        for i in range(6): y = y0 + .028 + i * .056; tube([(-W / 2, y, z - .0012), (W / 2, y, z - .0012)], .0011, wire, n=6)
        for i in range(24):
            y = y0 + .062 + i * .0115
            for sx in (-1, 1): tube([(sx * W / 2, y, z), (sx * W / 2, y, z + .048)], .0008, wire, n=6)
        for sx in (-1, 1):
            for y in (y0 + .05, y1 - .02): tube([(sx * (W / 2 + .003), y, z - .008), (sx * (W / 2 + .003), y, z + .079)], .0026, wire, n=8) if t < 2 else tube([(sx * (W / 2 + .003), y, z - .008), (sx * (W / 2 + .003), y, z + .05)], .0026, wire, n=8)
        n = (.016, .007, .011)[t]; part(f'papers_{t + 1}'); M = TR(.002 * (t - 1), -.006, z + .0012) @ RZ((.012, -.02, .006)[t]); place(prism(rr(.21, .297, .0004, 1), n, (0, 0, n / 2), pap, b=0, g=2), M)
        for k in range(2): place(grid(lambda u, v, k=k: ((u - .5) * .21, (v - .5) * .297, n + .0006 + k * .0007 + .0028 * k * (max(0, .5 - v) * 2) ** 3), 6, 10, pmats[(t + k) % 3] if k else pap, uv='unit' if k else 'metres'), M @ RZ(.022 * (k + 1) * (-1) ** t))


def binders():
    pg = mat('pages', 'pages', '#efece2', .85, 0, .03); al = mat('ring_steel', 'gloss', '#c8cbce', .2, 1, .04); x = 0; H, D = .318, .285; lean = 0
    for i, (c, t) in enumerate((('#22384f', 'ACCOUNTS'), ('#22384f', 'CONTRACTS'), ('#7c2d28', 'INSURANCE'), ('#3d4a41', 'PROJECTS'), ('#c9c4b6', 'RECEIPTS'))):
        T = .072 if i != 2 else .05; k = mat('board' + c, 'leather_white', c, .55, 0, .06, n=.8, tint=1); part(f'binder_{i + 1}'); tilt = 0 if i < 4 else -.16; M = TR(x + T / 2, 0, 0) if not tilt else TR(x + T / 2 + H * sin(-tilt) * 0 + .054, 0, .0) @ Matrix.Rotation(tilt, 4, 'Y') @ TR(0, 0, 0); o = []
        for s in (-1, 1): o.append(prism(rr(D, H, .003, 4), .0026, (s * (T / 2 - .0013), 0, H / 2), k, axis='x', b=.0007))
        o.append(box((T, .0026, H), (0, -D / 2 + .0008, H / 2), k, b=.0008)); lb, d = picture(300, 900, '#f1eee4'); d.rectangle([12, 12, 288, 888], outline='#8b8f95', width=4); g = Image.new('L', (860, 120), 0); ImageDraw.Draw(g).text((430, 60), t, font=font(86, 'Bold'), fill=255, anchor='mm'); lb.paste('#2a2c31', (92, 20), g.rotate(90, expand=True)); w = min(.042, T - .014)
        o.append(decal(w, w * 3, (0, -D / 2 - .00065, .205), mat('label' + t, pic=lb, rough=.6))); hole = lathe([(.0125, 0), (.0135, .0012), (.0125, .0018), (.0105, .0014), (.0100, -.0016)], (0, -D / 2 - .0002, .062), al, n=40, axis='y'); o.append(hole); o.append(cyl(.0100, .0006, (0, -D / 2 - .0006, .062), mat('void', 'flat', '#0a0a0a', .9), axis='y', b=0, n=32))
        o.append(prism(rr(T * (.62, .45, .7, .5, .35)[i], .222, .0005, 1), .297, (0, .012, .0105 + .1485), pg, b=0, g=0)); [o.append(tube([(.018 * cos(a), -.105 + .018 * sin(a) + .01, zz) for a in np.linspace(0, 2 * pi, 24, endpoint=False)], .0016, al, closed=True, n=6)) for zz in (.119, .199)]
        [place(q, M) for q in o]; x += T + .0015


def wastebasket():
    m = mat('mesh_steel', 'expanded', '#3a3d41', .42, .3, .024); st = mat('rim', 'plastic', '#232528', .4, .2, .05); pap = mat('crumpled', 'paper', '#ece9df', .85, 0, .08); H, R0, R1 = .30, .105, .14
    part('basket'); lathe([(R0, .006), (R1, H)], (0, 0, 0), m, n=96); lathe([(R1 - .0015, H), (R0 - .0015, .0065)], (0, 0, 0), m, n=96); lathe([(0, .004), (R0, .004), (R0 + .003, .001), (R0 + .003, .016), (R0, .017)], (0, 0, 0), st, n=96); lathe([(0, .008), (R0, .008)], (0, 0, 0), st, n=64); tube([(R1 * cos(a), R1 * sin(a), H) for a in np.linspace(0, 2 * pi, 96, endpoint=False)], .0042, st, closed=True, n=12)
    for i in range(9):
        part(f'paper_{i + 1}'); a = i * 2.4; q = .055 if i else 0; r = rng.uniform(.038, .05); c = Vector((q * cos(a), q * sin(a), (.13, .055, .06, .065, .135, .14, .145, .205, .21, .20)[i] + .01)); V, T = ball(4); s = i * 7.3; Q = []; cuts = [(Vector((rng.gauss(0, 1), rng.gauss(0, 1), rng.gauss(0, 1))).normalized(), rng.uniform(.78, .98)) for _ in range(38)]      # sheet facets
        for n in V:
            n = Vector(n); d = min(o / max(n.dot(q), .05) for q, o in cuts); d = min(d, 1.1) * (1 + .06 * noise(n * 2.2 + Vector((s, 0, 0)))) - .20 * abs(noise(n * 2.4 + Vector((0, s, 0)))) ** .8 - .075 * abs(noise(n * 5 + Vector((s, s, 0)))) ** .8
            Q.append(tuple(n * (r * d)))
        add((np.array(Q), T, None), pap, c, (rng.random() * 3, rng.random() * 3, 0), smooth=22)


def scissors():
    st = mat('blade', 'gloss', '#dcdee0', .28, 1, .05); hd = mat('handle', 'plastic', '#c2502c', .38, 0, .05); sc = mat('pivot', 'gloss', '#a9adb0', .25, 1, .04)
    for s, n in ((-1, 'half_a'), (1, 'half_b')):
        part(n, (0, 0, .003), (0, 0, -s * .16)); z = .003 + s * .0011
        bl = [(-.0062 * s, -.004), (.0062 * s, -.002), (.0070 * s, -.02), (.0052 * s, -.07), (.0006 * s, -.112), (-.0010 * s, -.112), (-.0042 * s, -.06)]; bl = [(-x, y) for x, y in bl] if s < 0 else bl
        o = prism([(x * (1), y) for x, y in ([(-.0062, .012), (-.0060, -.03), (-.0036, -.08), (-.0002, -.113), (.0016, -.110), (.0056, -.04), (.0066, .012)] if s > 0 else [(-.0066, .012), (-.0056, -.04), (-.0016, -.110), (.0002, -.113), (.0036, -.08), (.0060, -.03), (.0062, .012)])], .0018, (0, 0, z), st, b=.0004)
        cx = -s * .021 * -1; big = s > 0; w, l = (.0185, .034) if big else (.0165, .022); cx = s * .022; cy = .058 if big else .048
        lp = [(cx + w * cos(a) * (1 + .10 * sin(a)), cy + l * sin(a), .0062) for a in np.linspace(0, 2 * pi, 56, endpoint=False)]; tube(lp, .0052, hd, sec=[(x * .9, y * 1.1) for x, y in rr(2, 2, .9, 5)], closed=True, up=(0, 0, 1), smooth=60)
        tube(smoothpath([(0, .004, .0045), (s * .004, .018, .0055), (cx - s * w * .66, cy - l * .82, .0062)], 8), lambda t: .0056 + .0010 * sin(pi * t) - .0036 * max(0, t - .75) / .25, hd, sec=[(x * 1.1, y * .8) for x, y in rr(2, 2, .9, 5)], up=(0, 0, 1), smooth=60)
    part('pivot'); lathe([(0, .0002), (.0050, .0002), (.0052, .0006), (.0052, .0058), (.0045, .0068), (0, .0072)], (0, 0, 0), sc, n=36); box((.0072, .0010, .0008), (0, 0, .0072), mat('slot', 'flat', '#222222', .8), b=0)


MODELS = {
    'book-stack': (book_stack, 'Stack of five books', ['books', 'stack', 'reading', 'library']),
    'open-spiral-notebook': (notebook, 'Open spiral notebook with pen', ['notebook', 'pen', 'writing', 'stationery']),
    'pencil-cup': (pen_cup, 'Ceramic cup of pencils and pens', ['pencils', 'pens', 'cup', 'stationery']),
    'desk-stapler': (stapler, 'Desk stapler', ['stapler', 'stationery', 'office']),
    'tape-dispenser': (tape_dispenser, 'Tape dispenser', ['tape', 'dispenser', 'stationery']),
    'desk-calculator': (calculator, 'Desk calculator', ['calculator', 'office', 'accounting']),
    'letter-tray': (letter_tray, 'Three-tier letter tray with papers', ['letter tray', 'paper', 'in tray', 'office']),
    'ring-binders': (binders, 'Row of ring binders', ['binders', 'files', 'folders', 'office']),
    'mesh-wastebasket': (wastebasket, 'Mesh wastebasket with crumpled paper', ['bin', 'wastebasket', 'trash', 'paper']),
    'office-scissors': (scissors, 'Office scissors', ['scissors', 'stationery', 'cutting']),
}
