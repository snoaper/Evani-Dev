from kit import *
from models_av import ring, disc


def smartphone():
    al = mat('frame', 'blast', '#7e858d', .28, 1, .04); gl = mat('front', 'gloss', '#060607', .05, 0, .08, coat=.7); bk = mat('back_glass', 'gloss', '#33414c', .22, 0, .08, coat=.4); W, L, T = .0716, .1496, .0079; dk = mat('void', 'flat', '#050506', .8)
    P = Matrix.Translation((0, 0, 0)); part('phone'); prism(rr(W, L, .0118, 14), T - .0012, (0, 0, T / 2), al, b=.0016, seg=5); prism(rr(W - .0012, L - .0012, .0113, 14), .0008, (0, 0, T - .0003), gl, b=.0003, seg=3); prism(rr(W - .0012, L - .0012, .0113, 14), .0008, (0, 0, .0004), bk, b=.0003)
    im = dawn(1080, 2340, 41, ('#33285a', '#ee9a72'), ('#7d6c96', '#1a1c34')); d = ImageDraw.Draw(im); d.text((540, 470), '9:42', font=font(250, 'SemiBold'), fill='#ffffff', anchor='mm'); d.text((540, 285), 'Tuesday 14 April', font=font(54, 'Medium'), fill='#f2ecf6', anchor='mm')
    for i, (a, b, c) in enumerate((('Calendar', 'Site visit moved to 11:30', '#d58a55'), ('Messages', 'Running ten minutes late', '#5aa57d'))): d.rounded_rectangle([54, 1440 + i * 210, 1026, 1624 + i * 210], 44, fill='#e9e4ee'); d.rounded_rectangle([90, 1476 + i * 210, 202, 1588 + i * 210], 28, fill=c); d.text((236, 1480 + i * 210), a, font=font(42, 'Bold'), fill='#26232f'); d.text((236, 1538 + i * 210), b, font=font(40), fill='#4a4656')
    d.rounded_rectangle([370, 2290, 710, 2304], 7, fill='#ffffff'); d.ellipse([505, 60, 575, 130], fill='#000000')
    pl = [(x, y) for x, y in rr(W - .0042, L - .0042, .0098, 12)]; decal(W - .0042, L - .0042, (0, 0, T + .00015), mat('display', pic=Image.new('RGB', (64, 64), '#050506'), rough=.05, emit=im, estr=.9), FLAT, poly=pl)
    for y, l in ((.028, .0095), (.012, .0095)): box((.0010, l, .0026), (-W / 2 - .0001, y, T / 2), al, b=.0004)
    box((.0010, .016, .0026), (W / 2 + .0001, .020, T / 2), al, b=.0004); prism(rr(.0088, .0030, .0015, 5), .0006, (0, -L / 2 - .0001, T / 2), dk, axis='y', b=0); [cyl(.0007, .0004, (sx * (.010 + i * .0021), -L / 2 - .0001, T / 2), dk, axis='y', b=0, n=10) for sx in (-1, 1) for i in range(4)]
    for y in (-.052, .052):
        for sx in (-1, 1): box((.0006, .0010, .0062), (sx * (W / 2 + .00001), y, T / 2), mat('antenna', 'plastic', '#5d646b', .4, 0, .02), b=0)
    # camera plate on the back, phone leaning on a small easel so both sides exist
    prism(rr(.034, .036, .0085, 8), .0014, (.0155, .0535, -.0004), bk, b=.0005, seg=3)
    for x, y in ((.0235, .0615), (.0235, .0455), (.0085, .0535)): cyl(.0064, .0022, (x, y, -.0012), al, b=.0005, n=40); cyl(.0054, .0004, (x, y, -.0024), mat('lens', 'gloss', '#0a0f1c', .04, 0, .03, coat=1), b=.0001, n=36); cyl(.0024, .0002, (x, y, -.0027), mat('iris', 'gloss', '#1b2c4c', .1, 0, .03), b=0, n=24)
    cyl(.0024, .0006, (.0085, .0645, -.0012), mat('flash', 'plastic', '#efe9d6', .3, 0, .02), b=.0001, n=20)
    a = math.radians(66); M = Matrix.Translation((0, .0, .0142)) @ Matrix.Rotation(a, 4, 'X') @ Matrix.Translation((0, L / 2, 0)); [place(o, M) for o in PARTS[-1].obs]
    wd = mat('stand_wood', 'walnut_veneer', '#6b452e', .45, 0, .18, tint=.35, n=.5); part('stand'); prism(rr(.078, .082, .008, 6), .010, (0, .027, .005), wd, b=.0018, seg=3, g=0); box((.078, .008, .010), (0, -.0085, .0145), wd, b=.002, seg=3, g=0)
    o = box((.050, .007, .085), (0, 0, .0425), wd, b=.002, seg=3); place(o, Matrix.Translation((0, .0165, .008)) @ Matrix.Rotation(-(pi / 2 - a), 4, 'X'))


