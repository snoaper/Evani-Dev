"""Ovens, cookers, hobs, hoods and microwaves."""
import math
from PIL import ImageDraw
from kit import *
import art
from art import canvas, font
INK = (30, 30, 32, 255); PALE = (226, 228, 230, 255); ICE = (214, 236, 255, 255); RED = (255, 70, 40, 255)


def oven_icons(px, n, col=INK):
    """A function dial: small heating symbols round a knob."""
    im = art.dial(px, n, 0, 360-360/n, col, r=.34); d = ImageDraw.Draw(im); c = px/2; q = px/512
    for i in range(n):
        t = math.radians(360/n*i); x, y = c+math.sin(t)*212*q, c-math.cos(t)*212*q; s = 17*q; w = max(2, int(3*q))
        if i == 0: d.ellipse((x-9*q, y-9*q, x+9*q, y+9*q), outline=col, width=w); continue
        d.rounded_rectangle((x-s, y-s, x+s, y+s), 4*q, outline=col, width=w)
        if i in (1, 2, 5): d.line((x-10*q, y-9*q, x+10*q, y-9*q), fill=col, width=w)
        if i in (1, 3, 5): d.line((x-10*q, y+9*q, x+10*q, y+9*q), fill=col, width=w)
        if i in (4, 5, 6): d.line((x-7*q, y-5*q, x+7*q, y+5*q), fill=col, width=w); d.line((x+7*q, y-5*q, x-7*q, y+5*q), fill=col, width=w)
        if i >= 7: d.line([(x-10*q, y-2*q), (x-5*q, y-7*q), (x, y-2*q), (x+5*q, y-7*q), (x+10*q, y-2*q)], fill=col, width=w)
    return im


def clock(x, z, y, w=170, h=52, s='12:45', legends=('MODE', '-', '+'), col=ICE):
    ext(rr(w, h, 3, 4, x, z), y-.6, y+6, 'black-glass', axis='y', b=.4)
    im, d = canvas(w*5, h*5)
    dh = h*5*.38
    wd = art.seven(ImageDraw.Draw(canvas(4, 4)[0]), 0, 0, s, dh, col)
    art.seven(d, (w*5-wd)/2, h*5*(.22 if legends else .31), s, dh, col)
    for i, t in enumerate(legends): d.text((w*5*(i+1)/(len(legends)+1), h*5*.82), t, font=font(int(h*.5), True), fill=PALE, anchor='mm')
    decal(im, (x, y-.6, z), w, h, glow=2.2)


