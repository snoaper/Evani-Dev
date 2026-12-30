"""Fridges, freezers, a wine cooler and laundry and dishwashing machines."""
import math
from PIL import ImageDraw
from kit import *
from kit import _nodes
import art
from art import canvas, font
from m_cooking import ICE, INK, PALE, RED, clock


def liner(x0, x1, z0, z1, y1, mat='liner', r=22):
    recess(x0, x1, z0, z1, .6, y1, mat, r, 18)


def glass_shelf(x0, x1, y0, y1, z, name=None):
    ext(rr(x1-x0, y1-y0, 4, 3, (x0+x1)/2, (y0+y1)/2), z, z+4, 'glass', b=.6)
    box(x0, x1, y0-3, y0+9, z-3, z+7, 'gloss-white', 1.5, 2); box(x0, x1, y1-8, y1+2, z-3, z+9, 'gloss-white', 1.5, 2)


def crisper(x0, x1, y0, y1, z0, z1):
    cx, cy, w, d = (x0+x1)/2, (y0+y1)/2, x1-x0, y1-y0
    loft([ring(w-a, d-a, r, z, 5, cx, cy) for a, r, z in ((26, 14, z0), (22, 16, z0+2), (3, 20, z1-6), (0, 20, z1-5), (0, 20, z1), (7, 17, z1), (28, 13, z0+5), (32, 12, z0+4))], 'jug-plastic', smooth=45)
    box(cx-w*.28, cx+w*.28, y0-7, y0+3, z1-24, z1-3, 'gloss-white', 3, 3)


def gasket(x0, x1, z0, z1, y): frame(x1-x0, z1-z0, 8, x1-x0-28, z1-z0-28, 6, y, y+9, 'silicone', (x0+x1)/2, (z0+z1)/2, b=2)


def balcony(x0, x1, y0, z, d=92, h=60):
    """A door shelf: clear tray with a chrome strip. y0 is the door's inner face; it reaches back by d."""
    cx = (x0+x1)/2; w = x1-x0
    loft([ring(w-a, d-a, r, zz, 4, cx, y0+d/2) for a, r, zz in ((12, 10, z), (8, 12, z+2), (0, 14, z+h-2), (0, 14, z+h), (5, 12, z+h), (12, 10, z+5), (16, 9, z+4))], 'jug-plastic', smooth=45)
    box(x0+14, x1-14, y0+d-.6, y0+d+1.4, z+h-20, z+h-6, 'steel-bright', .5)


def fridge_door(x0, x1, z0, z1, mat, name, hinge, shelves=(), inner=True, T=62, y0=-68, b=5, handle=None, grain='z'):
    """Foamed door: skin, white inner liner with ribs, gasket and shelves. hinge = 'l' or 'r'."""
    px = x0 if hinge == 'l' else x1
    with node(name, (px, y0+T/2, z0)):
        box(x0, x1, y0, y0+T-6, z0, z1, mat, b, 4, grain=grain)
        yi = y0+T-6
        ext(rr(x1-x0-16, z1-z0-16, 8, 5, (x0+x1)/2, (z0+z1)/2), yi-1, yi+3, 'liner', axis='y', b=1)
        gasket(x0+10, x1-10, z0+10, z1-10, yi+2)
        if inner:
            for s in (x0+42, x1-54): box(s, s+12, yi, yi+34, z0+44, z1-44, 'liner', 4, 3)
            box(x0+42, x1-42, yi, yi+34, z0+42, z0+54, 'liner', 4, 3)
        for z in shelves: balcony(x0+55, x1-55, yi+3, z)
        if handle: handle()