def desk_phone():
    sh = mat('shell', 'plastic', '#2a2c30', .42, 0, .05); dk = mat('keys_base', 'plastic', '#17181a', .5, 0, .05); gl = mat('screen_glass', 'gloss', '#0a0b0d', .08, 0, .1, coat=.5); rub = mat('cord', 'rubber', '#1b1c1e', .6, 0, .03); W, D = .205, .20; TL = math.radians(24); M = Matrix.Translation((0, 0, .048)) @ Matrix.Rotation(TL, 4, 'X')
    n0 = len(PARTS); part('base'); o = [prism(rr(W, D, .014, 8), .022, (0, 0, 0), sh, b=.005, seg=4), prism(rr(.066, .19, .010, 6), .006, (-.066, 0, .0125), dk, b=.002)]
    im, d = picture(960, 540, '#0d1b2c'); d.rectangle([0, 0, 960, 78], fill='#1b3350'); d.text((30, 39), 'Ext 204', font=font(40, 'SemiBold'), fill='#dfe9f5', anchor='lm'); d.text((930, 39), '9:42', font=font(40), fill='#dfe9f5', anchor='rm')
    for i, t in enumerate(('Front desk', 'Workshop', 'Accounts', 'Voicemail  2')): d.rounded_rectangle([24, 100 + i * 108, 936, 196 + i * 108], 14, fill='#16293f'); d.ellipse([48, 126 + i * 108, 92, 170 + i * 108], fill=('#5aa57d', '#5aa57d', '#c96a66', '#d5a24a')[i]); d.text((124, 148 + i * 108), t, font=font(42), fill='#eef3f9', anchor='lm')
    o += [prism(rr(.108, .066, .004, 5), .003, (.040, .054, .0115), gl, b=.0008), display(.098, .0552, im, (.040, .054, .01315), rot=FLAT)]
    for sx in (-1, 1):
        for i in range(4): o.append(prism(rr(.0085, .0065, .002, 4), .003, (.040 + sx * .0605, .074 - i * .0132, .0118), dk, b=.0007))
    S = 128; at, d = picture(S * 3, S * 4, '#3a3d42')
    for i, (t, s) in enumerate((('1', ''), ('2', 'ABC'), ('3', 'DEF'), ('4', 'GHI'), ('5', 'JKL'), ('6', 'MNO'), ('7', 'PQRS'), ('8', 'TUV'), ('9', 'WXYZ'), ('*', ''), ('0', '+'), ('#', ''))): x, y = i % 3 * S + 64, i // 3 * S + 64; d.text((x, y - (12 if s else 0)), t, font=font(56, 'SemiBold'), fill='#eceef0', anchor='mm'); d.text((x, y + 34), s, font=font(20, 'SemiBold'), fill='#aeb3b9', anchor='mm')
    km = mat('keypad', pic=at, rough=.5); cap = __import__('models_input').cap
    for i in range(12): c, r = i % 3, i // 3; o.append(cap(.018 + (c - 1) * .0195, -.0005 - r * .0165, .0105, .0165, .0132, .0034, km, 0, (c / 3, 1 - (r + 1) / 4, (c + 1) / 3, 1 - r / 4), taper=.0014, dish=.0003, r=.0028))
    for i, c in enumerate(('#5a5e64', '#5a5e64', '#a8322b')): o.append(prism(rr(.020, .0095, .003, 5), .0034, (.070, -.001 - i * .0145, .0122), mat('fn' + c, 'plastic', c, .5, 0, .03), b=.0008))
    o.append(prism(rr(.034, .0075, .0035, 6), .003, (.074, -.052, .0120), mat('vol', 'plastic', '#5a5e64', .5, 0, .03), b=.0008)); cyl_ = cyl(.0016, .0006, (.090, .087, .0112), mat('led', 'flat', '#ffd9d2', .4, emit='#ff5038', estr=3), b=0, n=12); o.append(cyl_)
    [place(q, M) for q in o]
    prism([(-.076, .0015), (.084, .0015), (.0875, .078), (-.076, .0085)], .188, (0, 0, 0), sh, axis='x', b=.003, seg=3)
    for sx in (-1, 1):
        for y in (-.055, .066): cyl(.007, .003, (sx * .075, y, .0015), rub, b=.0006, n=24)
    for i, x in enumerate((-.045, -.022, .022)): prism(rr(.0145, .0125, .0008, 2), .0012, (x, .0855, .022), dk, axis='y', b=.0002); prism([(-.0055, -.0045), (.0055, -.0045), (.0055, .002), (.003, .002), (.003, .0045), (-.003, .0045), (-.003, .002), (-.0055, .002)], .0008, (x, .0862, .022), mat('void', 'flat', '#050505', .95), axis='y', b=0)
    for i in range(9): prism(rr(.0022, .020, .001, 3), .0010, (-.032 + i * .008, .0868, .055), mat('void'), axis='y', b=0)
    part('handset', M @ Vector((-.066, 0, .02))); q = []
    h = smoothpath([(-.066, -.088, .026), (-.066, -.06, .038), (-.066, 0, .044), (-.066, .06, .038), (-.066, .088, .026)], 8); q.append(tube(h, lambda t: .0205 + .0035 * abs(2 * t - 1) ** 2, sh, sec=[(x, y * .55) for x, y in rr(2, 2, .75, 6)], up=(0, 0, 1), smooth=60))
    for sy in (-1, 1): q.append(prism(rr(.048, .044, .016, 8), .022, (-.066, sy * .072, .0255), sh, b=.0055, seg=4))
    [place(x, M) for x in q]
    part('cord'); path = smoothpath([(-.075, -.088, .030), (-.082, -.112, .012), (-.112, -.12, .0062), (-.135, -.07, .0062), (-.137, .0, .0062), (-.125, .05, .0062), (-.091, .062, .016)], 40); N = 1100; L = len(path) - 1; pts = []
    for i in range(N):
        t = i / (N - 1) * L; k = min(int(t), L - 1); p = path[k].lerp(path[k + 1], t - k); T = (path[min(k + 1, L)] - path[k]).normalized(); u = Vector((0, 0, 1)); u = (u - T * u.dot(T)).normalized(); w = T.cross(u); a = i / (N - 1) * 2 * pi * 74; e = min(1, i / 30, (N - 1 - i) / 30); pts.append(p + (u * cos(a) + w * sin(a)) * .0045 * e)
    tube(pts, .00125, rub, n=5, smooth=80)


