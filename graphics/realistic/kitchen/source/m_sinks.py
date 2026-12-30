"""Sinks and taps."""
import math
from kit import *
import art
from art import canvas, font


def strainer(x, y, z, r=45):
    """Basket waste: dished flange, basket with holes and a lift knob."""
    lathe([(0, z-3), ((r*.62, z-3), 4), ((r*.80, z+.4), 3), ((r, z+1.2), 1), (r+.5, z)], 'steel-bright', at=(x, y, 0), n=64, r=1); 
    with node('basket' if 'basket' not in _nodes else 'basket-2', (x, y, z)):
        lathe([((r*.60, z-2.4), 1), ((r*.66, z+1.6), 1), ((r*.56, z+1.6), 1), ((r*.5, z-1.8), 2), (0, z-1.8), (0, z-2.9), ((r*.56, z-2.9), 1), ((r*.60, z-2.4), .5)], 'steel-bright', at=(x, y, 0), n=56)
        for k, m in ((.40, 14), (.26, 9)):
            for i in range(m):
                a = 2*math.pi*i/m; lathe([(0, 0), (2.1, 0)], 'black-gap', at=(x+r*k*math.cos(a), y+r*k*math.sin(a), z-1.7), n=10)
        lathe([(0, z-2), ((3, z-2), 0), ((3, z+4), 1), ((6.5, z+7), 2), ((6.5, z+10), 2), (0, z+11)], 'steel-bright', at=(x, y, 0), n=28)
    lathe([(0, z-60), ((28, z-60), 1), ((28, z-22), 2), ((r*.9, z-14), 2), ((r*.9, z-5), 1), (0, z-5)], 'grey-plastic', at=(x, y, 0), n=40)


def _ring(w, d, r, z, n, cx, cy):
    """ring() with points along the straight sides too, so the floor meets the round waste cleanly."""
    P = np.array(ring(w, d, r, z, n, cx, cy)); k = len(P)//4; out = []
    for i in range(len(P)):
        a, b = P[i], P[(i+1) % len(P)]; out.append(a)
        if i % k == k-1: out += [a+(b-a)*j/7 for j in range(1, 7)]
    return out


def bowl(cx, cy, w, d, r, zt, zb, mat, lip=3, waste=(0, 0), shell=True, wr=45, slope=8, n=9):
    """A pressed bowl with a rolled lip, falling gently to the waste."""
    f = min(r, 34, (min(w, d)/2-wr-slope/2)*.8)
    R = [_ring(w+2*lip, d+2*lip, r+lip, zt+.25, n, cx, cy), _ring(w+.8*lip, d+.8*lip, r+lip*.4, zt-.7, n, cx, cy), _ring(w, d, r, zt-lip-1, n, cx, cy)]
    H = zt-lip-1-(zb+f)
    R += [_ring(w-slope*i/4, d-slope*i/4, r, zt-lip-1-H*i/4, n, cx, cy) for i in range(1, 5)]
    for i in range(1, 7):
        a = math.pi/2*i/6; g = slope+2*f*(1-math.cos(a)); R.append(_ring(w-g, d-g, max(r-f*(1-math.cos(a))*.75, 5), zb+f*(1-math.sin(a)), n, cx, cy))
    wx, wy = cx+waste[0], cy+waste[1]; last_ = R[-1]
    for t in (.4, .75):
        R.append([(p[0]+(wx+(wr*1.0)*math.cos(q)-p[0])*t, p[1]+(wy+wr*math.sin(q)-p[1])*t, p[2]-3*t) for p in last_ for q in [math.atan2(p[1]-wy, p[0]-wx)]])
    R.append([(wx+wr*math.cos(q), wy+wr*math.sin(q), zb-3.4) for p in last_ for q in [math.atan2(p[1]-wy, p[0]-wx)]])
    o = loft(R, mat, cap=(False, False), smooth=60); 
    c = np.array([cx, cy, (zt+zb)/2+40]); P = o.V[o.T]; nn = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0])
    if ((c-P.mean(1))*nn).sum() < 0: o.flip()
    if shell:
        t = 1.2; S = [_ring(w+2, d+2, r+1, zt-2, n, cx, cy), _ring(w-slope+2*t, d-slope+2*t, r+1, zb+f, n, cx, cy)]
        for i in range(1, 5):
            a = math.pi/2*i/4; g = slope-2*t+2*f*(1-math.cos(a)); S.append(_ring(w-g, d-g, max(r-f*(1-math.cos(a))*.75, 5), zb-t-3+f*(1-math.sin(a)), n, cx, cy))
        loft(S, 'grey-rubber' if mat == 'steel' else mat, cap=(False, True), smooth=60)
    strainer(wx, wy, zb-3.4+.4, wr)


