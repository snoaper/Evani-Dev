"""Countertop appliances."""
import math
from PIL import ImageDraw
from kit import *
from kit import _between
from kit import _nodes
import art
from art import canvas, font, text
from m_cooking import ICE, INK, PALE, RED

SE = [(math.copysign(abs(math.cos(t))**.72, math.cos(t)), math.copysign(abs(math.sin(t))**.72, math.sin(t))) for t in [2*math.pi*i/28 for i in range(28)]]


def _curve(P, n):
    """A smooth curve near a control line: a clamped quadratic B-spline sampled evenly."""
    Q = [np.array(p, float) for p in P]; out = []
    M = [Q[0]]+[(a+b)/2 for a, b in zip(Q[1:-1], Q[2:-1])]+[Q[-1]]
    for i, c in enumerate(Q[1:-1]):
        for t in np.linspace(0, 1, 24, endpoint=False): out.append((1-t)**2*M[i]+2*t*(1-t)*c+t*t*M[i+1])
    out = np.array(out+[Q[-1]]); s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(out, axis=0), axis=1))]; q = np.linspace(0, s[-1], n)
    return [tuple(float(np.interp(v, s, out[:, k])) for k in range(3)) for v in q]


def grip(P, w, t, mat, bend=30, swell=.12, nb=9, **k):
    """A moulded handle: flattened round section, fuller in the middle. w is across x-y, t in the bend plane."""
    p = _curve(P, 40) if bend else P; L = len(p)
    return tube(p, [1+swell*math.sin(math.pi*i/(L-1)) for i in range(L)], mat, sect=[(a*t, b*w) for a, b in SE], **k)


def spouted(R, zs, push, half, n=120, inset=0, at=180, sharp=1.5, z0=.6):
    """Rings of a round body whose wall swells into a pouring lip near the top."""
    lo, hi = zs[0], zs[-1]; out = []
    for z in zs:
        t = (z-lo)/(hi-lo); p = push*max(0, (t-z0)/(1-z0))**sharp; row = []
        for j in range(n):
            a = 2*math.pi*j/n; d = abs((a-math.radians(at)+math.pi) % (2*math.pi)-math.pi); w = max(0, 1-d/half); w = w*w*(3-2*w)
            r = R(z)+p*w-inset; row.append((r*math.cos(a), r*math.sin(a), z+p*.10*w))
        out.append(row)
    return out