def fridge_freezer():
    W, D, H = 596, 660, 1860; t = 42; split = 672
    feet((-250, 250), (60, 560), 12, 18)
    b = box(-W/2, W/2, 0, D-66, 12, H, 'grey-plastic', 3, 3)
    cut(b, ext(rr(W-2*t, H-split-60, 24, 6, 0, (split+18+H-42)/2), -5, 545, 'black-gap', axis='y', b=0), ext(rr(W-2*t, split-120, 24, 6, 0, (92+split-28)/2), -5, 500, 'black-gap', axis='y', b=0))
    x0, x1 = -W/2+t, W/2-t
    liner(x0+1, x1-1, split+19, H-43, 540); liner(x0+1, x1-1, 93, split-29, 495)
    for i, z in enumerate((960, 1200, 1440, 1660)): glass_shelf(x0+3, x1-3, 50, 480, z)
    for i in range(1): 
        with node('crisper', (0, 50, split+30)): crisper(x0+8, x1-8, 52, 470, split+24, 930)
    box(x0+90, x1-90, 522, 530, 1000, H-120, 'liner', 6, 3)
    for z in (1080, 1320, 1560):
        for x in (-70, 0, 70): box(x-22, x+22, 521.4, 522.6, z-3, z+3, 'dark-plastic', 0)
    ext(rr(300, 40, 8, 5, 0, 200), H-52, H-43.4, 'lamp', b=1)
    for i in range(3):
        z = 100+i*182
        with node(f'freezer-drawer-{i+1}', (0, 30, z)):
            crisper(x0+6, x1-6, 40, 460, z, z+150); box(x0+6, x1-6, 26, 42, z, z+168, 'jug-plastic', 4, 3)
    def h1(): bar_v(split+60, split+560, W/2-52, -68, 8, 'steel', 40)
    def h2(): bar_v(split-480, split-60, W/2-52, -68, 8, 'steel', 40)
    fridge_door(-W/2, W/2, split+2, H, 'steel', 'door-fridge', 'l', (split+90, split+400, split+680, split+930), handle=h1)
    fridge_door(-W/2, W/2, 52, split-3, 'steel', 'door-freezer', 'l', handle=h2)
    box(-W/2+4, W/2-4, -30, 0, 14, 47, 'dark-plastic', 2)
    for x in (-W/2+24,): box(x-20, x+30, -58, 40, H, H+14, 'grey-plastic', 4, 3)
    im, d = canvas(600, 90); art.seven(d, 60, 20, '4', 50, ICE); art.seven(d, 330, 20, '-18', 50, ICE); d.text((110, 22), '°C', font=font(26, True), fill=ICE); d.text((470, 22), '°C', font=font(26, True), fill=ICE)
    with node('door-fridge'): ext(rr(130, 24, 4, 4, 0, H-120), -68.6, -60, 'black-glass', axis='y', b=.4); decal(im, (0, -68.6, H-120), 110, 16.5, glow=2)


def american_fridge():
    W, D, H = 908, 720, 1780; m = -110
    feet((-400, 400), (60, 580), 14, 20)
    b = box(-W/2, W/2, 0, D-70, 14, H, 'steel-dark', 3, 3)
    wins = ((-W/2+44, m-22), (m+24, W/2-44))
    cut(b, *[ext(rr(q-p, H-160, 24, 6, (p+q)/2, (100+H-60)/2), -5, 575, 'black-gap', axis='y', b=0) for p, q in wins])
    for k, (p, q) in enumerate(wins):
        liner(p+1, q-1, 101, H-61, 570)
        for z in ((560, 820, 1080, 1340, 1530) if k == 0 else (640, 900, 1160, 1420)): glass_shelf(p+3, q-3, 50, 500, z)
        n = 2
        for i in range(n):
            z = 108+i*(212 if k == 0 else 250)
            with node(f'{"freezer" if k == 0 else "fridge"}-drawer-{i+1}', ((p+q)/2, 50, z)): crisper(p+8, q-8, 52, 490, z, z+(180 if k == 0 else 210))
        ext(rr((q-p)*.6, 44, 8, 5, (p+q)/2, 220), H-70, H-61.4, 'lamp', b=1)
    def hl(): bar_v(560, 1500, m-38, -76, 10, 'steel', 48, post=8)
    def hr(): bar_v(560, 1500, m+38, -76, 10, 'steel', 48, post=8)
    fridge_door(m+3, W/2, 60, H, 'steel', 'door-fridge', 'r', (150, 480, 820, 1160, 1450), T=70, y0=-76, handle=hr)
    fridge_door(-W/2, m-3, 60, H, 'steel', 'door-freezer', 'l', (150, 1300, 1480), T=70, y0=-76, handle=hl)
    # water and ice dispenser recessed in the left door
    dx = (-W/2+m-40)/2
    door = _nodes['door-freezer']['objs'][0]
    cut(door, ext(rr(196, 330, 10, 6, dx, 1080), -90, -26, 'black-gap', axis='y', b=0))
    with node('door-freezer'):
        frame(208, 344, 14, 184, 318, 8, -78.5, -70, 'gloss-black', dx, 1080, b=1.2, seg=3)
        recess(dx-97, dx+97, 916, 1244, -75, -24, 'dark-plastic', 10, 8)
        ext(rr(188, 104, 3, 4, dx, 1188), -77, -70, 'black-glass', axis='y', b=.5)
        im, d = canvas(940, 520)
        art.seven(d, 120, 90, '-18', 110, ICE); art.seven(d, 610, 90, '4', 110, ICE); d.text((400, 90), '°C', font=font(50, True), fill=ICE); d.text((720, 90), '°C', font=font(50, True), fill=ICE)
        for i, s in enumerate(('WATER', 'CUBED', 'CRUSHED')): d.text((170+300*i, 390), s, font=font(46, True), fill=PALE if i else ICE, anchor='mm')
        decal(im, (dx, -77, 1188), 188, 104, glow=1.6)
        for x in (-38, 38): lathe([((9, 1100), .5), ((13, 1140), 1), (0, 1140)], 'dark-plastic', at=(dx+x, -48, 0), n=28, r=.6)
        with node('paddle', (dx, -34, 1110), 'door-freezer'): move(box(dx-30, dx+30, -36, -32, 1000, 1106, 'grey-plastic', 3, 3), rot=('X', 6), about=(0, -34, 1106))
        box(dx-88, dx+88, -76, -30, 918, 924, 'grey-plastic', 1)
        for i in range(14): box(dx-80+i*12, dx-74+i*12, -72, -34, 923.4, 924.5, 'black-gap', 0)
    box(-W/2+4, W/2-4, -40, 0, 16, 56, 'dark-plastic', 2)
    for i in range(34): box(-430+i*26, -414+i*26, -40.6, -39.6, 24, 48, 'black-gap', 0)
    for x in (-W/2+40, W/2-40): box(x-34, x+34, -66, 40, H, H+18, 'dark-plastic', 5, 3)