def overflow(x, y, z, w=46):
    ext(rr(w, 13, 6, 6, x, z), y-2.6, y-.2, 'steel-bright', axis='y', b=1, seg=3); ext(rr(w-10, 5, 2.4, 5, x, z), y-2.9, y-2.4, 'black-gap', axis='y', b=0)


def deck(W, D, r, z, mat, holes, t=1.2, rim=7):
    o = loft([ring(W-a, D-a, max(r-a/2, 3), zz, 9) for a, zz in ((3, z-6), (0, z-4), (0, z-1.5), (2.4, z-.2), (rim*2, z), (rim*2+5, z-1.2), (W*.2, z-1.2), (W*.35, z-1.2), (W*.5, z-1.2))], mat, smooth=35, cap=(True, True), uv='box', grain='x')
    return cut(o, *[ext(rr(w, d, q, 9, x, y), z-20, z+20, 'black-gap', b=0) for x, y, w, d, q in holes])


def steel_sink():
    W, D, Z = 1000, 500, 235
    A = (-285, -12, 340, 400, 60); B = (-14, -12, 162, 330, 45)
    o = deck(W, D, 24, Z, 'steel', [(x, y, w+5, d+5, r+2) for x, y, w, d, r in (A, B)]+[(-150, 218, 35, 35, 17.4)])
    zt = Z-1.2
    bowl(*A, zt, 70, 'steel', waste=(0, 40)); bowl(*B, zt, 120, 'steel', waste=(0, 60), wr=38)
    overflow(-285, 185, Z-42)
    for i in range(9):                                               # pressed drainer ribs
        y = -176+i*41; x0 = 90+(14 if i in (0, 8) else 0)
        loft([[(p[0], p[1], zt+h) for p in rr(440-(x0-80)-g, 13-g, (13-g)/2-.05, 5, (x0+470)/2+20, y)] for g, h in ((0, -.3), (2.5, 1.1), (6, 2.1), (9, 2.4))], 'steel', cap=(False, True), smooth=70)
    lathe([(0, Z-1), ((15, Z-1), .4), ((15, Z+2.2), 1), (0, Z+3)], 'steel-bright', at=(120, 222, 0), n=36)
    lathe([(0, 0), (28, 0)], 'black-gap', at=(-150, 218, Z-9), n=20)


def undermount_sink():
    W, D, Z = 560, 460, 262
    o = ext(rr(W, D, 40, 9), Z-1.3, Z, 'steel', b=.4); cut(o, ext(rr(506, 406, 34, 9), Z-9, Z+9, 'black-gap', b=0))
    bowl(0, 0, 500, 400, 32, Z, 62, 'steel', waste=(0, 60), slope=6)
    overflow(0, 197, Z-45)
    with node('grid', (0, 0, 74)):
        rack(-215, 215, -170, 170, 80, 'steel-bright', 15, 2.2)
        for x in (-200, 200):
            for y in (-155, 155): lathe([(0, 63), ((6, 63), 1), ((6, 78), 1), (0, 78)], 'rubber', at=(x, y, 0), n=16)


def belfast_sink():
    W, D, H = 595, 455, 255; z0 = 50
    o = ext(rr(W, D, 14, 6), z0, H, 'fireclay', b=9, seg=5)
    cut(o, loft([ring(w, d, r, z, 9, 0, 0) for w, d, r, z in ((W-26, D-26, 26, H+4), (W-32, D-32, 24, H+.5), (W-44, D-44, 24, H-4), (W-50, D-50, 24, H-11), (W-56, D-56, 26, H-90), (W-62, D-62, 28, z0+48), (W-76, D-76, 26, z0+34), (W-104, D-104, 22, z0+27), (W-330, D-300, 20, z0+24))], 'black-gap'),
        lathe([(0, z0-9), (43, z0-9), (43, z0+60), (0, z0+60)], 'black-gap', n=48))
    o.smooth = 50
    strainer(0, 0, z0+24, 45)
    for x in (-24, 0, 24): ext(rr(15, 6, 2.9, 5, x, H-34), D/2-27.8, D/2-25.4, 'black-gap', axis='y', b=0)
    box(-40, 40, D/2-3, D/2+16, H-70, H-14, 'fireclay', 5, 3) if 0 else None