def mirrorless():
    blk = mat('body', 'plastic', '#26282b', .45, 0, .05); lea = mat('grip', 'leather_white', '#1b1b1c', .55, 0, .05, n=3, tint=1); al = mat('mount', 'gloss', '#c6c9cc', .2, 1, .05); gl = mat('glass', 'gloss', '#0b0a18', .03, 0, .05, coat=1); rub = mat('zoom_ring', 'rubber', '#19191a', .7, 0, .03); bar = mat('barrel', 'blast', '#2a2c2f', .38, .7, .05); red = mat('accent', 'gloss', '#c9562b', .3, 0, .05)
    part('body'); prism([(-.062, -.018), (-.050, -.036), (-.036, -.036), (-.029, -.0195), (.060, -.0195), (.064, -.015), (.064, .017), (.060, .021), (-.060, .021), (-.064, .016)], .070, (0, 0, .037), blk, b=.004, seg=4)
    prism([(-.0625, -.0188), (-.0505, -.0368), (-.0355, -.0368), (-.0285, -.0202), (-.0275, -.0195), (-.0275, -.012), (-.063, -.012)], .048, (0, 0, .033), lea, b=.0022, seg=3); box((.022, .004, .046), (.052, -.0185, .034), lea, b=.0015)
    prism([(-.026, 0), (-.017, .0175), (-.012, .020), (.012, .020), (.017, .0175), (.026, 0)], .040, (.006, .0025, .071), blk, axis='y', b=.003, seg=4); label('24 MP', .0045, 'badge', (.006, -.0177, .0815), ink='#d7d9dc', bg='#26282b', weight='SemiBold')
    box((.020, .018, .0012), (.006, .004, .0917), al, b=.0003); [box((.001, .018, .0028), (.006 + sx * .0100, .004, .0930), al, b=.0003) for sx in (-1, 1)]; [box((.003, .018, .0008), (.006 + sx * .0085, .004, .0942), al, b=.0002) for sx in (-1, 1)]
    prism(rr(.030, .022, .007, 6), .010, (.006, .024, .081), rub, axis='y', b=.003, seg=3); prism(rr(.019, .013, .003, 5), .0008, (.006, .0292, .081), gl, axis='y', b=.0002)
    def dial(x, y, z, r, h, m, t=48):
        prism([((r + (.0004 if i % 2 else 0)) * cos(pi * i / t), (r + (.0004 if i % 2 else 0)) * sin(pi * i / t)) for i in range(2 * t)], h, (x, y, z + h / 2), m, b=0, smooth=20); cyl(r - .0006, .0012, (x, y, z + h), m, b=.0004, n=48)
    dial(-.036, .004, .072, .0098, .006, blk); im, d = picture(512, 512, '#26282b')
    for i, t in enumerate(('M', 'A', 'S', 'P', '1', '2', 'II', 'AF')): a = 2 * pi * i / 8; g = Image.new('L', (110, 80), 0); ImageDraw.Draw(g).text((55, 40), t, font=font(62, 'Bold'), fill=255, anchor='mm'); g = g.rotate(-math.degrees(a), expand=True); im.paste('#ecedee', (int(256 + 190 * sin(a) - g.width / 2), int(256 - 190 * cos(a) - g.height / 2)), g)
    decal(.0172, .0172, (-.036, .004, .07875), mat('mode', pic=im, rough=.4), FLAT, poly=[(.0086 * cos(2 * pi * i / 40), .0086 * sin(2 * pi * i / 40)) for i in range(40)])
    dial(-.054, .010, .072, .0075, .0045, blk, 36); cyl(.0075, .003, (-.0455, -.0265, .0725), blk, b=.001, n=36); cyl(.0052, .003, (-.0455, -.0265, .0745), al, b=.001, n=32); cyl(.0024, .0015, (-.0575, -.004, .0725), red, b=.0005, n=20)
    # rear screen and controls
    prism(rr(.078, .052, .003, 5), .003, (.012, .0222, .033), blk, axis='y', b=.001); s = decal(.070, .0467, (.012, .02385, .033), mat('display', pic=Image.new('RGB', (64, 64), '#050506'), rough=.06, emit=dawn(1050, 700, 17), estr=.6), (0, 0, pi))
    lathe([(.0095, 0), (.0095, .002), (.0085, .0028), (.0055, .0025), (.005, .0018), (0, .002)], (0, 0, 0), blk, n=48, axis='y'); place(PARTS[-1].obs[-1], Matrix.Translation((-.043, .021, .028)) @ Matrix.Rotation(pi, 4, 'Z')); [cyl(.0027, .002, (x, .0215, z), blk, axis='y', b=.0006, n=20) for x, z in ((-.036, .053), (-.047, .053), (-.036, .010), (-.049, .010))]
    [ring(.0048, .0007, al, (sx * .0665, .002, .058), 'x', 28, 6) for sx in (-1, 1)]
    part('lens', (.006, -.0195, .037)); c = (.006, -.0195, .037); L = lambda p, m, n=72: lathe(p, c, m, n=n, axis='y')
    L([(.0285, 0), (.0285, .0025), (.0278, .003), (.0275, .003)], al); L([(.0272, .002), (.0290, .0035), (.0300, .006), (.0300, .0125), (.0296, .013)], bar)
    def ribs(z0, z1, r, t=60): prism([((r + (.0007 if i % 4 in (1, 2) else 0)) * cos(2 * pi * i / (4 * t)), (r + (.0007 if i % 4 in (1, 2) else 0)) * sin(2 * pi * i / (4 * t))) for i in range(4 * t)], z1 - z0, (c[0], c[1] - (z0 + z1) / 2, c[2]), rub, axis='y', b=0, smooth=30)
    ribs(.0132, .030, .0302); L([(.0298, .030), (.0302, .0305), (.0302, .0385), (.0298, .039)], bar); L([(.0304, .0335), (.0306, .0338), (.0306, .0348), (.0304, .0351)], red); ribs(.0392, .0475, .0302); L([(.0300, .0475), (.0306, .049), (.0306, .056), (.0298, .0575), (.0290, .0575), (.0284, .056), (.0278, .052), (.0225, .0495), (.0222, .0488)], bar)
    im, d = picture(2048, 120, '#2a2c2f'); [d.text((90 + i * 215, 60), t, font=font(62, 'SemiBold'), fill='#eeefef', anchor='mm') for i, t in enumerate(('24', '28', '35', '50', '70'))]; mm = mat('focal', pic=im, rough=.4)
    grid(lambda u, v: (c[0] + .03035 * sin(2 * pi * (u - .25)), c[1] - (.0310 + .0022 * (1 - v)) - .0, c[2] + .03035 * cos(2 * pi * (u - .25))), 72, 1, mm, uv='unit')
    L([(.0224, .0488), (.0205, .0505), (.016, .0525), (.009, .0540), (0, .0545)], gl, 64)
    im, d = picture(1024, 1024, '#1c1d1f')
    for i, ch in enumerate('24-70mm  1:4   MACRO 0.38m   dia 58   '): a = 360 * i / 38; g = Image.new('L', (60, 80), 0); ImageDraw.Draw(g).text((30, 40), ch, font=font(42, 'Medium'), fill=255, anchor='mm'); g = g.rotate(-a, expand=True, resample=3); im.paste('#dfe0e0', (int(512 + 440 * sin(math.radians(a)) - g.width / 2), int(512 - 440 * cos(math.radians(a)) - g.height / 2)), g)
    grid(lambda u, v: (c[0] + (.0278 - .0052 * v) * sin(2 * pi * u), c[1] - .0522 + .0026 * v, c[2] + (.0278 - .0052 * v) * cos(2 * pi * u)), 72, 1, mat('name_ring', pic=im, rough=.4), uv='unit'); planar_uv(PARTS[-1].obs[-1], c[0], c[2], .0588)