def retro_fridge():
    """Single-door larder fridge with a rounded, enamelled 1950s shape."""
    W, H = 600, 1500; z0 = 60
    for x in (-230, 230):
        for y in (70, 520): lathe([((20, 0), 2), ((20, 9), 2), (13, 12), (13, 62), (0, 62)], 'steel-bright', at=(x, y, 0), n=28)
    lathe([(0, 0), (1, 0)], 'rubber', at=(0, 100, 5), n=6)
    b = ext(rr(W, H-z0, 72, 14, 0, (z0+H)/2), 0, 590, 'cream-enamel', axis='y', b=16, seg=5)
    cut(b, ext(rr(W-90, H-z0-96, 40, 8, 0, (z0+H)/2), -5, 520, 'black-gap', axis='y', b=0)); 
    x0, x1 = -W/2+45, W/2-45; zl, zh = z0+48, H-48
    recess(x0+.6, x1-.6, zl+.6, zh-.6, .6, 515, 'liner', 39, 18)
    for z in (430, 650, 870): glass_shelf(x0+4, x1-4, 46, 470, z)
    with node('crisper', (0, 50, 130)): crisper(x0+12, x1-12, 52, 450, 122, 330)
    with node('ice-box', (x0, 40, 1120)):
        cut(box(x0+6, x1-6, 60, 480, 1110, 1330, 'liner', 6, 3), ext(rr(x1-x0-40, 190, 8, 4, 0, 1220), 40, 460, 'black-gap', axis='y', b=0))
        box(x0+8, x1-8, 48, 60, 1112, 1328, 'jug-plastic', 5, 3); box(-60, 60, 40, 49, 1132, 1146, 'steel-bright', 3, 3)
    ext(rr(90, 60, 10, 5, x1-3, 1000) if 0 else rr(60, 40, 8, 5, 200, 980), 505, 512, 'lamp', axis='y', b=1)
    with node('door', (W/2-8, -36, z0)):
        # crowned door skin
        R = []
        for w, y in ((0, -6), (0, -52), (3, -62), (9, -70), (20, -77), (40, -83), (90, -89), (180, -93), (320, -95.5)):
            R.append([(x, y, z) for x, z in rr(W-w, H-z0-w, max(72-w/2, 20), 14, 0, (z0+H)/2)])
        loft(R, 'cream-enamel', cap=(True, True), smooth=60)
        ext(rr(W-60, H-z0-60, 52, 8, 0, (z0+H)/2), -7, -2, 'liner', axis='y', b=1)
        frame(W-34, H-z0-34, 58, W-74, H-z0-74, 40, -5, 1.5, 'silicone', 0, (z0+H)/2, b=2)
        for z in (190, 520, 850, 1130): balcony(-W/2+75, W/2-75, -1, z, 84, 56)
        # lever handle
        hx = -W/2+62; hz = 900
        ext(rr(46, 150, 20, 8, hx, hz), -100, -80, 'chrome', axis='y', b=5, seg=4)
        tube([(hx+2, -92, hz+40), (hx+2, -128, hz+26), (hx+2, -136, hz-30), (hx+2, -132, hz-120)], [13, 14, 12.5, 9], 'chrome', n=28) if 0 else None
        p = fillet([(hx, -90, hz+42), (hx, -134, hz+38), (hx, -140, hz-60), (hx, -130, hz-170)], 26, 8); L = len(p)
        tube(p, 1, 'chrome', sect=[(6.5*math.cos(t), 14*math.sin(t)) for t in [2*math.pi*i/28 for i in range(28)]], smooth=60, twist=(0, 0, 1))
        for z in (1190,): ext(rr(250, 9, 4.4, 5, 0, z), -99, -90, 'chrome', axis='y', b=2, seg=3)
    for z in (z0+110, H-110):
        lathe([(0, z-34), ((9, z-34), 2), ((9, z+34), 2), (0, z+34)], 'chrome', at=(W/2+3, -4, 0), n=24)


