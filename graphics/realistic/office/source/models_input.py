from kit import *


KEYS = [
    [('esc', 1), None, ('F1', 1), ('F2', 1), ('F3', 1), ('F4', 1), .5, ('F5', 1), ('F6', 1), ('F7', 1), ('F8', 1), .5, ('F9', 1), ('F10', 1), ('F11', 1), ('F12', 1)],
    [('`', 1), ('1', 1), ('2', 1), ('3', 1), ('4', 1), ('5', 1), ('6', 1), ('7', 1), ('8', 1), ('9', 1), ('0', 1), ('-', 1), ('=', 1), ('backspace', 2)],
    [('tab', 1.5), *[(c, 1) for c in 'QWERTYUIOP'], ('[', 1), (']', 1), ('\\', 1.5)],
    [('caps', 1.75), *[(c, 1) for c in 'ASDFGHJKL'], (';', 1), ("'", 1), ('enter', 2.25)],
    [('shift', 2.25), *[(c, 1) for c in 'ZXCVBNM'], (',', 1), ('.', 1), ('/', 1), ('shift', 2.75)],
    [('ctrl', 1.25), ('opt', 1.25), ('alt', 1.25), ('', 6.25), ('alt', 1.25), ('fn', 1.25), ('menu', 1.25), ('ctrl', 1.25)]]


def cap(x, y, z, w, d, h, m, tilt, topuv, taper=.0058, dish=.0009, r=.0016):
    """Sculpted keycap: tapered sides, dished top; the top shows its cell of the legend sheet."""
    n = 6; bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); u0, v0, u1, v1 = topuv
    tw, td = w - taper, d - taper * .9
    prof = [(w, d, 0, .0011), (w - .0004, d - .0004, h * .25, .0012), (tw + .0009, td + .0009, h - .0008, .0018), (tw + .0002, td + .0002, h - .0002, .0018), (tw - .0008, td - .0008, h, r)]
    rings = []
    for a, b, zz, r in prof:
        o = taper * .138 * zz / h
        rings.append([bm.verts.new((px, py + o, zz + (py * tilt if zz > h * .5 else 0))) for px, py in rr(a, b, r, 4)])
    N = len(rings[0])
    uv = lambda c: (u0 + (u1 - u0) * (c.x / w + .5), v0 + (v1 - v0) * (c.y / d + .5))
    F = []
    for A, B in zip(rings, rings[1:]):
        F += [bm.faces.new((A[j], A[(j + 1) % N], B[(j + 1) % N], B[j])) for j in range(N)]
    prev = rings[-1]
    for k in (.75, .5, .25):
        cur = [bm.verts.new((v.co.x * k, v.co.y * k, h - dish * (1 - k * k) + v.co.y * k * tilt)) for v in rings[-1]]
        F += [bm.faces.new((prev[j], prev[(j + 1) % N], cur[(j + 1) % N], cur[j])) for j in range(N)]; prev = cur
    c = bm.verts.new((0, 0, h - dish)); F += [bm.faces.new((prev[j], prev[(j + 1) % N], c)) for j in range(N)]
    for f in F:
        for l in f.loops: l[uvl].uv = uv(l.vert.co)
    return add(bm_mesh(bm), m, (x, y, z), uv=None, smooth=50)