def granite_sink():
    W, D, Z = 860, 500, 250
    A = (-195, -14, 390, 390, 26)
    o = loft([ring(W-a, D-a, max(16-a/2, 4), z, 6) for a, z in ((6, Z-9), (0, Z-8), (0, Z-2.5), (2, Z-.7), (6, Z), (22, Z), (28, Z-2), (300, Z-2))], 'granite-sink', smooth=35, uv='box')
    grooves = [ext(rr(330, 9, 4.4, 5, 226, -150+i*42), Z-4.4, Z+9, 'black-gap', b=0) for i in range(8)]
    cut(o, ext(rr(A[2]+5, A[3]+5, 28, 9, A[0], A[1]), Z-30, Z+20, 'black-gap', b=0), lathe([(0, Z-30), (17.5, Z-30), (17.5, Z+9), (0, Z+9)], 'black-gap', at=(30, 215, 0), n=36), *grooves)
    bowl(*A, Z-2, 62, 'granite-sink', waste=(0, 50), slope=10, lip=4)
    overflow(-195, 180.5, Z-44)
    lathe([(0, 0), (28, 0)], 'black-gap', at=(30, 215, Z-8.8), n=20)


def _base(metal, r=26, h=6): lathe([(0, 0), ((r, 0), .6), ((r, h), 1.6), (0, h)], metal, n=72, r=.4)


def aerator(end, d, r, metal):
    d = np.asarray(d, float); a = math.degrees(math.atan2(d[1], -d[2]))
    o = [lathe([(0, 2), ((r+1.4, 2), .6), ((r+1.4, -14), .9), ((r-.6, -14), .4), (r-1, -11.6), (0, -11.6)], metal, n=48),
         lathe([(0, -12.2), (r-1.2, -12.2), (r-1.2, -11.8), (0, -11.8)], 'filter-mesh', n=40)]
    move(o, tuple(end), rot=('X', a))


def mixer_tap():
    m = 'chrome'
    _base(m, 27, 5); lathe([(0, 5), ((24.5, 5), .4), ((24.5, 6.6), .4), ((23.5, 7), .3), ((23.5, 92), 2.2), ((16, 95), 2), (0, 95)], m, n=72)
    with node('spout', (0, 0, 95)):
        lathe([(0, 94), (15.4, 94), ((15.4, 101), 1.2), (12, 102.5), (0, 102.5)], m, n=56, r=.5)
        P = [(0, 0, 100), (0, 0, 160), (0, 0, 220)]+[(0, -105+105*math.cos(a), 280+105*math.sin(a)) for a in [math.pi*i/40 for i in range(0, 36)]]
        d = np.subtract(P[-1], P[-2]); d = d/np.linalg.norm(d); P.append(tuple(np.array(P[-1])+d*26))
        tube(P, 11.8, m, n=40); aerator(P[-1], d, 11.8, m)
    with node('lever', (24, 0, 62)):
        lathe([(0, 18), ((17.5, 18), .5), ((17.5, 27.4), .3), ((17, 27.6), .1), ((17, 28.4), .1), ((17.5, 28.6), .3), ((17.5, 48), 2.5), (0, 48.6)], m, at=(0, 0, 62), axis='x', n=64)
        tube([(38, 0, 74), (40, 0, 100), (47, 0, 158)], [4.6, 4.3, 3.7], m, n=28); lathe([(0, -.4), (3.7, -.4), ((3.4, 1.4), 1), (0, 1.8)], m, at=(47, 0, 158), n=28)
    lathe([(0, .1), (1.6, .1)], 'led-red', at=(-6, 0, 0), n=8) if 0 else None