def wine_cooler():
    W, D, H = 595, 570, 820
    feet((-250, 250), (60, 480), 10, 18)
    b = box(-W/2, W/2, 0, D, 10, H, 'black-steel', 2, 3)
    cut(b, ext(rr(W-90, H-170, 14, 6, 0, 470), -5, 505, 'black-gap', axis='y', b=0))
    recess(-W/2+46, W/2-46, 146, 794, .6, 500, 'liner', 13, 16)
    import random; r = random.Random(3)
    for i in range(5):
        z = 190+i*122
        with node(f'shelf-{i+1}', (0, 20, z)):
            for y in (40, 250, 440): box(-W/2+52, W/2-52, y-9, y+9, z-8, z+2, 'oak-dark', 1.5, 2, grain='x')
            box(-W/2+50, W/2-50, 14, 32, z-16, z+16, 'oak-dark', 2.5, 3, grain='x')
        if i < 4:
            for j in range(5):
                if (i, j) in ((1, 3), (2, 0), (3, 4), (0, 2)): continue
                x = -180+90*j; g = r.choice(('bottle-green', 'bottle-dark', 'bottle-green'))
                foil = r.choice(('foil-red', 'foil-gold', 'foil-black'))
                pr = [(0, 440), ((36.5, 440), 4), ((37, 232), 20), ((14.5, 158), 18), ((14.5, 72), 2), ((16, 70), .5), ((16, 60), 1), (0, 60)]
                lathe(pr, g, at=(x, 0, z+40), axis='y', n=36, r=2); lathe([((15.2, 128), .5), ((15.2, 74), 1), ((16.6, 71), 1), ((16.6, 59), 1), (0, 59)], foil, at=(x, 0, z+40), axis='y', n=32, r=.5)
    box(-W/2+60, W/2-60, 30, 40, 786, 792, 'led-white', 1)
    for x in (-W/2+49, W/2-52): box(x, x+3, 8, 12, 170, 780, 'led-white', 0)
    with node('door', (W/2, -22, 90)):
        frame(W, H-92, 3, W-110, H-92-110, 8, -46, -4, 'black-steel', 0, (92+H)/2, b=1.5, seg=3)
        ext(rr(W-110, H-202, 8, 5, 0, (92+H)/2), -42, -38, 'tint-glass', axis='y', b=.4); ext(rr(W-108, H-200, 8, 5, 0, (92+H)/2), -14, -10, 'tint-glass', axis='y', b=.4)
        bar_v(180, 740, -W/2+30, -46, 7, 'steel', 38)
    box(-W/2+2, W/2-2, -34, 0, 12, 86, 'black-steel', 1.5, 2, grain='x')
    for i in range(26): box(-260+i*20, -248+i*20, -34.6, -33.6, 30, 66, 'black-gap', 0)
    im, d = canvas(500, 120); art.seven(d, 170, 26, '12', 68, (255, 150, 60, 255)); d.text((270, 26), '°C', font=font(34, True), fill=(255, 150, 60, 255))
    with node('door'): decal(im, (0, -46, H-28), 100, 24, glow=2)