def tripod():
    al = mat('leg', 'blast', '#3a3d41', .36, .9, .05); in_ = mat('inner_leg', 'blast', '#b4b7ba', .3, 1, .05); blk = mat('casting', 'plastic', '#1b1c1e', .42, 0, .05); rub = mat('foam', 'rubber', '#1a1a1b', .9, 0, .03); sv = mat('knob', 'gloss', '#b9bcc0', .22, 1, .05); H = 1.12
    part('head_block', (0, 0, H)); lathe([(0, H - .035), (.022, H - .035), (.036, H - .02), (.038, H - .005), (.034, H + .012), (.018, H + .018), (0, H + .018)], (0, 0, 0), blk, n=60)
    for i in range(3):
        a = 2 * pi * i / 3 - pi / 2; part(f'leg_{i + 1}', (.034 * cos(a), .034 * sin(a), H - .008)); d = Vector((cos(a) * sin(.38), sin(a) * sin(.38), -cos(.38))); s = Vector((.036 * cos(a), .036 * sin(a), H - .012)); P = lambda t: s + d * t; tot = (H - .012 - .012) / cos(.38)
        tube([P(.0), P(.42)], .0145, al, n=28); tube([P(.40), P(.80)], .0115, al, n=28); tube([P(.78), P(tot - .02)], .0088, in_, n=24); tube([P(.10), P(.32)], .0185, rub, n=28)
        for t, r in ((.41, .0175), (.79, .0145)): tube([P(t - .016), P(t + .016)], r, blk, n=28); side = Vector((-sin(a), cos(a), 0)); o = box((.010, .034, .016), (0, 0, 0), blk, b=.003, seg=3); q = d.cross(side); place(o, Matrix.Translation(P(t) + side * (r + .003)) @ Matrix((( side.x, d.x, q.x, 0), (side.y, d.y, q.y, 0), (side.z, d.z, q.z, 0), (0, 0, 0, 1))))
        tube([P(tot - .032), P(tot - .004)], lambda t: .0112 + .0035 * t, rub, n=24); o = box((.03, .036, .03), (0, 0, 0), blk, b=.005, seg=3); place(o, Matrix.Translation(P(.004)) @ Matrix.Rotation(a - pi / 2, 4, 'Z')); cyl(.0055, .044, (0, 0, 0), sv, axis='x', b=.001, n=20); place(PARTS[-1].obs[-1], Matrix.Translation(P(-.001)) @ Matrix.Rotation(a - pi / 2, 4, 'Z'))
    part('column', (0, 0, H)); cyl(.0125, .46, (0, 0, H - .10), al, n=36); lathe([(0, H - .345), (.0135, H - .345), (.0135, H - .325), (.0125, H - .32)], (0, 0, 0), blk, n=32); ring(.008, .0012, sv, (0, 0, H - .355), 'x', 28, 8); lathe([(.021, H + .018), (.0225, H + .021), (.0225, H + .042), (.018, H + .048), (.0125, H + .048)], (0, 0, 0), blk, n=20)
    part('ball_head', (0, 0, H + .15)); z = H + .13; lathe([(0, z), (.0245, z), (.0255, z + .003), (.0255, z + .012), (.0235, z + .014), (.0235, z + .046), (.0205, z + .054), (.0165, z + .057)], (0, 0, 0), blk, n=56); lathe([(.0175 * cos(t), z + .052 + .0175 * sin(t)) for t in np.linspace(.1, 1.15, 10)], (0, 0, 0), sv, n=48); cyl(.0078, .014, (0, 0, z + .073), sv, n=28)
    prism(rr(.052, .058, .006, 5), .010, (0, 0, z + .084), blk, b=.002); box((.040, .054, .009), (0, 0, z + .0935), al, b=.0015); prism(rr(.038, .05, .004, 4), .002, (0, 0, z + .0985), rub, b=.0005); cyl(.0032, .010, (0, 0, z + .103), sv, b=.0008, n=20)
    def knob(p, r, ax): 
        k = [((r + (.0009 if i % 2 else 0)) * cos(pi * i / 16), (r + (.0009 if i % 2 else 0)) * sin(pi * i / 16)) for i in range(32)]; prism(k, .016, p, blk, axis=ax, b=.0012, smooth=25)
    cyl(.005, .03, (.032, 0, z + .032), sv, axis='x', n=20); knob((.050, 0, z + .032), .0125, 'x'); cyl(.004, .02, (0, -.03, z + .010), sv, axis='y', n=20); knob((0, -.044, z + .010), .0085, 'y'); cyl(.0035, .02, (-.032, 0, z + .085), sv, axis='x', n=20); knob((-.045, 0, z + .085), .0085, 'x'); cyl(.004, .03, (0, -.028, H + .032), sv, axis='y', n=20); knob((0, -.046, H + .032), .010, 'y')


MODELS = {
    'smartphone-on-stand': (smartphone, 'Smartphone on a walnut stand', ['phone', 'smartphone', 'mobile', 'stand']),
    'office-desk-phone': (desk_phone, 'Office desk phone', ['phone', 'telephone', 'office', 'handset']),
    'mirrorless-camera': (mirrorless, 'Mirrorless camera with zoom lens', ['camera', 'photography', 'lens', 'digital']),
    'camera-tripod': (tripod, 'Camera tripod with ball head', ['tripod', 'photography', 'camera', 'stand']),
}