def cavity(cx, z0, z1, depth=452, shelves=(100,), tray=44, x=0, element=True, tag=''):
    """An enamelled oven interior with runners, fan, lamp, grill, shelves and a tray."""
    w = 2*cx; h = z1-z0; zc = (z0+z1)/2
    recess(x-cx, x+cx, z0, z1, 1, depth, 'oven-enamel', 16, 14)
    n = max(2, int((h-70)//54))
    for s in (-1, 1):
        for i in range(n):
            z = z0+42+i*54
            for dz in (0, 13): tube([(x+s*(cx-1), 24, z+dz), (x+s*(cx-9), 30, z+dz), (x+s*(cx-9), depth-32, z+dz), (x+s*(cx-1), depth-24, z+dz)], 2.6, 'chrome', bend=5, n=6, nb=2)
        for y in (60, depth-62): tube([(x+s*(cx-5), y, z0+30), (x+s*(cx-5), y, z0+42+n*54-32)], 2.6, 'chrome', n=8)
    fr = min(104, h*.31)
    lathe([(0, depth-10), (fr, depth-10), ((fr+8, depth-6), 2), (fr+8, depth)], 'oven-enamel', at=(x, 0, zc), axis='y', n=56)
    for q, k in ((.33, 10), (.62, 18)):
        for i in range(k):
            a = 2*math.pi*i/k; R = fr*q
            move(ext(rr(2*math.pi*R/k*.62, 5, 2.4, 3), depth-10.6, depth-10.1, 'black-gap', axis='y', b=0), (x+R*math.cos(a), 0, zc+R*math.sin(a)), rot=('Y', 90-math.degrees(a)))
    lathe([(0, depth-14), ((24, depth-14), 6), (29, depth-2)], 'lamp', at=(x-cx+62, 0, z1-46), axis='y', n=32, r=1)
    if element:
        p = []; k = 6
        for i in range(k):
            q = x-cx+46+(w-92)*i/(k-1); a, b = (70, depth-70) if i % 2 == 0 else (depth-70, 70)
            p += [(q, a, z1-13), (q, b, z1-13)]
        tube(p, 3.4, 'cast-iron', bend=20, n=8, nb=4)
    for i, dz in enumerate(shelves):
        with node(f'shelf{tag}{i+1 if len(shelves) > 1 else ""}', (x, 0, z0+dz)): rack(x-cx+10, x+cx-10, 28, depth-34, z0+dz+3)
    if tray:
        with node('tray'+tag, (x, 0, z0+tray)):
            zt = z0+tray+8; cy = (28+depth-34)/2; W = w-28; D = depth-76
            loft([[(a, b, z) for a, b in rr(W-a_, D-a_, r, 6, x, cy)] for a_, r, z in ((46, 18, zt-28), (34, 22, zt-26), (16, 26, zt-2), (2, 30, zt), (0, 31, zt-1), (18, 26, zt-4), (36, 21, zt-25), (50, 17, zt-26.5))], 'black-enamel', smooth=50)


def oven_door(w, z0, z1, win, mat='black-glass', trim='steel', name='door', x=0, hz=None, hr=8.5, slab=True):
    """Drop-down glass door; win = (width, height, centre z)."""
    with node(name, (x, 8, z0)):
        ww, wh, wz = win; top = 18 if trim else 0
        frame(w, z1-z0-top, 2, ww, wh, 14, -21, -15.5, mat, x, (z0+z1-top)/2, x, wz, b=.8, seg=3)
        ext(rr(ww, wh, 14, 8, x, wz), -20.9, -16, 'oven-glass', axis='y', b=0)
        frame(w-10, z1-z0-8, 4, ww+14, wh+14, 16, -15.4, -5, 'steel-dark', x, (z0+z1)/2, x, wz)
        ext(rr(min(ww+64, w-24), min(wh+62, z1-z0-20), 10, 6, x, wz), -8.6, -4.6, 'oven-glass', axis='y', b=.5)
        if trim: box(x-w/2, x+w/2, -23, -15, z1-18, z1, trim, .8, 2, grain='x')
        hz = hz or z1-34
        for s in (-1, 1): ext(rr(15, 15, 3, 5, x+s*(w/2-75), hz), -58, -20, trim or 'steel', axis='y', b=1)
        lathe([(0, x-w/2+35), ((hr, x-w/2+35), 1), ((hr, x+w/2-35), 1), (0, x+w/2-35)], trim or 'steel', at=(0, -58, hz), axis='x', n=40)


def seal(cx, z0, z1, x=0):
    """The rubber seal around an oven mouth."""
    frame(2*cx+20, z1-z0+20, 24, 2*cx+3, z1-z0+3, 17, -4, 1, 'rubber', x, (z0+z1)/2, b=1.5).sub = 260


def single_oven():
    W, H, D = 595, 595, 548; cx, z0, z1 = 236, 88, 420
    frame(W, H-4, 1.5, 2*cx, z1-z0, 16, 0, 22, 'black-steel', 0, H/2, 0, (z0+z1)/2, b=.6)
    cut(box(-280, 280, 20, D, 8, H-10, 'zinc', 1.2), ext(rr(2*cx+6, z1-z0+6, 18, 6, 0, (z0+z1)/2), 0, 470, 'black-gap', axis='y', b=0))
    cavity(cx, z0, z1); seal(cx, z0, z1)
    pz0, pz1 = 484, H-1; zc = (pz0+pz1)/2
    box(-W/2, W/2, -21, 21, pz0, pz1, 'steel', 1.2, 3, grain='x')
    decal(oven_icons(512, 9), (-215, -21, zc), 92, 92)
    decal(art.dial(512, 11, 0, 300, INK, ['0', '50', '75', '100', '125', '150', '175', '200', '225', '250', 'MAX'], r=.34, fs=.05), (215, -21, zc), 92, 92)
    for x, n in ((-215, 'knob-function'), (215, 'knob-heat')):
        with node(n, (x, -21, zc)): knob(x, zc, -21)
    clock(0, zc, -21)
    oven_door(W, 26, 480, (410, 268, 244))
    box(-W/2, W/2, -8, 12, 1, 23, 'black-steel', 1, 2, grain='x')
    for i in range(30): box(-268+i*18, -256+i*18, -8.4, -7.6, 8, 16, 'black-gap', 0)
    for s in (-1, 1):
        for z in (150, 380): screw((s*284, 0, z), 3.6)
    box(-W/2, W/2, -8, 12, 0, 1.2, 'black-steel', 0)


def double_oven():
    W, H, D = 594, 888, 548; cx = 236
    cut(box(-280, 280, 20, D, 8, H-10, 'zinc', 1.2), ext(rr(2*cx+6, 318, 18, 6, 0, 235), 0, 470, 'black-gap', axis='y', b=0), ext(rr(2*cx+6, 196, 18, 6, 0, 630), 0, 470, 'black-gap', axis='y', b=0))
    f = frame(W, H-1, 1.5, 2*cx, 312, 16, 0, 22, 'black-steel', 0, H/2, 0, 235, b=.6)
    cut(f, ext(rr(2*cx, 190, 16, 6, 0, 630), -5, 40, 'black-gap', axis='y', b=0))
    cavity(cx, 79, 391, tag='-lower'); seal(cx, 79, 391)
    cavity(cx, 535, 725, shelves=(52,), tray=0, tag='-upper'); seal(cx, 535, 725)
    zc = 834
    box(-W/2, W/2, -21, 21, 782, H, 'black-glass', 1.2, 3)
    for x, im, n in ((-232, oven_icons(512, 9, PALE), 'knob-top-function'), (-142, art.dial(512, 9, 0, 288, PALE, ['0', '60', '90', '120', '150', '180', '210', '240', 'MAX'], r=.34, fs=.05), 'knob-top-heat'),
                     (142, oven_icons(512, 9, PALE), 'knob-main-function'), (232, art.dial(512, 9, 0, 288, PALE, ['0', '60', '90', '120', '150', '180', '210', '240', 'MAX'], r=.34, fs=.05), 'knob-main-heat')):
        decal(im, (x, -21, zc), 84, 84)
        with node(n, (x, -21, zc)): knob(x, zc, -21, 18, 21)
    clock(0, zc, -21, 150, 50, '18:30')
    oven_door(W, 20, 468, (410, 256, 224), name='door-lower'); oven_door(W, 474, 778, (410, 136, 602), name='door-upper')
    box(-W/2, W/2, -8, 12, 0, 17, 'black-steel', 1, 2, grain='x')


def burner(x, y, z, r):
    """A gas ring: dished steel base, slotted aluminium crown and enamel cap."""
    lathe([(0, .5), (r+26, .5), (r+16, -1.2), (r+9, 2), (0, 2)], 'steel-dark', at=(x, y, z), n=48)
    n = int(r*1.1)
    ob = lathe([(0, 1), ((r+5, 1), 1), ((r+5, 6), 1), ((r+1, 8), .8), (r, 16), (0, 16)], 'aluminium', at=(x, y, z), n=max(48, n), r=.4)
    for i in range(n):
        a = 2*math.pi*i/n
        move(box(r-1.2, r+.9, -.8, .8, 9.5, 15, 'black-gap', 0), (x, y, z), rot=('Z', math.degrees(a)))
    lathe([(0, 16.4), ((r+2.5, 16.4), .8), ((r+2.5, 21), 2), ((r-6, 23.5), 5), (0, 24)], 'black-enamel', at=(x, y, z), n=48, r=.6)
    for a, m in ((.9, 'fireclay'), (2.4, 'chrome')):
        lathe([(0, 0), ((3, 0), .1), (3, 11), (1.2, 12), (1.2, 16), (0, 16)], m, at=(x+(r+9)*math.cos(a), y+(r+9)*math.sin(a), z), n=14)


def grate(x0, x1, y0, y1, z, burners, h=32):
    """Cast-iron pan support: a frame on feet, with fingers reaching to each burner."""
    b = 5
    sq = [(-1, -.75), (1, -.75), (.8, .9), (-.8, .9)]
    def rod(p, q, w=6.4): tube([p, q], w, 'cast-iron', sect=[(s[1], s[0]) for s in [(-1, -1), (1, -1), (.72, 1), (-.72, 1)]], b=1.2, seg=2)
    zt = z+h
    for y in (y0, y1): rod((x0-b, y, zt), (x1+b, y, zt))
    for x in (x0, x1): rod((x, y0, zt), (x, y1, zt))
    for x in (x0, x1):
        for y in (y0, y1):
            lathe([(0, 0), (5.5, 0), (5.5, 4), (0, 4)], 'rubber', at=(x, y, z), n=14); lathe([(0, 4), (6, 4), (4.6, h), (0, h)], 'cast-iron', at=(x, y, z), n=14)
    for bx, by, r in burners:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            i = r*.45
            p = (bx+dx*i, by+dy*i, zt+1.4)
            others = [q for q in burners if (q[0], q[1]) != (bx, by)]
            e = [x1 if dx > 0 else x0 if dx < 0 else bx, y1 if dy > 0 else y0 if dy < 0 else by]
            for ox, oy, _ in others:
                if dy and abs(ox-bx) < 5 and (oy-by)*dy > 0: e[1] = (by+oy)/2
                if dx and abs(oy-by) < 5 and (ox-bx)*dx > 0: e[0] = (bx+ox)/2
            rod(p, (e[0], e[1], zt+1.4), 5.4)
    ys = sorted({b_[1] for b_ in burners}); xs = sorted({b_[0] for b_ in burners})
    if len(ys) > 1: rod((x0, sum(ys)/2, zt), (x1, sum(ys)/2, zt), 5.6)


def hob_knob(x, y, z, r=17, mat='steel', a=0):
    lathe([(0, 0), (r+2, 0), (r+2, .8), (0, .8)], 'black-gap', at=(x, y, z), n=40)
    lathe([(0, 1), ((r, 1), .5), ((r*.9, 22), 1.6), (0, 22.4)], mat, at=(x, y, z), n=56, r=.5)
    move(box(-.8, .8, r*.3, r*.85, 20, 22.9, 'gloss-black', 0), (x, y, z), rot=('Z', a))


def gas_hob():
    W, D = 750, 510
    ob = loft([ring(W-a, D-a, r, z, 8, 0, 0) for a, r, z in ((4, 10, 30), (0, 12, 32), (0, 12, 34.5), (6, 10, 37), (26, 8, 37.6), (40, 7, 34.4), (52, 6, 34))+tuple((a, 6, 34) for a in range(90, 460, 60))], 'steel', smooth=30, cap=(True, True))
    box(-W/2+45, W/2-45, -D/2+25, D/2-25, 0, 31, 'zinc', 2)
    z = 34
    B = [(-262, 105, 36), (-262, -95, 25), (262, 105, 25), (262, -95, 36)]
    for x, y, r in B: burner(x, y, z, r)
    lathe([(0, 1), ((74, 1), 2), ((74, 6), 2), (62, 8), (60, 14), (0, 14)], 'aluminium', at=(0, 40, z), n=72); burner(0, 40, z+6, 28)
    lathe([((50, 14), .5), ((66, 14), 1), ((64, 20), 2), ((52, 20), 2), ((50, 14), .5)], 'black-enamel', at=(0, 40, z), n=72, r=.5)
    with node('grate-left', (-262, 0, z)): grate(-352, -140, -205, 205, z, B[:2], 34)
    with node('grate-right', (262, 0, z)): grate(140, 352, -205, 205, z, B[2:], 34)
    with node('grate-middle', (0, 0, z)): grate(-126, 126, -92, 205, z, [(0, 40, 60)], 40)
    for i in range(5):
        x = -104+52*i
        with node(f'knob-{i+1}', (x, -190, z)): hob_knob(x, -190, z)
        im, d = canvas(160, 160); d.ellipse((66, 66, 94, 94), fill=INK) if i == 2 else d.ellipse((66, 66, 94, 94), outline=INK, width=6)
        decal(im, (x, -154, z), 14, 14, 'top')


def glass_hob(w, zones, controls):
    D = 520
    box(-w/2+20, w/2-20, -D/2+20, D/2-20, 0, 46, 'zinc', 2)
    ext(rr(w, D, 6, 6), 46, 52, 'ceran', b=1.4, seg=4)
    k = 3 if w < 700 else 2.6
    im, d = canvas(w*k, D*k); g = (150, 152, 156, 255)
    c = lambda x, y: ((x+w/2)*k, (D/2-y)*k)
    for x, y, r, flex in zones:
        X, Y = c(x, y)
        if flex:
            d.rounded_rectangle((X-r*k, Y-flex*k, X+r*k, Y+flex*k), 10*k, outline=g, width=2)
            for s in (-.5, .5): d.line((X-9*k, Y+s*flex*k, X+9*k, Y+s*flex*k), fill=g, width=2); d.line((X, Y+s*flex*k-9*k, X, Y+s*flex*k+9*k), fill=g, width=2)
        else:
            d.ellipse((X-r*k, Y-r*k, X+r*k, Y+r*k), outline=g, width=2); d.ellipse((X-r*k+7*k, Y-r*k+7*k, X+r*k-7*k, Y+r*k-7*k), outline=(90, 92, 95, 255), width=1)
            d.line((X-9*k, Y, X+9*k, Y), fill=g, width=2); d.line((X, Y-9*k, X, Y+9*k), fill=g, width=2)
    controls(d, c, k, g)
    decal(im, (0, 0, 52), w, D, 'top', rough=.16, lift=.15)


def induction_hob():
    def ctl(d, c, k, g):
        for i in range(4):
            X, Y = c(-165+i*110, -222); d.line((X-40*k, Y, X+40*k, Y), fill=g, width=3)
            for j in range(10): q = X-40*k+80*k*j/9; d.line((q, Y-3*k, q, Y+3*k), fill=g, width=2)
            art.seven(d, X-6*k, Y-22*k, '0' if i else '7', 12*k, RED)
        X, Y = c(238, -222); d.arc((X-6*k, Y-6*k, X+6*k, Y+6*k), -60, 240, fill=g, width=3); d.line((X, Y-8*k, X, Y-1*k), fill=g, width=3)
        X, Y = c(-238, -222); d.rounded_rectangle((X-5*k, Y-2*k, X+5*k, Y+6*k), 3, outline=g, width=3); d.arc((X-3.5*k, Y-8*k, X+3.5*k, Y+2*k), 180, 360, fill=g, width=3)
    glass_hob(590, [(-140, 40, 105, 190), (140, 135, 72, 0), (140, -60, 90, 0)], ctl)


def ceramic_hob():
    def ctl(d, c, k, g):
        for i in range(4):
            X, Y = c(225, 150-i*90)
            for j in range(10):
                a = math.radians(30*j); d.line((X+26*k*math.sin(a), Y-26*k*math.cos(a), X+29*k*math.sin(a), Y-29*k*math.cos(a)), fill=g, width=3)
            d.text((X, Y-34*k), '0', font=font(int(7*k), True), fill=g, anchor='mm')
    glass_hob(590, [(-170, 125, 90, 0), (-170, -115, 72, 0), (55, 130, 72, 0), (55, -100, 105, 0)], ctl)
    for i in range(4):
        with node(f'knob-{i+1}', (225, 150-i*90, 52)): hob_knob(225, 150-i*90, 52, 19, 'steel')


def range_cooker():
    """90 cm dual-fuel range with a wide oven, a tall oven and five burners."""
    W, D, H = 900, 600, 905; T = 885
    for x in (-400, 400):
        for y in (40, 540): lathe([((22, 0), 2), ((22, 12), 2), (15, 16), (15, 95), (0, 95)], 'steel-dark', at=(x, y, 0), n=28); lathe([(0, 0), (22, 0)], 'steel-dark', at=(x, y, 0), n=28)
    b = box(-W/2+2, W/2-2, 0, D-2, 92, T-6, 'black-steel', 1.5)
    cut(b, ext(rr(476, 356, 18, 6, -185, 470), -5, 470, 'black-gap', axis='y', b=0), ext(rr(276, 456, 18, 6, 262, 420), -5, 470, 'black-gap', axis='y', b=0))
    cavity(236, 294, 646, x=-185, tag='-main'); cavity(136, 194, 646, x=262, shelves=(96, 258), tray=0, tag='-tall', element=False)
    seal(236, 294, 646, -185); seal(136, 194, 646, 262)
    oven_door(508, 262, 716, (330, 240, 478), 'lacquer-navy', None, 'door-main', -186, hz=672, hr=10)
    oven_door(352, 162, 716, (188, 340, 432), 'lacquer-navy', None, 'door-tall', 262, hz=672, hr=10)
    with node('drawer', (-186, 0, 210)):
        box(-440, 68, -21, -1, 164, 256, 'lacquer-navy', 2, 3); box(-420, 48, 0, 420, 172, 230, 'zinc', 1)
        lathe([(0, -405), ((10, -405), 1), ((10, 33), 1), (0, 33)], 'steel', at=(0, -58, 224), axis='x', n=40)
        for x in (-367, -5): ext(rr(15, 15, 3, 5, x, 224), -58, -20, 'steel', axis='y', b=1)
    box(-W/2, W/2, -6, 20, 96, 156, 'black-steel', 1.5)
    box(-W/2, W/2, -28, 30, 724, 842, 'lacquer-navy', 3, 3, grain='x')
    for i, x in enumerate((-385, -310, -235, -160, -85, 120, 200, 280, 385)):
        im = art.dial(384, 9, 0, 270, PALE, ['0']+['']*7+['MAX'], r=.36, fs=.07)
        decal(im, (x, -28, 783), 66, 66)
        with node(f'knob-{i+1}', (x, -28, 783)): knob(x, 783, -28, 18, 30, 'steel')
    clock(20, 783, -28, 96, 44, '7:15', ())
    # rail, top and splash lip
    lathe([(0, -430), ((9, -430), 1), ((9, 430), 1), (0, 430)], 'steel', at=(0, -66, 858), axis='x', n=32)
    for x in (-405, 0, 405): tube([(x, -10, 858), (x, -66, 858)], 7, 'steel', n=20)
    loft([[(x, y, z) for x, y in rr(W-a, D+30-a, r, 5, 0, D/2-15)] for a, r, z in ((0, 4, 842), (0, 4, T+2), (4, 4, T+5), (24, 4, T+5), (34, 4, T))+tuple((a, 4, T) for a in range(70, 560, 60))], 'steel', smooth=30)
    box(-W/2+2, W/2-2, D-26, D-2, T, 960, 'steel', 2, grain='x')
    for i in range(20): box(-410+i*42, -384+i*42, D-19, D-9, 959, 960.3, 'black-gap', 0)
    B = [(-300, 430, 36), (-300, 160, 25), (300, 430, 25), (300, 160, 36)]
    for x, y, r in B+[(0, 295, 48)]: burner(x, y, T, r)
    for n, x, bb in (('left', -300, B[:2]), ('right', 300, B[2:]), ('middle', 0, [(0, 295, 55)])):
        with node('grate-'+n, (x, 295, T)): grate(x-138, x+138, 45, 545, T, bb, 38)


def freestanding_cooker():
    """50 cm white electric cooker with a ceramic top."""
    W, D = 500, 600; T = 900
    feet((-215, 215), (50, 550), 20, 16)
    cut(box(-W/2+2, W/2-2, 0, D-2, 18, T-8, 'white-enamel', 1.5), ext(rr(386, 330, 18, 6, 0, 470), -5, 480, 'black-gap', axis='y', b=0))
    cavity(190, 308, 632); seal(190, 308, 632)
    oven_door(W, 262, 716, (330, 230, 462), 'gloss-white', None, hz=684)
    with node('drawer', (0, 0, 150)):
        ob = box(-W/2, W/2, -21, -1, 64, 256, 'white-enamel', 3, 3); cut(ob, ext(rr(210, 26, 12, 6, 0, 236), -30, -8, 'black-gap', axis='y', b=0)); ext(rr(208, 24, 11, 6, 0, 236), -9, -8, 'dark-plastic', axis='y', b=0)
        box(-230, 230, 0, 430, 72, 220, 'zinc', 1)
    box(-W/2, W/2, 4, 20, 20, 60, 'dark-plastic', 1.5)
    box(-W/2, W/2, -21, 12, 722, 862, 'white-enamel', 3, 3)
    for i, x in enumerate((-205, -140, -75, 75, 140, 205)):
        decal(art.dial(384, 7, 0, 280, INK, ['0', '1', '2', '3', '4', '5', '6'], r=.34, fs=.09) if i not in (2, 3) else (oven_icons(384, 8) if i == 2 else art.dial(384, 6, 0, 280, INK, ['0', '50', '100', '150', '200', '250'], r=.34, fs=.07)), (x, -21, 792), 62, 62)
        with node(f'knob-{i+1}', (x, -21, 792)): knob(x, 792, -21, 17, 24, 'white-plastic')
    clock(0, 792, -21, 74, 38, '9:05', ())
    for i, x in enumerate((-20, 20)): lathe([(0, -21), ((4, -21), .4), (4, -23), (0, -23.4)], 'led-red' if i else 'grey-plastic', at=(x, 0, 836), axis='y', n=16)
    frame_ = loft([[(x, y, z) for x, y in rr(W-a, D+20-a, 6, 4, 0, D/2-10)] for a, z in ((0, 864), (0, T-3), (3, T), (18, T), (19, T-3), (300, T-3))], 'white-enamel', smooth=30)
    ext(rr(480, 598, 3, 4, 0, D/2-10), T-3, T+1, 'ceran', b=.6)
    im, d = canvas(1200, 1500); g = (165, 167, 170, 255)
    for x, y, r in ((330, 430, 180), (860, 400, 225), (330, 1080, 225), (860, 1080, 180)):
        d.ellipse((x-r, y-r, x+r, y+r), outline=g, width=4); d.ellipse((x-r+18, y-r+18, x+r-18, y+r-18), outline=(95, 97, 100, 255), width=2)
    decal(im, (0, D/2-10, T+1), 480, 600, 'top', rough=.16, lift=.15)


def microwave():
    W, D, H = 488, 380, 280
    feet((-200, 200), (50, 330), 9, 11)
    x0, x1 = -W/2+20, 96; z0, z1 = 40, 238
    cx = (x0+x1)/2
    b = box(-W/2, W/2, 0, D, 9, H, 'black-steel', 3, 3, grain='x')
    cut(b, ext(rr(x1-x0, z1-z0, 10, 5, cx, (z0+z1)/2), -5, 330, 'black-gap', axis='y', b=0))
    recess(x0+1, x1-1, z0+1, z1-1, .5, 328, 'liner', 10, 14)
    for i in range(9): box(-W/2-.3, -W/2+.8, 60+i*10, 65+i*10, 150, 220, 'black-gap', 0)
    for i in range(14): box(-90+i*13, -83+i*13, 260, 330, H-.8, H+.3, 'black-gap', 0)
    box(x1-1.6, x1-.6, 120, 200, 90, 190, 'grey-plastic', 0)
    lathe([(0, 0), ((13, 0), 1), (13, 9), (0, 9)], 'silicone', at=(cx, 165, z0), n=24)
    with node('turntable', (cx, 165, z0+9)): lathe([(0, 9), (118, 9), ((136, 15), 6), (137, 17), ((135, 18), .5), ((117, 12.5), 6), (0, 12.5)], 'glass', at=(cx, 165, z0), n=80, r=.6)
    # control side
    px0 = 118
    box(px0, W/2, -26, 1, 10, H-1, 'black-glass', 1.5, 3); pc = (px0+W/2)/2
    im, d = canvas(630, 1350)
    art.seven(d, 170, 110, '2:30', 110, ICE)
    F = font(38, True); g = (205, 208, 212, 255)
    for i, s in enumerate(('GRILL', 'DEFROST', 'POWER', 'TIMER')): d.text((180+270*(i % 2), 330+90*(i//2)), s, font=F, fill=g, anchor='mm')
    for i in range(9): d.text((150+165*(i % 3), 530+105*(i//3)), str(i+1), font=font(56, True), fill=g, anchor='mm')
    d.text((315, 845), '0', font=font(56, True), fill=g, anchor='mm')
    d.text((180, 960), 'STOP', font=F, fill=g, anchor='mm'); d.text((450, 960), 'START', font=F, fill=(120, 220, 140, 255), anchor='mm')
    decal(im, (pc, -26, (H+9)/2), 126, 270, glow=.7)
    with node('release', (pc, -26, 34)): ext(rr(98, 26, 3, 4, pc, 32), -28.5, -20, 'steel', axis='y', b=1.2, seg=3, grain='x')
    with node('door', (-W/2, 0, 145)):
        dw = px0-1.5+W/2; dc = -W/2+dw/2
        frame(dw, H-11, 3, 262, 158, 10, -26, -3, 'steel', dc, (H+9)/2, dc-6, 142, b=1.5, seg=3, grain='x')
        ext(rr(261, 157, 10, 6, dc-6, 142), -23, -18, 'black-glass', axis='y', b=.4) if False else ext(rr(261, 157, 10, 6, dc-6, 142), -24.5, -20, 'oven-glass', axis='y', b=.4)
        im, d = canvas(1040, 624)
        for i in range(104):
            for j in range(62): d.ellipse((i*10+(j % 2)*5+2, j*10+2, i*10+(j % 2)*5+7, j*10+7), fill=(0, 0, 0, 0))
        im2, d2 = canvas(1040, 624, (16, 17, 18, 235))
        for i in range(104):
            for j in range(62): d2.ellipse((i*10+(j % 2)*5+2, j*10+2, i*10+(j % 2)*5+7, j*10+7), fill=(16, 17, 18, 60))
        decal(im2, (dc-6, -12, 142), 262, 158, mat='shield')
        bar_v(40, 246, px0-24, -26, 7, 'steel', 30)
    plug_lead([(150, D-4, 60), (170, D+40, 40), (190, D+60, 3.6), (240, D+70, 3.6)])


def chimney_hood():
    W, D = 898, 480
    pts = lambda w, d, z, cy: [(x, y, z) for x, y in rr(w, d, 2, 2, 0, cy)]
    ob = loft([pts(W-6, D-6, 0, D/2), pts(W, D, 1, D/2), pts(W, D, 50, D/2), pts(W-1, D-1, 51, D/2)], 'steel', cap=(False, False), smooth=30, uv='box', grain='x')
    loft([pts(W-1, D-1, 51, D/2), pts(W*.80, D*.86, 92, D*.57), pts(W*.6, D*.76, 142, D*.62), pts(W*.42, D*.67, 205, D*.665), pts(292, 272, 275, D-136)], 'steel', cap=(False, False), smooth=20, uv='box')
    ob = box(-142, 142, D-264, D-2, 270, 620, 'steel', 1.5, 2); box(-138, 138, D-260, D-2, 618, 960, 'steel', 1.5, 2)
    # underside
    frame_ = loft([pts(W-6, D-6, 0, D/2), pts(W-60, D-60, 0, D/2), pts(W-62, D-62, 14, D/2)], 'steel', cap=(False, False), smooth=30)
    for i in range(3):
        x = -262+262*i
        with node(f'filter-{i+1}', (x, D/2, 10)):
            box(x-128, x+128, 80, D-46, 8, 14, 'steel', 1); 
            for j in range(11): ext([(x-118+j*21.6, 6.2), (x-118+j*21.6+13, 6.2), (x-118+j*21.6+16, 8.4), (x-118+j*21.6-3, 8.4)], 92, D-58, 'steel-bright', axis='y', b=.5)
            tube([(x-28, 100, 7), (x-28, 100, 2.5), (x+28, 100, 2.5), (x+28, 100, 7)], 2.4, 'chrome', bend=4, n=8, nb=3)
    box(-W/2+31, W/2-31, 31, D-31, 13, 16, 'steel-dark', 0)
    for x in (-300, 300): lathe([(0, 10), (27, 10), ((30, 7), 1), (33, 7), (33, 13)], 'chrome', at=(x, 55, 0), n=40); lathe([(0, 8.6), (26, 8.6), (26, 10), (0, 10)], 'lamp', at=(x, 55, 0), n=32)
    for i in range(5):
        x = -48+24*i
        with node(f'button-{i+1}', (x, 0, 26)): lathe([(0, 1), (7.6, 1), (7.6, -.3), (0, -.3)], 'black-gap', at=(x, 0, 26), axis='y', n=32); lathe([(0, -.3), ((6.6, -.3), .2), ((6.4, -3), .8), (0, -3.2)], 'steel-bright', at=(x, 0, 26), axis='y', n=32, r=.3)
    lathe([(0, 0), ((1.6, 0), .2), (1.4, -.8), (0, -.9)], 'led-blue', at=(66, 0, 26), axis='y', n=12)


def angled_hood():
    """Slanted black glass wall hood."""
    W = 598
    prof = [(300, 0), (260, 0), (22, 268), (14, 290), (20, 306), (300, 330)]
    ext(prof, -W/2+8, W/2-8, 'black-steel', axis='x', b=2)
    ang = math.degrees(math.atan2(268, 238))
    def panel(l0, l1, nm):
        o = ext(rr(W, l1-l0, 3, 4, 0, (l0+l1)/2), 0, 6, 'black-glass', axis='z', b=1, seg=3)
        return o
    A = 180-ang
    with node('panel', (0, 22, 268)):
        o = ext(rr(W, 300, 3, 4, 0, 196), 0, 6, 'black-glass', b=1, seg=3); move(o, (0, 268, 2.1), rot=('X', A))
        move(ext(rr(W-40, 280, 3, 4, 0, 196), -14, 0, 'zinc', b=1), (0, 268, 2.1), rot=('X', A))
    o = ext(rr(W, 44, 3, 4, 0, 24), 0, 6, 'black-glass', b=1, seg=3); move(o, (0, 268, 2.1), rot=('X', A))
    im, d = canvas(900, 130); g = (225, 228, 232, 255)
    d.arc((60, 35, 120, 95), -60, 240, fill=g, width=6); d.line((90, 25, 90, 62), fill=g, width=6)
    for i in range(4): d.text((260+130*i, 65), str(i+1), font=font(54, True), fill=g if i != 1 else ICE, anchor='mm')
    d.ellipse((790, 35, 830, 75), outline=g, width=6); d.line((800, 86, 820, 86), fill=g, width=6)
    move(decal(im, (0, 25, 6), 180, 26, 'top', glow=1.2), (0, 268, 2.1), rot=('X', A))
    box(-135, 135, 62, 297, 300, 640, 'black-steel', 1.5)


def air_fryer():
    n = 24
    def rg(w, d, z, cy=0): return ring(w, d, 1, z, n, 0, cy, e=3.4)
    loft([rg(236, 270, 6), rg(250, 284, 9), rg(262, 300, 30), rg(272, 312, 90), rg(272, 314, 160), rg(266, 308, 215), rg(250, 292, 262), rg(222, 262, 290), rg(196, 234, 299), rg(120, 150, 301)], 'black-plastic', smooth=60)
    feet((-85, 85), (-100, 100), 8, 13)
    with node('basket', (0, -150, 90)):
        def front(z0, z1, o, m):
            R = []
            for z in z0:
                pass
        rows = []
        for z, g in ((36, -4), (38, 1), (42, 3), (100, 4), (150, 4), (166, 3), (170, 1), (172, -4)):
            w, d = 272+2*g, 313+2*g; row = []
            for i in range(41):
                t = math.radians(-90+(-62+124*i/40)); c, s = math.cos(t), math.sin(t); e = 2/3.4
                row.append((w/2*math.copysign(abs(c)**e, c), d/2*math.copysign(abs(s)**e, s), z))
            rows.append(row)
        loft(rows, 'gloss-black', closed=False, cap=(False, False), smooth=50)
        P = fillet([(0, -156, 142), (0, -206, 142), (0, -232, 128), (0, -238, 60)], 22, 8)
        tube(P, 1, 'black-plastic', sect=[(x*9, y*21) for x, y in [(math.copysign(abs(math.cos(t))**.6, math.cos(t)), math.copysign(abs(math.sin(t))**.6, math.sin(t))) for t in [2*math.pi*i/28 for i in range(28)]]], smooth=60, twist=(0, 0, 1))
        ext(rr(16, 22, 6, 5, 0, -196), 150.4, 153, 'steel-bright', b=.8)
    im, d = canvas(900, 900); g = (225, 228, 232, 255)
    d.ellipse((6, 6, 894, 894), fill=(9, 9, 10, 255)); art.seven(d, 285, 240, '180', 150, ICE); d.text((640, 260), '°C', font=font(50, True), fill=ICE)
    for i, s in enumerate(('CHIPS', 'FISH', 'MEAT', 'VEG', 'CAKE')):
        t = math.radians(-60+30*i); d.text((450+370*math.sin(t), 450-370*math.cos(t)), s, font=font(36, True), fill=g, anchor='mm')
    d.text((270, 560), '–', font=font(90, True), fill=g, anchor='mm'); d.text((630, 560), '+', font=font(90, True), fill=g, anchor='mm')
    d.arc((410, 660, 490, 740), -60, 240, fill=g, width=9); d.line((450, 645, 450, 695), fill=g, width=9)
    lathe([(0, 296), (64, 296), ((66, 301), 1), ((63, 303.4), 1), (0, 303.6)], 'black-glass', at=(0, -20, 0), n=72, r=.4); decal(im, (0, -20, 303.5), 120, 120, 'top', glow=1.2)
    lathe([((66, 299), .3), ((68.5, 299), .3), ((68.5, 302.6), .6), ((66, 302.6), .6)], 'steel-bright', at=(0, -20, 0), n=72)
    plug_lead([(40, 140, 40), (70, 200, 20), (110, 230, 3.6), (180, 240, 3.6)])
    for i in range(7): box(-40+i*12, -34+i*12, 150, 157.6, 150, 200, 'black-gap', 0)


MODELS = {
    'single-oven': (single_oven, 'Built-in single oven', 'oven built-in electric steel appliance'),
    'double-oven': (double_oven, 'Built-in double oven', 'oven double built-in electric appliance'),
    'range-cooker': (range_cooker, 'Dual-fuel range cooker', 'range cooker oven gas stove appliance'),
    'freestanding-cooker': (freestanding_cooker, 'White electric cooker', 'cooker oven electric ceramic stove appliance'),
    'gas-hob': (gas_hob, 'Five-burner gas hob', 'hob gas cooktop burner stove'),
    'induction-hob': (induction_hob, 'Induction hob', 'hob induction cooktop glass'),
    'ceramic-hob': (ceramic_hob, 'Ceramic hob with knobs', 'hob ceramic cooktop electric glass'),
    'microwave': (microwave, 'Steel microwave', 'microwave oven countertop appliance'),
    'chimney-hood': (chimney_hood, 'Steel chimney hood', 'hood extractor chimney steel'),
    'angled-hood': (angled_hood, 'Angled glass hood', 'hood extractor glass wall'),
    'air-fryer': (air_fryer, 'Air fryer', 'fryer countertop appliance basket'),
}