def mech_keyboard():
    U = .01905; S = 120  # legend pixels per key unit
    sheet = Image.new('RGB', (S * 16, S * 6), '#2b2d31'); dr = ImageDraw.Draw(sheet)
    al = mat('case', 'blast', '#b9bbbe', .34, 1, .05); dark = mat('plate', 'blast', '#15161a', .5, 1, .05)
    rub = mat('foot', 'rubber', '#141414', .8, 0, .05)
    W, D = 16 * U + .012, 6.25 * U + .012
    caps = []
    for r, row in enumerate(KEYS):
        x = 0
        for k in row:
            if k is None: x += 1; continue
            if isinstance(k, float): x += k; continue
            t, w = k; mod = len(t) > 1 and not t.startswith('F') or t == ''
            col = '#c4562f' if t in ('esc', 'enter') else '#3a3d42' if mod and t != '' else '#e4e1da'
            ink = '#f3efe8' if col != '#e4e1da' else '#33353a'
            px, py = x * S, r * S
            dr.rectangle([px, py, px + w * S, py + S], fill=col)
            f = font(34 if len(t) == 1 else 20 if t.startswith('F') else 17, 'Medium')
            dr.text((px + S * .27, py + S * .2), t, font=f, fill=ink)
            caps.append((x, r, w)); x += w
    # right column
    for r, t in enumerate(['del', 'home', 'pgup', 'pgdn', 'up', 'end']):
        px, py = 15 * S, r * S
        dr.rectangle([px, py, px + S, py + S], fill='#3a3d42'); dr.text((px + S * .27, py + S * .2), t, font=font(17), fill='#f3efe8'); caps.append((15, r, 1))
    km = mat('keycaps', pic=sheet, rough=.52)
    # wedge case as a side profile extruded across
    tilt = math.radians(5)
    part('case')
    fr = prism(rr(W, D, .006, 8), .019, (0, 0, .0095), al, b=.0022, seg=4,
               holes=[rr(W - .009, D - .009, .003, 4)])
    box((W - .008, D - .008, .004), (0, 0, .008), dark, b=0)
    box((W - .02, D - .02, .003), (0, 0, .0016), dark, b=.001)
    top = D / 2 - .006
    part('keys')
    H = [.0112, .0112, .0100, .0092, .0092, .0096]; T = [.10, .10, .04, -.02, -.08, -.10]
    for x, r, w in caps:
        yy = top - (r + .5) * U - (.25 * U if r else 0); xx = -8 * U + (x + w / 2) * U
        j = rng.uniform(-.00012, .00012)
        cap(xx + j, yy + j, .0135 + rng.uniform(-.0001, .0001), w * U - .0009, U - .0009, H[r], km, T[r],
            (x / 16, 1 - (r + 1) / 6, (x + w) / 16, 1 - r / 6))
        cyl(.0022, .006, (xx, yy, .0125), dark, n=10)
    part('feet')
    for sx in (-1, 1):
        for sy in (-1, 1): cyl(.007, .003, (sx * (W / 2 - .02), sy * (D / 2 - .015), -.0002), rub, n=24)
    for p in PARTS:                       # typing angle
        for o in p.obs: place(o, Matrix.Rotation(tilt, 4, 'X'))
    box((.1, .012, .009), (0, D / 2 - .016, -.0005), rub, b=.002)
    # coiled cable plug
    part('cable')
    usb = mat('usb', 'blast', '#1b1c1e', .45, 0, .03)
    pts = smoothpath([(-.10, D / 2 - .004, .018), (-.10, D / 2 + .03, .016), (-.09, D / 2 + .06, .004), (-.03, D / 2 + .075, .0022), (.05, D / 2 + .06, .0022), (.11, D / 2 + .085, .0022)], 12)
    tube(pts, .0021, mat('cable', 'cloth', '#3c3f45', .8, 0, .012), n=10)
    box((.012, .02, .0075), (-.10, D / 2 + .008, .0175), usb, b=.002, seg=3)
    box((.02, .012, .0065), (.118, D / 2 + .088, .0033), usb, b=.002, seg=3)
    box((.009, .012, .0026), (.129, D / 2 + .09, .0033), al, b=.001)