def chest_freezer():
    W, D, H = 905, 545, 850
    for x in (-400, 400):
        for y in (70, 480): lathe([(0, 0), ((17, 0), 3), ((17, 34), 3), (0, 34)], 'dark-plastic', at=(x, y, 0), n=24)
    b = box(-W/2, W/2, 0, D, 30, H-62, 'white-enamel', 10, 4)
    cut(b, ext(rr(W-120, D-120, 30, 6, 0, D/2), 110, H, 'black-gap', b=0))
    recess_ = tub([ring(W-122, D-122, 29, z, 6, 0, D/2) for z in (H-62.5, 600, 400, 250, 124)]+[ring(W-136, D-136, 24, 115, 6, 0, D/2)], 'liner')
    box(-W/2+3, W/2-3, 3, D-3, H-64, H-57, 'silicone', 3, 3)
    cut(last(), ext(rr(W-124, D-124, 28, 6, 0, D/2), H-70, H, 'black-gap', b=0))
    with node('basket', (-240, D/2, H-70)):
        x0, x1, y0, y1 = -375, -140, 72, D-72
        for z, g in ((H-72, 0), (H-160, 8), (H-240, 14)): tube([(x0+g, y0+g, z), (x1-g, y0+g, z), (x1-g, y1-g, z), (x0+g, y1-g, z)], 3 if g == 0 else 2, 'gloss-white', bend=14, n=8, closed=True, nb=3)
        for i in range(10):
            x = x0+20+(x1-x0-40)*i/9; tube([(x, y0, H-72), (x, y0+14, H-240), (x, y1-14, H-240), (x, y1, H-72)], 1.6, 'gloss-white', bend=5, n=6, nb=2)
        for i in range(12):
            y = y0+24+(y1-y0-48)*i/11; tube([(x0, y, H-72), (x0+14, y, H-240), (x1-14, y, H-240), (x1, y, H-72)], 1.6, 'gloss-white', bend=5, n=6, nb=2)
        for x in (x0, x1): tube([(x, D/2-60, H-72), (x, D/2-60, H-50 if 0 else H-64), (x, D/2+60, H-64), (x, D/2+60, H-72)], 3, 'gloss-white', bend=4, n=8)
    with node('lid', (0, D-6, H-57)):
        box(-W/2-2, W/2+2, -10, D-2, H-56, H-2, 'white-enamel', 14, 5)
        box(-W/2+70, W/2-70, 70, D-76, H-62, H-54, 'liner', 6, 3)
        ob = ext(rr(260, 34, 14, 6, 0, 0), 0, 26, 'gloss-white', b=5, seg=4); move(ob, (0, -14, H-52))
        cut(ob, move(ext(rr(220, 26, 10, 6, 0, 0), -5, 14, 'black-gap', b=0), (0, -14, H-52)))
    for x in (-300, 300): box(x-34, x+34, D-6, D+12, H-150, H-14, 'white-plastic', 4, 3)
    for i in range(22): box(W/2-1, W/2+.5, 60+i*9, 65+i*9, 70, 190, 'black-gap', 0)
    frame(170, 46, 8, 156, 34, 5, -2.4, 1, 'grey-plastic', 290, 90, b=1); 
    with node('thermostat', (250, 0, 90)): knob(250, 90, -.6, 13, 12, 'grey-plastic')
    for i, c in enumerate(('led-green', 'led-red')): lathe([(0, 0), ((3, 0), .4), (3, -2), (0, -2.4)], c, at=(300+i*22, 0, 90), axis='y', n=16)
    plug_lead([(380, D-4, 80), (400, D+30, 50), (430, D+44, 3.6), (520, D+52, 3.6)])