def jug_kettle():
    trim = 'black-plastic'; n = 120
    lathe([(0, 2), (84, 2), ((86, 2), 1.5), ((86, 13), 4), ((74, 20), 2), (0, 20)], trim, n=96)
    for a in (30, 150, 270): lathe([(0, 0), (8, 0), (8, 2.4), (0, 2.4)], 'grey-rubber', at=(66*math.cos(math.radians(a)), 66*math.sin(math.radians(a)), 0), n=20)
    plug_lead([(60, 60, 8), (120, 110, 6), (190, 120, 3.6), (250, 175, 3.6)])
    R = lambda z: 80-17*(z-24)/196+3*math.sin(math.pi*(z-24)/196)
    with node('jug', (0, 0, 22)):
        lathe([(0, 22), ((79.5, 22), 1.5), ((81.5, 24), 1), ((81.5, 34), 2), (79, 36.5), (0, 36.5)], trim, n=n)
        zs = [36]+[36+i*7.08 for i in range(1, 27)]
        o = spouted(R, zs, 26, .5, n); inn = spouted(R, zs, 26, .5, n, inset=2)
        lip = [[tuple(np.array(a)*(1-f)+np.array(b)*f+np.array((0, 0, u))) for a, b in zip(o[-1], inn[-1])] for f, u in ((.15, .7), (.5, 1), (.85, .7))]
        loft(o+lip+inn[:-9:-1]+[[(p[0]*.5, p[1]*.5, p[2]) for p in inn[-8]]], 'steel', smooth=50)
        for (w, h), m, off in (((9, 78), trim, 1.4), ((5.6, 71), 'gloss-black', 1.9)):        # level window
            P = rr(w*2, h*2, w*.96, 10); rows = []
            P = [(a[0]+(b[0]-a[0])*j/k, a[1]+(b[1]-a[1])*j/k) for a, b in zip(P, P[1:]+P[:1]) for k in [max(1, int(abs(b[1]-a[1])//8))] for j in range(k)]
            for dd, s in ((-3, 1), (off-.5, 1), (off, .93)):
                rows.append([((R(122+pz)+dd)*math.sin(px*s/80), -(R(122+pz)+dd)*math.cos(px*s/80), 122+pz*(1 if s == 1 else .99)) for px, pz in P])
            loft(rows, m, cap=(False, True), smooth=60)
        im, d = canvas(120, 1100, (0, 0, 0, 0))
        for i, s in enumerate(('0.5', '0.75', '1.0', '1.25', '1.5', '1.7')):
            y = 1000-i*180; d.rectangle((84, y, 120, y+6), fill=PALE); d.text((78, y+3), s, font=font(38, True), fill=PALE, anchor='rm')
        grip([(57, 0, 207), (92, 0, 213), (126, 0, 200), (129, 0, 150), (120, 0, 96), (100, 0, 64), (74, 0, 58)], 12, 9.4, trim, 30)
        with node('lid', (52, 0, 218), 'jug'):
            lathe([(0, 212), (57.5, 212), ((59.6, 215), .8), ((59.6, 221), 2.4), ((44, 227.5), 14), (0, 229.5)], trim, n=n, r=.8)
            ext(rr(22, 34, 6, 6, 52, 0), 218, 230, trim, b=2.5, seg=3); lathe([(0, 228), ((8.6, 228), .4), ((8.6, 231), .8), (0, 231.6)], 'steel-bright', n=40)
        with node('switch', (121, 0, 82), 'jug'):
            o = [ext(rr(26, 20, 5, 5), 2, 13, trim, b=2.4, seg=3), lathe([(0, 13), (2.2, 13), (2.2, 13.4), (0, 13.5)], 'led-blue', n=16)]; move(o, (112, 0, 74), rot=('Y', 118))


def stove_kettle():
    """Enamelled whistling kettle for the hob."""
    n = 96
    lathe([(0, 0), ((88, 0), 3), ((106, 9), 14), ((110, 40), 40), ((98, 86), 46), ((62, 122), 34), ((47, 128), 3), ((44, 128), 1), (44, 124), (0, 124)], 'red-enamel', n=n, smooth=60)
    lathe([(0, -.0), (84, .0), (84, .6), (0, .6)], 'steel', n=64) if 0 else None
    lathe([((108.6, 44), .1), ((111, 44), .4), ((111, 46), .4), ((108.6, 46), .1), ((108.6, 44), .1)], 'steel-bright', n=n) if 0 else None
    with node('lid', (0, 0, 128)):
        lathe([(0, 127.4), ((49, 127.4), .5), ((50.5, 129.5), 1.4), ((44, 134), 6), ((20, 141), 20), (0, 142.5)], 'red-enamel', n=72); lathe([(0, 142), ((5, 142), 0), ((5, 149), 1), ((14, 154), 4), ((14, 160), 4), ((8, 165), 4), (0, 166)], 'black-plastic', n=40)
    # spout with hinged whistle
    tube([(-88, 0, 62), (-112, 0, 82), (-132, 0, 112), (-140, 0, 124)], [23, 18.5, 15, 14.4], 'red-enamel', n=36, bend=30, smooth=60)
    d = np.array((-8, 0, 12.)); d /= np.linalg.norm(d); a = math.degrees(math.atan2(d[0], d[2]))
    o = lathe([((15.6, -3), .4), ((15.6, 3), 1), ((13, 3), 1), ((13, -3), .4), ((15.6, -3), .4)], 'steel-bright', n=40); move(o, (-140, 0, 124), rot=('Y', a))
    with node('whistle', (-128, 0, 134)):
        o = [lathe([(0, 3.4), ((16, 3.4), .6), ((16, 9), 3), ((8, 14), 5), (0, 15)], 'black-plastic', n=40), lathe([(0, 15), (2.4, 15.05)], 'black-gap', n=12)]; move(o, (-140, 0, 124), rot=('Y', a))
    # bail handle
    with node('handle', (0, 0, 118)):
        P = [(-62, 0, 118), (-72, 0, 160), (-58, 0, 208), (0, 0, 226), (58, 0, 208), (72, 0, 160), (62, 0, 118)]
        p = _curve([(-62, 0, 118), (-84, 0, 172), (-52, 0, 232), (52, 0, 232), (84, 0, 172), (62, 0, 118)], 64); tube(p, 1, 'steel-bright', sect=[(2.2*x, 8*y) for x, y in SE], smooth=60)
        q = [x for x in p if x[2] > 196]; grip(q, 12.5, 8.5, 'black-plastic', 0, .15)
        for s in (-1, 1):
            o = ext(rr(26, 24, 6, 5), 0, 3, 'steel-bright', b=.8); move(o, (s*62, 0, 119), rot=('Y', s*48)); o = lathe([(0, 2), ((4.4, 2.6), .1), ((3.6, 5), 1.5), (0, 5.6)], 'steel-bright', n=20); move(o, (s*62, 0, 119), rot=('Y', s*48))


def gooseneck_kettle():
    m = 'black-metal'
    lathe([(0, 2), ((78, 2), 1), ((80, 5), 2), ((80, 22), 3), ((70, 25), 2), (0, 25)], 'black-plastic', n=96)
    lathe([(0, 0), (70, 0), (70, 2.4), (0, 2.4)], 'rubber', n=48)
    box(-36, 36, -96, -60, 2, 24, 'black-plastic', 5, 4)
    im, d = canvas(360, 120); w = art.seven(d, 60, 22, '96', 74, ICE); d.text((w+8, 20), '°C', font=font(34, True), fill=ICE); decal(im, (0, -96, 13), 52, 17, glow=2)
    plug_lead([(40, 66, 8), (70, 130, 5), (150, 160, 3.6), (230, 170, 3.6)])
    with node('kettle', (0, 0, 27)):
        lathe([(0, 27), ((72, 27), 2), ((75, 32), 3), ((69, 90), 60), ((54, 140), 8), ((47, 145), 2), ((44, 145), .6), (44, 141), (0, 141)], m, n=96, smooth=50)
        P = [(-62, 0, 52), (-104, 0, 52), (-112, 0, 108), (-128, 0, 146), (-150, 0, 152), (-164, 0, 143)]
        tube(P, [13, 12, 8.4, 6.6, 6, 5.8], m, bend=26, nb=9, n=28)
        with node('lid', (0, 0, 145), 'kettle'):
            lathe([(0, 143), ((46, 143), .5), ((47.4, 146), 1.2), ((40, 149), 5), (0, 151)], m, n=72); lathe([(0, 150), (4, 150), (4, 158), ((13, 160), 2), ((13, 168), 2), (0, 169)], 'walnut', n=40)
        grip([(46, 0, 128), (84, 0, 134), (128, 0, 122), (120, 0, 78), (112, 0, 50)], 11, 8, 'walnut', 26); tube([(50, 0, 128), (70, 0, 131.5)], 5, 'steel-bright', n=20) if 0 else None


def _slots(xs, y0, y1, z, w): return [ext(rr(w, y1-y0, w*.4, 5, x, (y0+y1)/2), z-128, z+9, 'black-gap', b=0) for x in xs]


def _toaster(W, D, H, mat, slots, trim, levers, retro):
    """Slots run left to right in y; the control end faces the front."""
    z0 = 12; e = 4.2 if retro else 6.5; n = 22
    feet((-W/2+34, W/2-34), (-D/2+36, D/2-36), 9, 11)
    loft([ring(W-g, D-g, 0, z, n, 0, 0, e=e) for g, z in ((16, 6), (10, 8), (10, z0+4))], 'black-plastic')
    prof = ((0, z0+2), (0, H-40), (2, H-24), (8, H-12), (18, H-4.5), (30, H-1), (44, H)) if retro else ((0, z0+2), (0, H-22), (1.6, H-13), (6, H-5.5), (13, H-1.4), (20, H))
    R = [ring(W-2*g, D-2*g, 0, z, n, 0, 0, e=e) for g, z in prof]
    R.insert(1, ring(W, D, 0, (z0+H)/2, n, 0, 0, e=e))
    o = loft(R, mat, smooth=60)
    tw = 30
    cut(o, *_slots(slots, -D/2+44, D/2-44, H, tw)); o.smooth = 50
    for x in slots:
        y0, y1 = -D/2+44, D/2-44
        cut(ext(rr(tw+9, y1-y0+9, 13, 6, x, 0), H-1, H+1.6, 'steel-bright' if not retro else 'chrome', b=.7), ext(rr(tw-1, y1-y0-1, 11, 6, x, 0), H-9, H+9, 'black-gap', b=0))
        recess_ = tub([[(p[0], p[1], z) for p in rr(tw-.6, y1-y0-.6, 11, 5, x, 0)] for z in (H-.6, H-60, H-126)], 'steel')
        for s in (-1, 1):                                             # guard wires and heating ribbon
            for i in range(11):
                y = y0+10+(y1-y0-20)*i/10; tube([(x+s*11, y, H-4), (x+s*8.5, y, H-24), (x+s*8.5, y, H-124)], .9, 'chrome', n=5)
            box(x+s*13.6-.4, x+s*13.6+.4, y0+8, y1-8, H-120, H-20, 'mica', 0)             # mica card wound with flat ribbon
            for i in range(11): box(x+s*13-.25, x+s*13+.25, y0+10, y1-10, H-26-i*8.5, H-24.4-i*8.5, 'zinc', 0)
        with node('carriage' if 'carriage' not in _nodes else 'carriage-2', (x, 0, H-70)): box(x-5, x+5, y0+4, y1-4, H-112, H-110, 'steel-bright', .4)
    yf = -D/2
    for i, x in enumerate(levers):
        ext(rr(7, H*.42, 3.4, 5, x, H*.60), yf-.6, yf+6, 'black-gap', axis='y', b=0)
        with node(f'lever-{i+1}', (x, yf, H*.76)): box(x-2, x+2, yf-10, yf, H*.76-6, H*.76+6, 'steel-dark', .4); ext(rr(38, 15, 6 if not retro else 7.4, 6, x, H*.76), yf-23, yf-9, trim, axis='y', b=3, seg=4)
        im = art.dial(384, 7, -135, 135, INK if mat != 'black-steel' else PALE, ['1', '2', '3', '4', '5', '6', '7'], r=.36, fs=.09); decal(im, (x, yf-.2, 52), 54, 54)
        with node(f'browning-{i+1}', (x, yf, 52)): knob(x, 52, yf-.2, 14, 16, trim)
        for j, s in enumerate((-1, 1)):
            with node(f'button-{i*2+j+1}', (x+s*33, yf, 52)): lathe([(0, 1), ((7, 1), 0), ((7, -4), 1.4), (0, -4.4)], trim, at=(x+s*33, yf, 52), axis='y', n=32); lathe([(0, 0), (1.4, 0)], 'led-white', at=(x+s*33, yf-4.6, 52), axis='y', n=12)
    ext(rr(W*.55, 5, 2, 4, 0, 17), yf+2, yf+9, 'black-gap', axis='y', b=0)
    plug_lead([(30, D/2-4, 24), (50, D/2+40, 12), (90, D/2+70, 3.6), (160, D/2+84, 3.6)])


def toaster(): _toaster(172, 296, 188, 'steel', (-29, 29), 'black-plastic', (0,), False)
def retro_toaster(): _toaster(318, 316, 200, 'sage-enamel', (-108, -46, 46, 108), 'chrome', (-77, 77), True)


def stand_mixer():
    mat = 'cream-enamel'; n = 14
    # base foot
    loft([ring(w, d, 0, z, n, 0, cy, e=3.2) for w, d, z, cy in ((216, 336, 6, 0), (224, 344, 9, 0), (224, 344, 22, 0), (218, 338, 30, 0), (200, 322, 35, 0), (150, 270, 37, 0))], mat, smooth=60)
    feet((-74, 74), (-128, 130), 8, 12)
    lathe([(0, 36), ((62, 36), .5), ((62, 42), 1.5), ((56, 43), 1), ((56, 39), 1), (0, 39)], 'steel', at=(0, -78, 0), n=72)
    # column
    loft([ring(w, d, 0, z, n, 0, cy, e=2.8) for w, d, z, cy in ((150, 130, 32, 96), (134, 112, 44, 100), (122, 100, 70, 103), (114, 94, 130, 105), (112, 96, 190, 104), (108, 108, 222, 100), (98, 104, 250, 98), (88, 92, 276, 96))], mat, smooth=60)
    with node('head', (0, 104, 246)):
        R = []
        for y, w, h, cz in ((172, 40, 40, 292), (168, 72, 70, 292), (156, 98, 96, 292), (130, 116, 112, 293), (70, 126, 120, 295), (0, 128, 120, 297), (-60, 124, 116, 298), (-110, 114, 106, 299), (-140, 100, 92, 299), (-152, 82, 76, 299)):
            m = 4*(n+1); R.append([(w/2*math.copysign(abs(math.cos(t))**(2/2.5), math.cos(t)), y, cz+h/2*math.copysign(abs(math.sin(t))**(2/2.5), math.sin(t))) for t in [2*math.pi*i/m for i in range(m)]])
        loft(R, mat, smooth=60)
        lathe([(0, -166), ((22, -166), 2), ((26, -158), 3), ((38, -156), 2), ((38, -148), 1), (0, -148)], 'chrome', at=(0, 0, 299), axis='y', n=56)
        Q = _between(np.array(R, float), True); Q = [(q[:, 0].max()-.3, q[0, 1], 295) for q in Q if -134 < q[0, 1] < 140]      # trim strip lying on the side of the head
        for s in (-1, 1): tube([(s*x, y, z) for x, y, z in Q], 1, 'chrome', sect=[(3.4*math.cos(t), 1.6*math.sin(t)) for t in [2*math.pi*i/14 for i in range(14)]], b=1, seg=3, smooth=60)
        lathe([(0, 232), ((30, 232), 2), ((38, 238), 3), ((42, 252), 2), (0, 256)], 'steel', at=(0, -78, 0), n=56); lathe([(0, 214), ((8, 214), 1), ((8, 234), 0), (0, 234)], 'steel-bright', at=(0, -46, 0), n=28)
        with node('beater', (0, -46, 218), 'head'):
            P = fillet([(0, -46, 206), (58, -46, 188), (54, -46, 118), (0, -46, 84), (-54, -46, 118), (-58, -46, 188)], 26, 6, True)
            tube(P, 1, 'aluminium', closed=True, sect=[(4*x, 5.6*y) for x, y in SE], smooth=60)
            tube([(0, -46, 226), (0, -46, 86)], [8, 5], 'aluminium', n=20)
            for z, w in ((166, 55), (132, 52)): tube([(-w, -46, z+8), (0, -46, z-14), (w, -46, z+8)], 1, 'aluminium', sect=[(3.4*x, 5*y) for x, y in SE], bend=20)
        with node('head-lock', (64, 60, 262), 'head'): lathe([(0, 52), (6, 52), (6, 63), ((10, 64), 1), ((10, 73), 2), (0, 73.5)], 'black-plastic', at=(0, 62, 276), axis='x', n=32)
    with node('speed-lever', (-64, 40, 268)):
        ext(rr(60, 9, 4, 5, 36, 268), -65.5, -60, 'black-gap', axis='x', b=0); lathe([(0, -61), (4, -61), (4, -72), ((9, -73), 1), ((9, -82), 3), (0, -82.6)], 'black-plastic', at=(0, 24, 268), axis='x', n=32)
    with node('bowl', (0, -78, 40)):
        lathe([(0, 40), ((54, 40), 1), ((56, 46), 1), ((58, 48), 1), ((84, 66), 30), ((103, 128), 60), ((108, 184), 2), ((111, 185), .8), ((111, 187.4), .8), ((106.4, 187), .6), ((101.4, 128), 60), ((82, 68), 30), ((52, 50), 14), (0, 49)], 'steel-bright', at=(0, -78, 0), n=112, smooth=50)
        grip([(103, -78, 172), (150, -78, 178), (152, -78, 106), (92, -78, 90)], 10, 4, 'steel-bright', 26, 0)
    plug_lead([(50, 160, 20), (90, 220, 8), (150, 250, 3.6), (230, 256, 3.6)])


def blender():
    n = 18
    loft([ring(w, w, 0, z, n, 0, 0, e=e) for w, z, e in ((186, 8, 4), (196, 11, 4), (196, 30, 4), (184, 70, 3.8), (160, 118, 3.4), (146, 146, 3), (138, 154, 2.8), (118, 157, 2.6))], 'black-plastic', smooth=60)
    feet((-70, 70), (-70, 70), 9, 12)
    f = 90.5
    im = art.dial(512, 6, -120, 120, INK, ['0', '1', '2', '3', '4', '5'], r=.36, fs=.10)
    o = lathe([(0, 0), ((36, 0), .4), ((36, -4), 1.2), (0, -4)], 'steel', axis='y', n=72); q = decal(im, (0, -4, 0), 70, 70)
    with node('speed-knob', (0, -f+2, 62)): k = len(_nodes['speed-knob']['objs']); knob(0, 0, -4, 17, 20, 'steel-bright', a=-120); g = _nodes['speed-knob']['objs']
    move([o, q]+g, (0, -f+4, 60), rot=('X', -8))
    with node('jug', (0, 0, 158)):
        lathe([(0, 156), ((54, 156), 1), ((60, 160), 2), ((61, 182), 3), ((56, 190), 2), (0, 190)], 'dark-plastic', n=72)
        def rg(w, z, sp=0): return [(x-(sp*max(0, 1-abs(y)/20)**2 if x < 0 else 0), y, zz) for x, y, zz in ring(w, w, 0, z, n, 0, 0, e=3.2)]
        loft([rg(106, 190), rg(110, 192), rg(120, 240), rg(132, 300), rg(144, 360), rg(152, 396, 5), rg(156, 408, 13), rg(155, 410, 13), rg(149, 408, 12), rg(145, 394, 4), rg(138, 360), rg(126, 300), rg(114, 240), rg(104, 197), rg(60, 195)], 'glass', smooth=60)
        grip([(60, 0, 380), (118, 0, 384), (124, 0, 300), (102, 0, 226), (54, 0, 220)], 12, 9, 'dark-plastic', 26)
        lathe([(0, 194), ((14, 194), 1), ((10, 206), 3), (0, 208)], 'steel-bright', n=32)
        for i in range(4):
            o = ext([(-6, 0), (6, 0), (4, 34), (-1, 39)], -.7, .7, 'steel-bright', b=.3); move(o, rot=('X', 34 if i % 2 else -14)); move(o, (0, 0, 206), rot=('Z', i*90))
        im, d = canvas(260, 900)
        for i, s in enumerate(('300', '600', '900', '1200', '1500')): y = 800-i*165; d.rectangle((0, y, 70, y+7), fill=PALE); d.text((86, y+3), s, font=font(52, True), fill=PALE, anchor='lm')
        o = decal(im, (0, 0, 0), 45, 156); move(o, rot=('X', 7.6)); move(o, (6, -65.6, 296))
        with node('lid', (0, 0, 408), 'jug'):
            loft([ring(w, w, 0, z, n, 0, 0, e=3.2) for w, z in ((136, 398), (142, 402), (142, 410), (158, 411), (160, 414), (158, 420), (146, 425), (70, 427))], 'black-plastic', smooth=40)
            lathe([((26, 426), .4), ((30, 428), 1), ((26, 446), 2), ((23, 446), 1), ((24, 430), 1), (0, 430), (0, 426)], 'clear-plastic', n=48)
    plug_lead([(50, 88, 16), (80, 130, 6), (150, 160, 3.6), (240, 150, 3.6)])


def food_processor():
    n = 16
    loft([ring(w, d, 0, z, n, 0, cy, e=e) for w, d, z, cy, e in ((206, 236, 8, 0, 4.5), (216, 246, 11, 0, 4.5), (216, 246, 60, 0, 4.5), (212, 240, 92, 0, 4.4), (198, 224, 112, 0, 4), (180, 206, 118, 0, 3.6), (120, 140, 119, 0, 3))], 'steel', smooth=60)
    feet((-80, 80), (-90, 90), 9, 13)
    ext(rr(200, 60, 12, 6, 0, 54), -125, -118, 'gloss-black', axis='y', b=2.5, seg=4)
    im, d = canvas(1000, 300)
    for i, s in enumerate(('OFF', 'LOW', 'HIGH', 'PULSE')): d.text((130+246*i, 235), s, font=font(40, True), fill=PALE, anchor='mm')
    decal(im, (0, -125, 54), 200, 60)
    for i in range(4):
        with node(f'button-{i+1}', (-74+49.2*i, -125, 62)): ext(rr(34, 20, 5, 5, -74+49.2*i, 62), -129, -122, 'steel-bright' if i else 'red-enamel', axis='y', b=1.6, seg=3)
    lathe([(0, 117), ((14, 117), .5), ((14, 134), 2), (0, 135)], 'dark-plastic', n=40)
    with node('bowl', (0, 0, 122)):
        lathe([((22, 130), 1), ((90, 126), 3), ((96, 132), 6), ((99, 258), 2), ((102, 259), .5), ((102, 263), .6), ((95.6, 262), .5), ((92.6, 134), 6), ((24, 133), 2), ((19, 190), 2), ((16, 190), 1), ((19, 130), 1), ((22, 130), 1)], 'clear-plastic', n=96)
        lathe([((88, 119.5), 1), ((97, 119.5), 1), ((98, 127), 2), ((88, 126.4), 1), ((88, 119.5), 1)], 'dark-plastic', n=96)
        grip([(96, 0, 244), (146, 0, 240), (144, 0, 160), (94, 0, 142)], 12, 9, 'dark-plastic', 26)
        with node('blade', (0, 0, 136), 'bowl'):
            lathe([(0, 136), ((17, 136), 0), ((22, 138), 1), ((21, 196), 4), ((12, 204), 3), (0, 205)], 'white-plastic', n=40)
            for i, z in enumerate((142, 158)):
                P = [(18, -9), (44, -15), (72, -10), (88, 4), (68, 6), (42, 5), (18, 9)]; o = ext(P, z, z+1.4, 'steel-bright', b=.3); move(o, rot=('Z', i*180))
        with node('lid', (0, 0, 262), 'bowl'):
            lathe([((95, 257), .5), ((95, 264), .4), ((104, 264), .6), ((104, 269), 1.4), ((90, 274), 6), (0, 276), (0, 273), ((88, 271), 5), ((92, 266), 2), ((92, 257), .5), ((95, 257), .5)], 'clear-plastic', n=96)
            loft([ring(w, d, r, z, 8, 10, 30) for w, d, r, z in ((84, 60, 26, 273), (80, 56, 25, 276), (78, 54, 25, 338), (84, 60, 27, 342), (84, 60, 27, 344), (76, 52, 24, 344), (73, 49, 23, 338), (73, 49, 23, 274))], 'clear-plastic', cap=(False, False), smooth=50)
            with node('pusher', (10, 30, 344), 'bowl'): loft([ring(w, d, r, z, 8, 10, 30) for w, d, r, z in ((66, 42, 20, 280), (69, 45, 21, 282), (69, 45, 21, 345), (86, 62, 28, 346), (86, 62, 28, 352), (76, 52, 24, 355))], 'dark-plastic', smooth=45)
    plug_lead([(50, 116, 20), (80, 170, 6), (150, 190, 3.6), (240, 190, 3.6)])


def espresso_machine():
    W, D, H = 300, 310, 330
    feet((-125, 125), (-110, 130), 12, 14)
    ext(fillet([(-10, 12), (D/2, 12), (D/2, H), (-D/2+36, H), (-D/2+36, 214), (-10, 214)], 6, 5, True), -W/2, W/2, 'steel', axis='x', b=3, seg=3)   # tower and head
    # drip tray
    o = box(-W/2, W/2, -D/2, -6, 12, 62, 'steel', 6, 4); cut(o, ext(rr(W-24, D/2-28, 8, 5, 0, -D/4-3), 40, 90, 'black-gap', b=0)); box(-W/2+12, W/2-12, -D/2+12, -18, 38, 42, 'dark-plastic', 0)
    with node('drip-grille', (0, -D/4, 58)):
        o = ext(rr(W-26, D/2-30, 7, 5, 0, -D/4-3), 57, 60, 'steel-bright', b=.7); cut(o, *[ext(rr(7, D/2-58, 3.4, 5, -112+i*16, -D/4-3), 40, 70, 'black-gap', b=0) for i in range(15)])
    y = -76
    lathe([(0, 178), ((33, 178), 1), ((40, 184), 2), ((41, 204), 2), ((46, 208), 2), (46, 216), (0, 216)], 'chrome', at=(-40, y, 0), n=72)
    with node('portafilter', (-40, y, 176)):
        lathe([(0, 148), ((22, 148), 6), ((36, 158), 4), ((37, 177), 1.6), (0, 177.6)], 'chrome', at=(-40, y, 0), n=64)
        for s in (-1, 1): tube([(-40+s*4, y, 152), (-40+s*13, y, 141), (-40+s*14, y, 128)], 5, 'chrome', bend=8, n=20)
        p = [(-40, y-34, 166), (-40, y-60, 165), (-40, y-164, 154)]; tube(p[:2], 7.5, 'chrome', n=28)
        q = np.linspace(0, 1, 16); tube([tuple(np.array(p[1])*(1-t)+np.array(p[2])*t) for t in q], [11, 11.6, 12.4, 13.6, 14.4, 14.4, 13, 9], 'black-plastic', n=32, smooth=60)
    # steam wand
    with node('steam-wand', (108, -92, 212)):
        lathe([(0, 200), ((11, 200), 4), ((11, 216), 0), (0, 216)], 'chrome', at=(108, -92, 0), n=36); tube([(108, -92, 206), (108, -104, 150), (110, -128, 90)], 4.6, 'chrome', bend=60, n=24); tube([(108, -99, 176), (109, -110, 138)], 7, 'rubber', n=24); lathe([(0, -10), ((3, -10), 1), ((6, 0), 1), (0, 1)], 'chrome', at=(110.3, -129, 90), n=24)
    # front panel
    yf = -D/2+36; zc = 276
    lathe([((33, 1), .5), ((33, -3), 1.2), ((29, -3), 1), ((28, 0), .4), (0, 0), (0, 1)], 'chrome', at=(-40, yf, zc), axis='y', n=72)
    im, d = canvas(560, 560, (0, 0, 0, 0)); d.ellipse((4, 4, 556, 556), fill=(240, 239, 234, 255))
    for i in range(17):
        a = math.radians(-135+270*i/16); r1 = 236; r0 = 205 if i % 4 == 0 else 220; d.line((280+r0*math.sin(a), 280-r0*math.cos(a), 280+r1*math.sin(a), 280-r1*math.cos(a)), fill=INK, width=6 if i % 4 == 0 else 3)
        if i % 4 == 0: d.text((280+170*math.sin(a), 280-170*math.cos(a)), str(i), font=font(46, True), fill=INK, anchor='mm')
    d.arc((60, 60, 500, 500), -90, -22, fill=(60, 150, 80, 255), width=14); d.text((280, 400), 'bar', font=font(44, True), fill=INK, anchor='mm')
    decal(im, (-40, yf, zc), 56, 56, lift=.4)
    with node('gauge-needle', (-40, yf-1.4, zc)): o = ext([(-1.1, -6), (1.1, -6), (.4, 21), (-.4, 21)], yf-1.6, yf-1, 'red-enamel', axis='y', b=0); move(o, rot=('Y', -100), about=(-40, 0, zc)) if 0 else move(o, (-40, 0, zc), rot=('Y', -110)); lathe([(0, 0), ((3, 0), .4), (3, -1.6), (0, -1.8)], 'gloss-black', at=(-40, yf-.8, zc), axis='y', n=20)
    for i, (x, t) in enumerate(((-118, 'power'), (30, 'single'), (66, 'double'))):
        with node('button-'+t, (x, yf, zc)):
            lathe([(0, 1), ((14, 1), 0), ((14, -2), 1), (0, -2)], 'chrome', at=(x, yf, zc), axis='y', n=48); lathe([(0, -1.6), ((11, -1.6), 0), ((11, -4.6), 1), (0, -5)], 'steel-bright', at=(x, yf, zc), axis='y', n=48)
            im, d = canvas(200, 200)
            if i == 0: d.arc((60, 65, 140, 145), -60, 240, fill=INK, width=12); d.line((100, 45, 100, 100), fill=INK, width=12)
            else:
                for k in range(i): x0 = 100+(k-(i-1)/2)*64; d.polygon([(x0-24, 70), (x0+24, 70), (x0+17, 130), (x0-17, 130)], outline=INK, width=9)
            decal(im, (x, yf-4.9, zc), 20, 20)
    with node('steam-knob', (112, yf, zc)): knob(112, zc, yf, 19, 24, 'black-plastic', mark='steel-bright')
    # cup rail, tank and tamped cup
    for z in (H+22,): tube([(-W/2+14, D/2-14, z), (-W/2+14, -D/2+52, z), (W/2-14, -D/2+52, z), (W/2-14, D/2-14, z)], 3, 'chrome', bend=14, n=16)
    for x in (-W/2+14, 0, W/2-14):
        for yy in ((-D/2+52,) if x == 0 else (-D/2+70, D/2-14)): tube([(x, yy, H-1), (x, yy, H+22)], 3, 'chrome', n=16)
    for i in range(12): box(-110+i*20, -101+i*20, -40, 110, H-.4, H+.25, 'black-gap', 0)
    with node('water-tank', (0, D/2, 40)): box(-110, 110, D/2, D/2+44, 40, H-10, 'tint-glass', 6, 4); box(-112, 112, D/2-1, D/2+46, H-14, H-4, 'black-plastic', 4, 3)
    plug_lead([(130, D/2-4, 40), (150, D/2+40, 14), (190, D/2+70, 3.6), (260, D/2+76, 3.6)])


def filter_coffee():
    W, D, H = 190, 250, 340
    loft([ring(W+a, D+a, r, z, 8, 0, 0) for a, r, z in ((-10, 24, 4), (0, 28, 7), (0, 28, 34), (-8, 25, 40), (-30, 16, 41))], 'black-plastic', smooth=50); feet((-66, 66), (-90, 90), 6, 11)
    lathe([(0, 40), ((66, 40), .5), ((67, 43), 1), ((60, 44.4), 1), (0, 44.4)], 'steel-dark', at=(0, -38, 0), n=72)
    box(-W/2+4, W/2-4, 42, D/2-4, 34, 300, 'black-plastic', 14, 5)
    # brew head
    loft([ring(w, d, r, z, 8, 0, cy) for w, d, r, z, cy in ((166, 206, 50, 232, -8), (178, 224, 54, 238, -8), (188, 240, 56, 262, -4), (190, 246, 56, 320, -1), (186, 242, 54, 332, -1), (172, 228, 48, 339, -1), (120, 170, 40, 341, -1))], 'black-plastic', smooth=60)
    for z in (296,): loft([ring(192, 248, 57, zz, 8, 0, -1) for zz in (z, z+3)], 'steel-bright', cap=(False, False))
    with node('lid', (0, 118, 333)): lathe([(0, 339), ((52, 339), .5), ((52, 344), 2), (0, 345)], 'dark-plastic', at=(0, -20, 0), n=64)
    ext(rr(112, 40, 8, 5, 0, 268), -128.6, -118, 'gloss-black', axis='y', b=1.5, seg=3)
    im, d = canvas(840, 300); art.seven(d, 60, 80, '7:42', 130, ICE)
    for i, s in enumerate(('BREW', 'TIMER')): d.text((660, 95+i*110), s, font=font(52, True), fill=PALE, anchor='mm')
    decal(im, (0, -128.6, 268), 112, 40, glow=1.6)
    with node('jug', (0, -38, 45)):
        lathe([(0, 45), ((54, 45), 6), ((66, 62), 16), ((69, 96), 30), ((56, 146), 24), ((49, 164), 6), ((53, 172), 3), ((51, 173), .6), ((46.8, 164), 6), ((53.6, 145), 24), ((66.4, 96), 30), ((63.4, 63), 16), ((53, 48), 5), (0, 47.6)], 'glass', at=(0, -38, 0), n=88, smooth=50)
        lathe([(0, 48), ((52.4, 48.4), 5), ((63, 63.4), 16), ((65.8, 96), 6), (65.2, 108), (0, 108)], 'coffee', at=(0, -38, 0), n=72)
        lathe([((51, 153), .4), ((53.6, 153), 1), ((52, 164), 2), ((50.4, 164), .4), ((51, 153), .4)], 'steel-bright', at=(0, -38, 0), n=72)
        lathe([(0, 172), ((52, 172), 1), ((53, 178), 2), ((30, 186), 12), (0, 188)], 'black-plastic', at=(0, -38, 0), n=72)
        o = grip([(52, 0, 160), (104, 0, 166), (104, 0, 96), (68, 0, 74)], 11, 7.5, 'black-plastic', 22); move(o, rot=('Z', -40)); move(o, (0, -38, 0))
        im, d = canvas(200, 420)
        for i in range(5): y = 370-i*78; d.rectangle((0, y, 60, y+6), fill=PALE); d.text((76, y+3), str(2+2*i), font=font(48, True), fill=PALE, anchor='lm')
        curved_decal(im, 68.6, 64, 128, -115, 12, at=(0, -38), lift=.8)
    plug_lead([(40, D/2-6, 24), (60, D/2+36, 8), (110, D/2+60, 3.6), (180, D/2+64, 3.6)])


def slow_cooker():
    n = 18; e = 2.3; W, D = 372, 262
    def rg(g, z): return ring(W-g, D-g, 0, z, n, 0, 0, e=e)
    feet((-110, 110), (-66, 66), 10, 14)
    loft([rg(60, 9), rg(34, 11), rg(16, 24), rg(6, 60), rg(0, 110), rg(0, 160), rg(2, 166), rg(14, 168)], 'steel', smooth=50); loft([rg(-3, 150), rg(-5, 151), rg(-5, 166), rg(0, 169), rg(16, 169), rg(18, 160)], 'black-plastic', cap=(False, False), smooth=50)
    loft([rg(58, 8), rg(30, 10), rg(12, 26), rg(8, 34), rg(16, 36)], 'black-plastic', smooth=50)
    with node('pot', (0, 0, 168)):
        loft([rg(30, 160), rg(24, 170.4), rg(4, 171), rg(0, 174), rg(4, 177), rg(16, 178), rg(26, 176), rg(34, 166), rg(44, 90), rg(70, 40), rg(150, 32)], 'black-enamel', cap=(False, True), smooth=60)
        for s in (-1, 1): ext(rr(34, 92, 14, 6, s*192, 0), 169, 177, 'black-enamel', b=3, seg=4)
    with node('lid', (0, 0, 178)):
        loft([rg(14, 178), rg(12, 180), rg(14, 183), rg(40, 193), rg(90, 204), rg(160, 212), rg(260, 216)], 'glass', smooth=60); loft([rg(9, 176.6), rg(6, 178), rg(6, 182), rg(9, 184), rg(18, 184), rg(18, 176.6)], 'steel-bright', cap=(False, False), smooth=50)
        lathe([(0, 215), ((9, 215), 1), ((9, 224), 2), ((24, 230), 4), ((24, 238), 4), (0, 241)], 'black-plastic', n=48); lathe([(0, 214.8), ((2.4, 214.8), .2), (2.4, 217), (0, 217)], 'steel-bright', at=(-80, 0, -4), n=16)
    for s in (-1, 1): grip([(s*180, -44, 124), (s*212, -40, 124), (s*212, 40, 124), (s*180, 44, 124)], 8, 11, 'black-plastic', 16, .05)
    yf = -D/2
    lathe([(0, 2), ((34, 2), 0), ((34, -4), 1.4), (0, -4)], 'gloss-black', at=(0, yf, 84), axis='y', n=64)
    decal(art.dial(512, 4, -110, 110, PALE, ['OFF', 'LOW', 'HIGH', 'WARM'], r=.35, fs=.075), (0, yf-4, 84), 68, 68)
    with node('heat-knob', (0, yf-4, 84)): knob(0, 84, yf-4, 15, 19, 'steel-bright', a=-37)
    plug_lead([(40, D/2-10, 30), (60, D/2+30, 10), (120, D/2+60, 3.6), (200, D/2+60, 3.6)])


def rice_cooker():
    n = 16
    def rg(g, z, cy=0): return ring(254-g, 286-g, 0, z, n, 0, cy, e=3)
    feet((-80, 80), (-90, 90), 8, 12)
    loft([rg(50, 7), rg(26, 9), rg(8, 30), rg(0, 80), rg(0, 140), rg(4, 152), rg(20, 154)], 'gloss-white', smooth=60)
    with node('lid', (0, 128, 156)):
        loft([rg(18, 155.5), rg(3, 156.5), rg(2, 162), rg(12, 188), rg(40, 208), rg(90, 219), rg(150, 222)], 'gloss-white', smooth=60)
        loft([rg(.5, 153), rg(-2, 154), rg(-2, 158), rg(.5, 159)], 'steel-bright', cap=(False, False)); lathe([(0, 219), ((26, 219), .5), ((26, 224), 1.5), (0, 225)], 'grey-plastic', at=(0, 60, 0), n=40)
        for i in range(5): box(-14+i*6, -11+i*6, 50, 70, 224.6, 225.4, 'black-gap', 0)
        ext(rr(58, 34, 10, 6, 0, -104), 196, 206, 'grey-plastic', b=3, seg=4)
    o = [ext(rr(120, 74, 14, 6, 0, 0), -3, 6, 'gloss-black', axis='y', b=1.5, seg=3)]
    im, d = canvas(1200, 740); art.seven(d, 420, 90, '0:24', 170, ICE)
    for i, s in enumerate(('WHITE', 'BROWN', 'STEAM', 'START')): d.text((180+280*i, 470), s, font=font(58, True), fill=PALE if i < 3 else (255, 160, 70, 255), anchor='mm'); d.ellipse((165+280*i, 540, 195+280*i, 570), fill=(255, 160, 70, 255) if i == 0 else (70, 70, 72, 255))
    o.append(decal(im, (0, -3, 0), 120, 74, glow=1.4)); move(o, (0, -147, 84), rot=('X', 0))
    with node('handle', (0, 40, 160)): grip([(-128, 30, 150), (-140, 26, 196), (-104, 20, 240), (104, 20, 240), (140, 26, 196), (128, 30, 150)], 10, 5, 'grey-plastic', 30, .05)
    plug_lead([(60, 130, 24), (90, 180, 8), (150, 200, 3.6), (230, 204, 3.6)])


def hand_mixer():
    m = 'blue-enamel'; n = 14; zc = 210
    # stands on its heel as stored on a worktop
    R = []
    for y, w, h, cz in ((92, 40, 44, 0), (88, 62, 66, 0), (76, 76, 80, 0), (40, 84, 88, 0), (-20, 86, 90, 0), (-70, 82, 84, 1), (-98, 68, 68, 3), (-108, 44, 44, 4)):
        k = 4*(n+1); R.append([(w/2*math.copysign(abs(math.cos(t))**.75, math.cos(t)), y, cz+h/2*math.copysign(abs(math.sin(t))**.75, math.sin(t))) for t in [2*math.pi*i/k for i in range(k)]])
    parts = [loft(R, m, smooth=60)]
    parts.append(grip([(0, 74, 34), (0, 80, 84), (0, 30, 94), (0, -66, 88), (0, -78, 34)], 13, 11, m, 30, .05))
    parts.append(ext(rr(19, 46, 8, 6, 0, -14), 86, 107, 'black-plastic', b=3, seg=4))
    parts.append(lathe([(0, 0), ((5, 0), .5), ((6, 10), 1), (0, 10.6)], 'steel-bright', at=(0, -52, 93), n=24))
    for i in range(6): parts.append(box(-43.6, -42.3, -30+i*9, -25+i*9, -16, 16, 'black-gap', 0)); parts.append(box(42.3, 43.6, -30+i*9, -25+i*9, -16, 16, 'black-gap', 0))
    loops = []
    for j, s in enumerate((-1, 1)):
        with node(f'beater-{j+1}', (0, 0, 0)):
            x = s*21; b = [lathe([(0, -128), (3, -128), (3, -40), (0, -40)], 'chrome', at=(x, -52, 0), n=20), lathe([(0, -54), ((7, -54), 1), ((8, -40), 1), (0, -40)], 'dark-plastic', at=(x, -52, 0), n=28)]
            for a in range(4):
                P = fillet([(0, 0, -120), (21, 0, -127), (27, 0, -152), (20, 0, -181), (0, 0, -190)], 16, 8)
                o = tube(P, 1, 'chrome', sect=[(1*math.cos(t), 3*math.sin(t)) for t in [2*math.pi*i/10 for i in range(10)]], cap=True); move(o, (x, -52, 0), rot=('Z', a*90+s*22)); b.append(o)
            b.append(lathe([(0, -194), ((5, -193), 2), ((5, -187), 2), (0, -186)], 'chrome', at=(x, -52, 0), n=20)); loops += b
    allp = parts+loops
    move(allp, rot=('X', 90)); 
    lo = min(o.V[:, 2].min() for o in allp); move(allp, (0, 0, -lo))
    P = fillet([(0, 34, 20), (0, 60, 12), (40, 110, 3.6), (120, 130, 3.6), (200, 110, 3.6)], 40, 8); plug_lead([(0, 30, 24), (20, 70, 8), (70, 120, 3.6), (180, 130, 3.6)])


def kitchen_scale():
    ext(rr(210, 160, 16, 8), 6, 16, 'black-plastic', b=3, seg=4); feet((-84, 84), (-60, 60), 7, 9)
    ext(rr(212, 162, 17, 8), 16.4, 21, 'black-glass', b=1.2, seg=4)
    im, d = canvas(1060, 260); w = art.seven(d, 330, 40, '248', 150, ICE); d.text((w+20, 130), 'g', font=font(90, True), fill=ICE)
    d.arc((90, 80, 160, 150), -60, 240, fill=PALE, width=10); d.line((125, 62, 125, 112), fill=PALE, width=10); d.text((930, 115), 'TARE', font=font(48, True), fill=PALE, anchor='mm')
    decal(im, (0, -58, 21), 180, 44, 'top', glow=1.8)
    lathe([((58, 0), .1), ((58.6, 0), .1), ((58.6, .2), .1), ((58, .2), .1), ((58, 0), .1)], 'grey-plastic', at=(0, 14, 21), n=96)
    with node('bowl', (0, 14, 21)):
        lathe([(0, 21.4), ((40, 21.4), 3), ((74, 34), 34), ((92, 76), 1), ((94, 76.6), .5), ((94, 78.4), .6), ((90.4, 77.8), .5), ((72.6, 35.6), 34), ((39, 23), 6), (0, 22.8)], 'steel-bright', at=(0, 14, 0), n=96, smooth=50)


def citrus_press():
    n = 96
    lathe([(0, 2), ((74, 2), 2), ((78, 6), 3), ((74, 60), 50), ((60, 104), 8), (0, 106)], 'steel', n=n, smooth=50); feet((-44, 44), (-44, 44), 3, 9)
    with node('bowl', (0, 0, 106)):
        lathe([((30, 104), 2), ((62, 106), 5), ((80, 124), 16), ((84, 148), 1), ((86, 149), .6), ((86, 151), .7), ((82, 150.6), .6), ((77.6, 126), 16), ((60, 109.6), 5), (20, 108.4), (20, 104), (30, 104)], 'steel-bright', n=n, smooth=50)
        tube([(-70, 0, 118), (-96, 0, 122), (-108, 0, 112)], [12, 8.4, 7], 'steel-bright', bend=10, n=32)
    with node('cone', (0, 0, 110)):
        k = 96; R = []
        for t in np.linspace(0, 1, 16):
            r = 31*(1-t**2.2)**.62+.4; z = 118+46*t
            R.append([((r*(1+.075*math.cos(12*a)*(1-t*.6)))*math.cos(a), (r*(1+.075*math.cos(12*a)*(1-t*.6)))*math.sin(a), z) for a in [2*math.pi*i/k for i in range(k)]])
        loft(R, 'dark-plastic', smooth=70)
        o = lathe([(0, 113), ((66, 113), 1), ((66, 118), 1), (0, 118)], 'dark-plastic', n=72); cut(o, *[move(ext(rr(17, 4, 1.9, 4, 50, 0), 100, 130, 'black-gap', b=0), rot=('Z', i*12)) for i in range(30)])
    with node('lever', (0, 72, 160)):
        pass
    plug_lead([(30, 66, 14), (60, 110, 5), (120, 140, 3.6), (200, 140, 3.6)])


MODELS = {
    'jug-kettle': (jug_kettle, 'Steel jug kettle', 'kettle electric steel jug'),
    'stove-kettle': (stove_kettle, 'Red whistling kettle', 'kettle stovetop enamel whistle red'),
    'gooseneck-kettle': (gooseneck_kettle, 'Gooseneck pour-over kettle', 'kettle gooseneck electric coffee black walnut'),
    'toaster': (toaster, 'Two-slice steel toaster', 'toaster steel two-slice bread'),
    'retro-toaster': (retro_toaster, 'Four-slice retro toaster', 'toaster retro four-slice sage green enamel'),
    'stand-mixer': (stand_mixer, 'Cream stand mixer', 'mixer stand baking bowl cream enamel'),
    'blender': (blender, 'Jug blender', 'blender smoothie glass jug'),
    'food-processor': (food_processor, 'Food processor', 'food processor blade bowl steel'),
    'espresso-machine': (espresso_machine, 'Espresso machine', 'espresso coffee machine portafilter steam steel'),
    'filter-coffee-maker': (filter_coffee, 'Filter coffee maker', 'coffee maker drip filter glass jug'),
    'slow-cooker': (slow_cooker, 'Oval slow cooker', 'slow cooker crock pot steel lid'),
    'rice-cooker': (rice_cooker, 'White rice cooker', 'rice cooker white'),
    'hand-mixer': (hand_mixer, 'Blue hand mixer', 'mixer hand whisk beaters blue'),
    'kitchen-scale': (kitchen_scale, 'Digital kitchen scale with bowl', 'scale digital weigh bowl'),
    'citrus-press': (citrus_press, 'Electric citrus press', 'juicer citrus press lemon orange steel'),
}