def task_chair():
    blk = mat('nylon', 'plastic', '#1a1b1d', .5, 0, .06); chrome = mat('gas', 'gloss', '#c9ccd0', .14, 1, .1)
    al = mat('alloy', 'blast', '#aeb1b5', .3, 1, .06); pu = mat('armpad', 'rubber', '#202123', .62, 0, .06)
    fab = mat('seat', 'poly_wool_herringbone', '#33373e', .95, 0, .22, n=2.2, tint=.6, sheen=.08); msh = mat('mesh', 'mesh', '#3a3d42', .6, 0, .03)
    rub = mat('tyre', 'rubber', '#26272a', .7, 0, .04)
    part('base')
    lathe([(0, .085), (.034, .085), (.038, .09), (.04, .13), (.034, .142), (0, .142)], (0, 0, 0), al)
    cas = []
    for i in range(5):
        a = 2 * pi * i / 5 + .25; c, s = cos(a), sin(a); R = .315
        arch = lambda t: (c * (.02 + (R - .02) * t), s * (.02 + (R - .02) * t), .118 - .034 * t ** 1.6)
        pts = [arch(t / 14) for t in range(15)]
        tube(pts, lambda t: .023 - .008 * t, al, sec=[(x * 1.25, y) for x, y in rr(1.7, 1.7, .55, 4)], up=(0, 0, 1), smooth=50)
        cyl(.02, .022, (c * R, s * R, .083), al, b=.004, n=24)
        cas.append((c * R, s * R, a + rng.uniform(-2.5, 2.5)))
    for i, (x, y, a) in enumerate(cas):
        part(f'caster_{i + 1}', (x, y, .08)); M = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(a, 4, 'Z')
        o = [cyl(.0055, .03, (0, 0, .066), chrome, n=16)]
        for sx in (-1, 1):
            o.append(cyl(.0275, .017, (sx * .0135, -.018, .0285), blk, axis='x', b=.004, n=40))
            o.append(cyl(.0285, .012, (sx * .0135, -.018, .0285), rub, axis='x', b=.003, n=40))
            o.append(cyl(.012, .0185, (sx * .0135, -.018, .0285), blk, axis='x', b=.002, n=24))
        hood = [(-.018 + .0335 * cos(t), .0285 + .0335 * sin(t)) for t in [math.radians(-12 + 204 * k / 20) for k in range(21)]]
        inner = [(-.018 + .0302 * cos(t), .0285 + .0302 * sin(t)) for t in [math.radians(192 - 204 * k / 20) for k in range(21)]]
        o.append(prism(hood + inner, .034, (0, 0, 0), blk, axis='x', b=.0008))
        o.append(cyl(.011, .03, (0, 0, .057), blk, b=.003, n=20))
        for q in o: place(q, M)
    part('column', (0, 0, .13))
    lathe([(0, .13), (.0255, .13), (.0255, .235), (.024, .238), (.0142, .238), (.0142, .42), (0, .42)], (0, 0, 0), chrome)
    lathe([(.0262, .14), (.0275, .142), (.0275, .23), (.0262, .236)], (0, 0, 0), blk)
    part('seat', (0, 0, .42))
    box((.15, .21, .042), (0, .01, .428), blk, b=.012, seg=4); box((.2, .25, .008), (0, .0, .452), al, b=.002)
    for sx in (-1, 1): tube(fillet([(sx * .06, -.02, .43), (sx * .2, -.03, .43), (sx * .235, -.035, .428)], .02), .0045, chrome, n=12)
    tube([(.225, -.035, .4285), (.285, -.045, .425)], lambda t: .0075 + .003 * t, blk, sec=[(x, y * .55) for x, y in rr(2, 2, .8, 5)])
    tube([(-.225, -.035, .4285), (-.285, -.045, .425)], lambda t: .0075 + .003 * t, blk, sec=[(x, y * .55) for x, y in rr(2, 2, .8, 5)])
    fall = lambda c: Vector((c.x * (1 - .05 * (c.y > 0) * (c.y / .24) ** 2), c.y, c.z - .055 * max(0, (-c.y - .13) / .12) ** 2 + .02 * (abs(c.x) / .25) ** 3 - .006))
    cushion(.50, .48, .075, (0, -.01, .497), fab, puff=.30, wrinkle=.0035, shape=fall, dimple=[(-.09, .05, .1, .006), (.09, .05, .1, .006)])
    pan = [(x * .47, y * .45) for x, y in rr(1, 1, .18, 8)]
    prism(pan, .016, (0, -.005, .463), blk, b=.006, seg=3)
    part('back', (0, .2, .45))
    # back frame: closed loop on a curved surface, mesh stretched inside
    def bk(u, v):   # u -1..1, v 0..1
        w = .215 + .03 * sin(pi * min(v * 1.1, 1)) - .035 * v ** 3; x = u * w
        z = .56 + .56 * v; y = .235 + .05 * sin(pi * (v * 1.15 + .05)) * -1 + .10 * v ** 2 - .055 * (abs(u) ** 2) + .035
        return Vector((x, y, z))
    loop = []; K = 26
    for i in range(80):
        a = 2 * pi * i / 80; e = 6; c, s = cos(a), sin(a); k = 1 / (abs(c) ** e + abs(s) ** e) ** (1 / e); loop.append(bk(c * k, .5 + .5 * s * k))
    tube(loop, .0135, blk, sec=[(x * .62, y) for x, y in rr(2, 2, .7, 4)], closed=True, up=(0, 1, 0), smooth=50)
    def msurf(u, v):
        x, y = (u * 2 - 1), (v * 2 - 1); e = 6; m_ = max(abs(x), abs(y)); 
        k = 1 if m_ == 0 else m_ / (abs(x) ** e + abs(y) ** e) ** (1 / e); p = bk(x * k * .985, .5 + .5 * y * k * .985)
        p.y += .018 * (1 - x * x) * (1 - y * y); return p
    grid(msurf, 40, 48, msh, smooth=0)
    # lumbar pad and spine
    grid(lambda u, v: bk((u * 2 - 1) * .82, .18 + .13 * v) + Vector((0, .024 - .010 * (abs(u * 2 - 1) ** 4), 0)), 24, 6, blk, thick=.005)
    sp = smoothpath([(0, .10, .437), (0, .22, .437), (0, .305, .50), (0, .318, .62), (0, .29, .78), (0, .305, .90)], 8)
    tube(sp, lambda t: .03 - .012 * t, al, sec=[(x * 1.1, y * .42) for x, y in rr(2, 2, .6, 5)], up=(0, 0, 1), smooth=50)
    for sx in (-1, 1):
        tube(smoothpath([(0, .296, .80), (sx * .09, .292, .87), (sx * .19, .262, .93)], 8), lambda t: .016 - .005 * t, al, sec=[(x, y * .5) for x, y in rr(2, 2, .6, 5)], smooth=50)
        tube(smoothpath([(0, .312, .60), (sx * .1, .29, .63), (sx * .2, .25, .655)], 8), lambda t: .016 - .005 * t, al, sec=[(x, y * .5) for x, y in rr(2, 2, .6, 5)], smooth=50)
    for sx, nme in ((-1, 'arm_left'), (1, 'arm_right')):
        part(nme, (sx * .27, .04, .45))
        tube(fillet([(sx * .10, .04, .452), (sx * .285, .04, .452), (sx * .298, .045, .53)], .05, 8), .017, blk, sec=[(x * 1.5, y * .7) for x, y in rr(2, 2, .6, 4)], up=(0, 0, 1), smooth=50)
        prism(rr(.03, .052, .012, 5), .10, (sx * .298, .045, .56), blk, b=.002)
        prism(rr(.022, .042, .009, 5), .09, (sx * .298, .045, .635), al, b=.001)
        box((.008, .014, .02), (sx * .3145, .045, .59), blk, b=.003)
        prism(rr(.06, .12, .02, 5), .010, (sx * .298, .03, .683), blk, b=.002)
        cushion(.092, .255, .028, (sx * .298, .015, .70), pu, puff=.25, n=14, wrinkle=0)