def dishwasher():
    W, D, H = 598, 600, 845
    feet((-250, 250), (70, 520), 24, 18)
    b = box(-W/2, W/2, 24, D, 22, H-32, 'zinc', 1.5)
    cut(b, ext(rr(520, 640, 14, 5, 0, 460), -5, 560, 'black-gap', axis='y', b=0))
    tub([[(x, y, z) for x, z in rr(516, 636, 14, 6, 0, 460)] for y in (26, 140, 260, 380, 500)]+[[(x, 552, z) for x, z in rr(490, 610, 12, 6, 0, 460)]], 'steel')
    box(-W/2, W/2, -4, D, H-32, H, 'white-enamel', 4, 4)
    for s in (-1, 1): box(s*256-(4 if s > 0 else 0), s*256+(0 if s > 0 else 4), 40, 520, 470, 482, 'steel-bright', 1)
    for k, z in enumerate((190, 480)):
        with node('rack-lower' if k == 0 else 'rack-upper', (0, 40, z)):
            x0, x1, y0, y1 = -240, 240, 46, 530; h = 130
            for q, g in ((z, 14), (z+h*.5, 6), (z+h, 0)): tube([(x0+g, y0+g, q), (x1-g, y0+g, q), (x1-g, y1-g, q), (x0+g, y1-g, q)], 2.6, 'grey-plastic', bend=18, n=8, closed=True, nb=3)
            for i in range(13):
                x = x0+30+(x1-x0-60)*i/12; tube([(x, y0, z+h), (x, y0+14, z), (x, y1-14, z), (x, y1, z+h)], 1.8, 'grey-plastic', bend=8, n=6, nb=2)
            for i in range(9):
                y = y0+40+(y1-y0-80)*i/8; tube([(x0, y, z+h), (x0+14, y, z), (x1-14, y, z), (x1, y, z+h)], 1.8, 'grey-plastic', bend=8, n=6, nb=2)
            for x in (-150, 30) if k == 0 else (-120, 120):
                for i in range(12): tube([(x, y0+50+i*34, z), (x, y0+58+i*34, z+(76 if k == 0 else 56))], 1.7, 'grey-plastic', n=6)
            for x in (x0+6, x1-6):
                for y in (130, 400): lathe([(0, -5), ((15, -5), 1), ((15, 5), 1), (0, 5)], 'grey-plastic', at=(x, y, z-2), axis='x', n=24)
            if k == 0:                                                     # cutlery basket
                bx0, bx1, by0, by1 = 128, 206, 90, 330
                for q in (z+8, z+60, z+112): tube([(bx0, by0, q), (bx1, by0, q), (bx1, by1, q), (bx0, by1, q)], 2.4, 'grey-plastic', bend=8, n=6, closed=True, nb=2)
                for i in range(13):
                    y = by0+8+(by1-by0-16)*i/12
                    for x in (bx0, bx1): box(x-1.2, x+1.2, y-1.6, y+1.6, z+8, z+112, 'grey-plastic', .4, 1)
                for i in range(4):
                    x = bx0+9+(bx1-bx0-18)*i/3
                    for y in (by0, by1): box(x-1.6, x+1.6, y-1.2, y+1.2, z+8, z+112, 'grey-plastic', .4, 1)
                box(bx0, bx1, by0, by1, z+6, z+9, 'grey-plastic', 1, 2); box(166, 168, by0, by1, z+9, z+110, 'grey-plastic', .5, 1)
                for y in (150, 210, 270): box(bx0, bx1, y-1, y+1, z+9, z+110, 'grey-plastic', .5, 1)
                tube([(167, 180, z+110), (167, 180, z+165), (167, 240, z+165), (167, 240, z+110)], 4, 'grey-plastic', bend=14, n=10)
    for z in (172, 462): 
        with node('spray-arm-lower' if z < 200 else 'spray-arm-upper', (0, 288, z)): ext(rr(420, 46, 20, 6, 0, 288), z-8, z+3, 'steel-dark', b=3, seg=3); lathe([(0, z-14), (24, z-14), (20, z+8), (0, z+8)], 'dark-plastic', at=(0, 288, 0), n=28)
    lathe([(0, 143), (60, 143), (60, 147), (0, 147)], 'filter-mesh', at=(0, 300, 0), n=36)
    with node('door', (0, 12, 100)):
        box(-W/2, W/2, -22, 20, 104, H-35, 'white-enamel', 3, 3)
        ob = box(-W/2+.0, W/2-.0, -24, -10, 706, H-36, 'gloss-white', 3, 3)
        cut(ob, ext(rr(230, 40, 16, 6, 0, 778), -40, -14, 'black-gap', axis='y', b=0))
        ext(rr(228, 38, 15, 6, 0, 778), -14.5, -13, 'dark-plastic', axis='y', b=0)
        im, d = canvas(1400, 200); F = font(34, True)
        for i, s in enumerate(('ECO 50', 'AUTO', 'QUICK 30', 'HEAVY 70')): d.text((90+190*i, 150), s, font=F, fill=INK, anchor='mm'); d.ellipse((76+190*i, 60, 104+190*i, 88), outline=INK, width=4)
        decal(im, (0, -24, 728), 490, 70)
        ext(rr(70, 30, 3, 4, 214, 730), -24.6, -15, 'black-glass', axis='y', b=.4); im, d = canvas(350, 150); art.seven(d, 60, 32, '1:45', 84, RED); decal(im, (214, -24.6, 730), 70, 30, glow=2.2)
        for x in (-262, 270):  lathe([(0, 0), ((8, 0), .3), ((8, -2.6), .6), (0, -2.8)], 'grey-plastic', at=(x, -24, 778), axis='y', n=28, r=.3)
        ext(rr(540, 660, 14, 5, 0, 460), 19, 23, 'steel', axis='y', b=1)
        ext(rr(150, 90, 10, 5, 0, 520), 22, 32, 'grey-plastic', axis='y', b=2, seg=3); ext(rr(74, 66, 6, 5, -26, 520), 31, 36, 'dark-plastic', axis='y', b=2, seg=3)
    box(-W/2+4, W/2-4, 50, 60, 24, 100, 'white-enamel', 1)