def spring_tap():
    """Professional pull-down tap with an exposed spring."""
    m = 'nickel'
    _base(m, 28, 6); lathe([(0, 6), ((23, 6), .5), ((23, 128), 2), ((17, 132), 2), ((17, 150), 1.5), (0, 150)], m, n=72)
    path = [(0, 0, 150), (0, 0, 220), (0, 0, 300), (0, 0, 380)]+[(0, -100+100*math.cos(a), 400+100*math.sin(a)) for a in [math.pi*i/36 for i in range(1, 37)]]+[(0, -200, 370), (0, -200, 330)]
    p = np.array(path, float); s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]; L = s[-1]
    q = np.linspace(0, L, 90); C = np.stack([np.interp(q, s, p[:, i]) for i in range(3)], -1)
    tube([tuple(x) for x in C], 7.2, 'rubber', n=14)
    turns = 62; k = turns*14; q = np.linspace(4, L-4, k); C = np.stack([np.interp(q, s, p[:, i]) for i in range(3)], -1)
    T = np.gradient(C, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; X = np.array([1., 0, 0]); Y = np.cross(T, X); ph = 2*np.pi*turns*np.linspace(0, 1, k)
    H = C+12.2*(np.cos(ph)[:, None]*X+np.sin(ph)[:, None]*Y); tube([tuple(x) for x in H], 1.9, m, n=6, twist=(0, 0, 1))
    with node('spray-head', (0, -200, 330)):
        lathe([(0, 334), ((14.5, 334), 1), ((15.5, 300), 6), ((15.5, 262), 4), ((22, 232), 6), ((22, 218), 1.5), (0, 218)], m, at=(0, -200, 0), n=56); lathe([(0, 217.2), (19, 217.2), (19, 218.4), (0, 218.4)], 'dark-plastic', at=(0, -200, 0), n=40)
        for r, n in ((6, 6), (11, 11), (15.5, 16)):
            for i in range(n):
                a = 2*math.pi*i/n; lathe([(0, 215.8), ((1.3, 216), .2), (1.5, 217.6), (0, 217.6)], 'silicone', at=(r*math.cos(a), -200+r*math.sin(a), 0), n=8)
        ext(rr(10, 26, 4, 5, 0, 282), -217.8, -212, 'black-plastic', axis='y', b=1.5, seg=3)
    # docking arm
    tube([(0, -10, 250), (0, -182, 250)], 6, m, n=28); lathe([(0, 236), ((14.6, 236), 1), ((14.6, 264), 1), (0, 264)], m, n=48)
    lathe([((16.2, 243), .6), ((20, 243), 1), ((20, 257), 1), ((16.2, 257), .6), ((16.2, 243), .6)], m, at=(0, -200, 0), n=48)
    with node('lever', (22, 0, 70)):
        lathe([(0, 18), ((16, 18), .5), ((16, 44), 2.5), (0, 44.6)], m, at=(0, 0, 70), axis='x', n=56); tube([(36, 0, 78), (38, 0, 100), (45, 0, 150)], [4.8, 4.4, 3.8], m, n=24); lathe([(0, -.4), (3.8, -.4), ((3.4, 1.4), 1), (0, 1.8)], m, at=(45, 0, 150), n=24)


def bridge_tap():
    """Traditional bridge mixer with cross-head handles."""
    m = 'brass'
    for s in (-1, 1):
        x = 90*s
        lathe([(0, 0), ((27, 0), 1), ((27, 4), 2), ((20, 9), 4), ((14, 16), 5), ((12.5, 40), 6), ((17, 52), 4), ((17, 82), 4), ((12, 88), 2), ((13.5, 96), 3), ((11, 104), 3), (0, 105)], m, at=(x, 0, 0), n=56)
        with node('handle-hot' if s < 0 else 'handle-cold', (x, 0, 105)):
            lathe([(0, 103), ((9, 103), 1), ((11, 112), 4), ((9.5, 124), 4), (0, 126)], m, at=(x, 0, 0), n=40)
            for a in range(4):
                o = lathe([(0, 6), (4.6, 6), ((4.0, 20), 8), ((5.4, 29), 4), ((3.6, 34), 2), (0, 35)], m, axis='x', n=24); move(o, (x, 0, 115), rot=('Z', a*90+18*s))
            lathe([(0, 125.4), ((7.6, 125.4), .4), ((7.2, 127.6), .8), (0, 128)], 'fireclay', at=(x, 0, 0), n=32)
            im, d = canvas(128, 128); d.text((64, 64), 'H' if s < 0 else 'C', font=font(92, True), fill=(30, 30, 32, 255), anchor='mm'); decal(im, (x, 0, 127.8), 9, 9, 'top', lift=.35)
    lathe([(0, -90), (9.5, -90), (9.5, 90), (0, 90)], m, at=(0, 0, 67), axis='x', n=36)
    for s in (-1, 1): lathe([(0, 62), ((14, 62), 1.5), ((14, 72), 1.5), (0, 72)], m, at=(0, 0, 67), axis='x', n=36) if s > 0 else lathe([(0, -72), ((14, -72), 1.5), ((14, -62), 1.5), (0, -62)], m, at=(0, 0, 67), axis='x', n=36)
    lathe([(0, 48), ((14, 48), 3), ((18, 58), 5), ((18, 78), 5), ((13, 88), 2), ((15, 95), 3), ((12, 102), 2), (0, 103)], m, n=48)
    with node('spout', (0, 0, 102)):
        P = [(0, 0, 100), (0, 0, 180), (0, 0, 250)]+[(0, -80+80*math.cos(a), 270+80*math.sin(a)) for a in [math.pi*i/36 for i in range(0, 35)]]
        d = np.subtract(P[-1], P[-2]); d = d/np.linalg.norm(d); P.append(tuple(np.array(P[-1])+d*24))
        tube(P, list(np.linspace(10.5, 9, 12)), m, n=36); aerator(P[-1], d, 9.4, m)
        lathe([(0, 104), ((13, 104), 1), ((13, 110), 2), (0, 111)], m, n=40)


def square_tap():
    """Matt black square-section mixer."""
    m = 'black-metal'
    ext(rr(52, 52, 5, 5), 0, 5, m, b=1.2, seg=3); ext(rr(42, 42, 5, 5), 5.4, 330, m, b=1, seg=3); ext(rr(40, 40, 4, 5), 4, 7, 'black-gap', b=0)
    with node('spout', (0, 0, 330)):
        o = ext(rr(42, 26, 4, 5, 0, 344), -226, 21, m, axis='y', b=1.4, seg=3); ext(rr(38, 38, 4, 5), 329, 332, 'black-gap', b=0)
        ext(rr(26, 14, 3, 4, 0, -206), 328.6, 331, 'filter-mesh', b=0); frame_ = cut(ext(rr(31, 19, 4, 4, 0, -206), 327.8, 332, m, b=.6), ext(rr(26, 14, 3, 4, 0, -206), 320, 340, 'black-gap', b=0))
    with node('lever', (21, 0, 262)):
        ext(rr(30, 30, 4, 5, 0, 262), 21.8, 40, m, axis='x', b=1.2, seg=3); ext(rr(28, 28, 4, 5, 0, 262), 20, 22, 'black-gap', axis='x', b=0)
        ext(rr(13, 118, 3, 4, 0, 312), 34, 40.5, m, axis='x', b=1.2, seg=3)
    for z, c in ((275, 'led-red'), ): pass


from kit import _nodes
MODELS = {
    'steel-sink': (steel_sink, 'Steel sink with drainer', 'sink steel inset drainer bowl'),
    'undermount-sink': (undermount_sink, 'Undermount steel sink', 'sink steel undermount bowl grid'),
    'belfast-sink': (belfast_sink, 'Fireclay farmhouse sink', 'sink ceramic belfast farmhouse butler white'),
    'granite-sink': (granite_sink, 'Black composite sink', 'sink granite composite black drainer'),
    'mixer-tap': (mixer_tap, 'Chrome swan-neck mixer tap', 'tap faucet mixer chrome'),
    'spring-tap': (spring_tap, 'Pull-down spring tap', 'tap faucet spring spray professional nickel'),
    'bridge-tap': (bridge_tap, 'Brass bridge mixer tap', 'tap faucet bridge brass traditional crosshead'),
    'square-tap': (square_tap, 'Matt black square tap', 'tap faucet square black modern'),
}