def film_camera():
    lea = mat('leatherette', 'leather_white', '#19191a', .5, 0, .055, n=3, tint=1); ch = mat('satin_chrome', 'blast', '#c3c2bd', .27, 1, .03)
    blk = mat('black_enamel', 'gloss', '#101012', .28, 0, .05, coat=.4); rub = mat('grip', 'rubber', '#18181a', .7, 0, .04)
    br = mat('polished', 'gloss', '#d2d1cc', .12, 1, .05); gl = mat('coated_glass', 'gloss', '#0b0b16', .04, 0, .05, coat=1)
    red = mat('red', 'gloss', '#a5211c', .35, 0, .05)
    part('body'); W, H, D = .138, .078, .032
    bod = rr(W, D, .0145, 12)
    prism(bod, .046, (0, 0, .034), lea, b=0)
    prism([(x * 1.012, y * 1.03) for x, y in bod], .0115, (0, 0, .00575), ch, b=.0012, seg=3)
    prism([(x * 1.012, y * 1.03) for x, y in bod], .021, (0, 0, .0675), ch, b=.0016, seg=4)
    # stepped top housing with windows
    prism(rr(.096, .0315, .004, 5), .008, (-.008, 0, .0815), ch, b=.0014, seg=4)
    fy = -.0165
    for x, w, h, m in ((-.040, .017, .0105, gl), (.004, .0095, .0065, gl), (-.016, .016, .009, mat('frost', 'plastic', '#b8b9b2', .5, 0, .01))):
        prism(rr(w + .003, h + .003, .0014, 4), .0016, (x, fy - .0002, .0735), blk, axis='y', b=.0004)
        prism(rr(w, h, .001, 4), .0006, (x, fy - .0011, .0735), m, axis='y', b=.0002)
    # engraved scale labels
    def label(txt, w, h, size, ink='#1b1b1b', bg='#c3c2bd'):
        im = Image.new('RGB', (int(w * 20000), int(h * 20000)), bg); d = ImageDraw.Draw(im); d.text((im.width / 2, im.height / 2), txt, font=font(size, 'SemiBold'), fill=ink, anchor='mm'); return im
    # lens
    part('lens', (.012, -.0165, .036)); cx, cz = .012, .036
    A = lambda prof, m, n=72, **k: lathe([(r, z) for r, z in prof], (cx, -.0162, cz), m, n=n, axis='y', **k)
    # with axis y, height maps to -y after orient; profile grows outwards
    A([(.0285, 0), (.0285, .0028), (.0278, .0034), (.0262, .0034), (.0262, .010), (.0255, .0106), (.0, .0106)], ch)
    def knurl(r, z0, z1, m, teeth, dp):
        pts = []
        for i in range(teeth):
            for f, q in ((0, 0), (.18, 1), (.5, 1), (.68, 0)):
                a = 2 * pi * (i + f) / teeth; pts.append(((r + dp * q) * cos(a), (r + dp * q) * sin(a)))
        prism(pts, z1 - z0, (cx, -.0162 - (z0 + z1) / 2, cz), m, axis='y', b=0, smooth=30)
    knurl(.0262, .0108, .0165, blk, 72, .0007)
    ring = Image.new('RGB', (2048, 100), '#141416'); d = ImageDraw.Draw(ring)
    for i, t in enumerate(['16', '11', '8', '5.6', '4', '2.8', '2'] * 2): 
        d.text((80 + i * 146, 50), t, font=font(54, 'SemiBold'), fill='#eceae4' if i % 7 else '#d86a2a', anchor='mm'); d.line([(80 + i * 146, 84), (80 + i * 146, 99)], fill='#eceae4', width=5)
    rm = mat('scale', pic=ring, rough=.35)
    def band(r0, r1, z0, z1, m):
        grid(lambda u, v: (cx + (r0 + (r1 - r0) * v) * sin(-2 * pi * u + pi), -.0162 - (z0 + (z1 - z0) * v), cz + (r0 + (r1 - r0) * v) * -cos(-2 * pi * u + pi)), 96, 1, m, uv='unit')
    band(.0258, .0252, .0165, .0218, rm)
    A([(.0258, .0165), (.0, .0165)], blk); A([(.0, .0218), (.0252, .0218)], blk)
    knurl(.0245, .0218, .029, blk, 60, .0010)
    A([(.0236, .029), (.0236, .0335), (.0231, .0341), (.0221, .0341), (.0217, .0335), (.0215, .0318), (.0160, .0285), (.0158, .0280)], blk)
    name = Image.new('RGB', (1024, 1024), '#121214'); d = ImageDraw.Draw(name)
    t = 'COATED OPTICS   50mm  1:2   No. 204816   '
    for i, c in enumerate(t):
        a = 360 * i / len(t); g = Image.new('L', (70, 90), 0); ImageDraw.Draw(g).text((35, 45), c, font=font(50, 'Medium'), fill=255, anchor='mm')
        g = g.rotate(-a, expand=True, resample=3); r = 395; x, y = 512 + r * sin(math.radians(a)), 512 - r * cos(math.radians(a)); name.paste('#e6e4de', (int(x - g.width / 2), int(y - g.height / 2)), g)
    nm = mat('nameplate', pic=name, rough=.4)
    grid(lambda u, v: (cx + (.0215 - .0056 * v) * sin(2 * pi * u), -.0162 - .0320 + .0034 * v, cz + (.0215 - .0056 * v) * cos(2 * pi * u)), 96, 1, nm, uv='unit')
    me = PARTS[-1].obs[-1].data
    for l in me.loops:
        c = me.vertices[l.vertex_index].co; me.uv_layers[0].data[l.index].uv = (.5 + (c.x - cx) / .043 * .93, .5 + (c.z - cz) / .043 * .93)
    A([(.0159, .0282), (.0145, .0295), (.0120, .0308), (.008, .0319), (.004, .0325), (0, .0327)], gl, n=64)
    A([(.0160, .0278), (.0162, .0288), (.0157, .0291), (.0154, .0284)], br)
    part('body2'); PARTS.pop(); PARTS.append(PARTS.pop(0)); PARTS[-1].name = 'body'
    # top controls
    def dial(x, y, z, r, h, teeth=40, m=ch):
        pts = []
        for i in range(teeth):
            for f, q in ((0, 0), (.25, 1), (.5, 1), (.75, 0)): a = 2 * pi * (i + f) / teeth; pts.append(((r - .0004 + .0004 * q) * cos(a), (r - .0004 + .0004 * q) * sin(a)))
        prism(pts, h, (x, y, z + h / 2), m, b=.0002, seg=1); cyl(r - .0012, .0006, (x, y, z + h + .0002), m, b=.0002)
    dial(.052, .001, .078, .0088, .0065)
    sp = Image.new('RGB', (512, 512), '#c3c2bd'); d = ImageDraw.Draw(sp)
    for i, t in enumerate(['B', '1', '2', '4', '8', '15', '30', '60', '125', '250', '500', '1k']):
        a = 2 * pi * i / 12; g = Image.new('L', (110, 60), 0); ImageDraw.Draw(g).text((55, 30), t, font=font(44, 'SemiBold'), fill=255, anchor='mm'); g = g.rotate(-math.degrees(a), expand=True, resample=3)
        sp.paste('#a5211c' if t == '60' else '#1b1b1b', (int(256 + 200 * sin(a) - g.width / 2), int(256 - 200 * cos(a) - g.height / 2)), g)
    decal(.0148, .0148, (.052, .001, .0852), mat('speeds', pic=sp, rough=.3, metal=.8), FLAT, poly=[(.0074 * cos(2 * pi * i / 40), .0074 * sin(2 * pi * i / 40)) for i in range(40)])
    lathe([(.0055, .078), (.0055, .0805), (.0050, .081), (.0032, .081), (.0032, .084), (.0028, .0846), (.0010, .0843), (0, .0843)], (.034 + .0025, -.004, .0), br, n=32)
    dial(-.0585, 0, .078, .0085, .0052, 36); tube([(-.0585, 0, .0842), (-.0505, .0005, .0846)], .0011, ch, n=10); cyl(.0024, .0032, (-.0505, .0005, .0852), blk, n=20, b=.0006)
    # advance lever
    tube(smoothpath([(.052, .001, .0765), (.060, .012, .0785), (.071, .0165, .0785)], 6), .0022, ch, sec=[(x * .6, y) for x, y in rr(2, 2, .5, 3)], up=(0, 0, 1))
    # hot shoe
    box((.021, .019, .0008), (-.004, .002, .0861), br, b=.0003)
    for sx in (-1, 1): box((.0009, .019, .0026), (-.004 + sx * .0102, .002, .0872), br, b=.0003); box((.003, .019, .0008), (-.004 + sx * .0087, .002, .0883), br, b=.0003)
    # front lever, self-timer, strap lugs
    cyl(.0052, .0035, (.047, -.0175, .046), ch, axis='y', b=.0008); box((.0065, .0024, .017), (.047, -.0197, .0385), ch, b=.0011, seg=3); cyl(.0012, .0005, (.047, -.0212, .034), red, axis='y', b=.0001)
    for sx in (-1, 1):
        cyl(.0035, .003, (sx * .0705, 0, .064), br, axis='x', b=.0006, n=24)
        tube([(sx * (.0733), .0048 * cos(2 * pi * i / 28), .0615 + .0048 * sin(2 * pi * i / 28)) for i in range(28)], .0006, br, closed=True, n=8)
    # back: door seam, eyepiece, frame counter
    prism(rr(.112, .043, .003, 5), .0012, (0, .0163, .034), lea, axis='y', b=.0005)
    prism(rr(.013, .009, .003, 5), .003, (-.040, .0175, .0745), blk, axis='y', b=.0008); prism(rr(.008, .005, .0015, 5), .0006, (-.040, .0191, .0745), gl, axis='y', b=.0001)
    for x, y in ((-.045, -.0168), (.026, -.0168), (.062, -.0165)): screw((x if x != -.045 else -.0525, y, .0735), .0014, br, 'y')
    cyl(.0045, .001, (0, 0, .0001), br, n=24)


MODELS = {
    'mechanical-keyboard': (mech_keyboard, 'Mechanical keyboard', ['keyboard', 'computer', 'desk', 'typing']),
    'mesh-task-chair': (task_chair, 'Mesh-back task chair', ['chair', 'office chair', 'swivel', 'seat']),
    'rangefinder-film-camera': (film_camera, 'Rangefinder film camera', ['camera', 'photography', 'film', 'vintage']),
}