def _washer(dryer=False):
    W, D, H = 598, 560, 848; zc = 420 if not dryer else 440
    feet((-240, 240), (60, 500), 14, 22)
    b = box(-W/2, W/2, 0, D, 12, H-22, 'white-enamel', 5, 4)
    R = 172
    cut(b, ext(circ(R+8, 72, 0, zc), -9, 500, 'black-gap', axis='y', b=0))
    b.sub = 120
    # front sheet: rings round the door that open out to the rectangle, so its shadow falls evenly
    x1, za, zb = W/2-5, 18-zc, H-27-zc; A = [2*math.pi*i/96 for i in range(96)]
    edge = [min(x1/max(abs(math.cos(a)), 1e-6), (zb if math.sin(a) > 0 else -za)/max(abs(math.sin(a)), 1e-6)) for a in A]
    loft([[((r+(e-r)*t)*math.cos(a), -.3, zc+(r+(e-r)*t)*math.sin(a)) for a, e in zip(A, edge)] for r, t in ((R+8, 0), (R+14, 0), (R+24, 0), (R+38, 0), (R+55, 0), (R+55, .33), (R+55, .66), (R+55, 1))], 'white-enamel', cap=(False, False), uv='box', smooth=30)
    if np.cross(last().V[last().T[0, 1]]-last().V[last().T[0, 0]], last().V[last().T[0, 2]]-last().V[last().T[0, 0]])[1] > 0: last().flip()
    last().sub = 0
    box(-W/2, W/2, -8, D, H-24, H, 'white-enamel', 5, 4)
    # rubber boot and drum
    lathe([((R+8, 1), 1), ((R-2, 3), 3), ((R-14, 16), 6), ((R-6, 32), 6), ((R-18, 46), 5), ((R-14, 60), 2)], 'grey-rubber', at=(0, 0, zc), axis='y', n=96, r=1); last().flip()
    ob = lathe([((R-18, 58), 1), ((R-10, 62), 3), ((236, 70), 10), ((240, 372), 22), ((196, 392), 8), ((150, 392), 5), ((138, 384), 5), ((92, 384), 5), ((80, 392), 5), ((58, 392), 4), ((50, 380), 5), (0, 378)], 'steel-bright', at=(0, 0, zc), axis='y', n=96, r=2, smooth=50); ob.flip()
    with node('drum', (0, 200, zc)):
        for i in range(3):
            a = 120*i+20; o = loft([[(x, y, 0) for x, y in rr(66, 280, 20, 5, 0, 225)], [(x, y, 26) for x, y in rr(38, 262, 16, 5, 0, 225)], [(x, y, 44) for x, y in rr(20, 244, 9, 5, 0, 225)]], 'grey-plastic', smooth=60); move(o, (0, 0, -238)); move(o, (0, 0, zc), rot=('Y', a))
        for i in range(36):
            for j in range(9):
                a = math.radians(i*10+(j % 2)*5)
                y = 100+j*32; o = lathe([(0, 0), (2.6, 0)], 'black-gap', at=(0, y, -235.6-4*(y-70)/302), n=6); move(o, (0, 0, zc), rot=('Y', i*10+(j % 2)*5))
        for k, m in ((174, 48), (160, 48), (124, 36), (106, 30)):          # drain holes in the back plate
            for i in range(m):
                a = 2*math.pi*(i+(k in (160, 106))*.5)/m; lathe([(0, 0), (2.8, 0)], 'black-gap', at=(k*math.cos(a), (391.6 if k > 140 else 383.6), zc+k*math.sin(a)), axis='y', n=6)
    with node('door', (-R-28, -10, zc)):
        O = R+30
        lathe([((R-20, 2), 2), ((O, 2), 2), ((O, -14), 5), ((O-9, -27), 8), ((R-14, -30), 6), ((R-24, -20), 4), ((R-20, 2), 1)], 'steel-bright' if not dryer else 'gloss-white', at=(0, 0, zc), axis='y', n=112, r=1, smooth=50)
        # deep glass bowl
        lathe([((R-20, -17), 2), ((90, -22), 60), (0, -24), (0, -20), ((90, -18), 60), ((R-24, -12), 5), ((R-30, 30), 12), ((R-52, 62), 26), (0, 70), (0, 66), ((R-54, 58), 24), ((R-34, 28), 10), ((R-26, -8), 4), ((R-20, -17), 1)] if not dryer else [((R-20, -17), 2), (0, -20), (0, -16), ((R-20, -13), 1), ((R-20, -17), 1)], 'glass' if not dryer else 'tint-glass', at=(0, 0, zc), axis='y', n=80, r=3, smooth=50)
        ext(rr(30, 96, 10, 6, O-15, zc), -34, -20, 'dark-plastic' if not dryer else 'grey-plastic', axis='y', b=4, seg=4)
        for z in (zc-34, zc+34): box(-O-16, -O+14, -12, 2, z-13, z+13, 'white-plastic', 3, 3)
    # fascia
    z0, z1 = 712, H-26; zm = (z0+z1)/2
    box(-W/2, W/2, -8, 4, z0, z1, 'white-enamel', 4, 4)
    dx = 0
    decal(art.dial(700, 14, 0, 334, INK, ['OFF', 'COTTON', 'ECO', 'MIX', '60', '40', '30', 'WOOL', 'SILK', 'SPORT', 'DARK', 'RINSE', 'SPIN', 'DRAIN'] if not dryer else ['OFF', 'COTTON', 'IRON', 'EXTRA', 'MIX', 'TOWEL', 'BED', 'WOOL', 'SHIRT', 'SPORT', 'BABY', 'WARM', 'COOL', 'TIME'], r=.33, fs=.036), (dx, -8, zm), 100, 100)
    with node('programme-knob', (dx, -8, zm)): knob(dx, zm, -8, 26, 22, 'steel-bright', a=48)
    if not dryer:
        with node('detergent-drawer', (-200, -8, zm)): box(-W/2+16, -98, -12, -4, z0+12, z1-10, 'gloss-white', 3, 3); ob = ext(rr(110, 22, 10, 6, -190, z0+32), -14, -9, 'grey-plastic', axis='y', b=2, seg=3); box(-W/2+26, -108, -4, 220, z0+18, z1-22, 'white-plastic', 2)
    else:
        with node('water-tank', (-200, -8, zm)): box(-W/2+16, -98, -12, -4, z0+12, z1-10, 'gloss-white', 3, 3); ext(rr(110, 22, 10, 6, -190, z0+32), -14, -9, 'grey-plastic', axis='y', b=2, seg=3)
    ext(rr(178, 52, 4, 4, 186, zm+8), -8.8, -2, 'black-glass', axis='y', b=.5)
    im, d = canvas(890, 260); art.seven(d, 80, 60, '1:28' if not dryer else '0:50', 120, ICE); F = font(34, True)
    for i, s in enumerate(('40 °C', '1400 RPM', 'READY 14:20') if not dryer else ('CUPBOARD DRY', 'GENTLE', 'READY 15:05')): d.text((470, 72+i*56), s, font=F, fill=PALE, anchor='lm')
    decal(im, (186, -8.8, zm+8), 178, 52, glow=2)
    for i in range(5):
        with node(f'button-{i+1}', (112+37*i, -8, z0+17)): ext(rr(27, 9, 4, 4, 112+37*i, z0+17), -10, -6, 'grey-plastic' if i < 4 else 'steel-bright', axis='y', b=1, seg=3)
    # service flap and plinth
    with node('service-flap', (200, 0, 60)): ext(rr(130, 78, 8, 5, 200, 82), -2.4, 2, 'white-plastic', axis='y', b=1.5, seg=3); box(180, 220, -3, 0, 114, 119, 'grey-plastic', 1)
    box(-W/2+3, W/2-3, 4, 12, 13, 14, 'white-enamel', 0)
    plug_lead([(220, D-3, 700), (230, D+26, 640), (236, D+30, 120), (260, D+44, 5), (330, D+60, 4)], 4)
    if not dryer: tube([(-180, D-3, 780), (-180, D+30, 760), (-190, D+34, 300), (-210, D+40, 60)], 11, 'grey-rubber', bend=40, n=16)
    else:
        for i in range(12): box(-236+i*17, -226+i*17, -.6, 1, 60, 132, 'grey-plastic', 0)


def washing_machine(): _washer()
def tumble_dryer(): _washer(True)


MODELS = {
    'fridge-freezer': (fridge_freezer, 'Steel fridge freezer', 'fridge freezer refrigerator steel appliance'),
    'american-fridge': (american_fridge, 'Side-by-side fridge with dispenser', 'fridge freezer refrigerator american side-by-side ice water'),
    'retro-fridge': (retro_fridge, 'Cream retro fridge', 'fridge refrigerator retro vintage cream enamel'),
    'wine-cooler': (wine_cooler, 'Under-counter wine cooler', 'wine cooler fridge bottles glass'),
    'chest-freezer': (chest_freezer, 'Chest freezer', 'freezer chest white appliance utility'),
    'dishwasher': (dishwasher, 'White dishwasher', 'dishwasher appliance rack white'),
    'washing-machine': (washing_machine, 'Front-loading washing machine', 'washer laundry washing machine drum appliance'),
    'tumble-dryer': (tumble_dryer, 'Tumble dryer', 'dryer laundry tumble appliance'),
}
