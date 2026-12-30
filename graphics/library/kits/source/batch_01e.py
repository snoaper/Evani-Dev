"""Batch 1: buildings and creatures."""
from batch_01_kit import *  # noqa: F401,F403
from families import text
from batch_03_parts import rayfin
import batch_04_lib as M4
import batch_05kit as K
from batch_05kit import text
from batch_04_lib import cone, ell, slab as block_, sculpt as mould


# ---- buildings
BRICK = ('#9a4f3a', '#ab6046', '#80402f')
GREY = ('#8d8a83', '#a39e92', '#77746c')


def _ivy(pts, n=16, size=.34, tint=('#2f5a22', '#7fae45')):
    """Climbing leaves over a wall: lumps of twigs round the given points, held by thin stems."""
    q = spline(np.asarray(pts, float), 5)
    tube(q, .022, 'wood~.4#5a4632', 6, 0)
    foliage([(p, 1) for p in q[::2]], size, n, size*.55, size*.30, tint=tint, flat=.8)


def _steps(w, d, h, n, at_=(0, 0, 0), m='stone#a39e92'):
    """Worn stone steps rising toward +Y, their top edge at at_."""
    for i in range(n):
        slabstone(w+.16*(n-1-i), d*(n-i)+.03, h/n+.01, (at_[0], at_[1]-d*(n-i)/2, at_[2]+i*h/n), m, rough=.008, n=5, seed=i+3)


def _pots(at_, r=.16, c='#d8425a', leaf_=('#3f7a2e', '#93c04a')):
    with at(*at_):
        lathe([(0, 0), (r*.68, 0), (r*.95, r*1.25), (r*1.1, r*1.27), (r*1.1, r*1.5), (r*.95, r*1.5), (r*.9, r*1.3), (0, r*1.3)], m='terracotta', seg=20)
        foliage([((0, 0, r*2.1), 1)], r*1.25, 26, r*.75, r*.4, tint=leaf_)
        for i in range(11):
            a, e = i*2.4, .25+.9*(i % 4)/4
            blob(r*.24, (r*1.15*math.cos(a)*math.cos(e), r*1.15*math.sin(a)*math.cos(e), r*2.1+r*1.0*math.sin(e)), 'leaf'+c, (1, 1, .8), n=.25, sub=1)


@asset('buildings', 'cottage-half-timbered', TOWN+' open-world-rpg', 'house medieval village')
def _():
    S.budget = 52000
    K.thrift(1.6)
    pl, wd = 'plaster#e9dec6', 'wood#4a3020'
    K.walls(6.2, 4.7, .62, m='stone', course=.21, block=.5, depth=.12)
    F = ((6.0, 2.25), (4.5, 3.0), (6.0, 2.25), (4.5, 3.0))
    lower = (((-.62, .62, 0, 2.2), (-2.5, -1.45, .75, 2.0), (1.45, 2.5, .75, 2.0)), ((-.55, .55, .75, 2.0),), ((-.5, .5, .75, 2.0),), ())
    upper = (((-2.4, -1.5, .45, 1.6), (-.45, .45, .45, 1.6), (1.5, 2.4, .45, 1.6)), ((-.45, .45, .45, 1.6),), ((-.45, .45, .45, 1.6),), ())
    box(5.9, 4.4, 5.0, (0, 0, .3), pl, b=0)
    for f in range(4):
        w, o = F[f]
        K.tframe(w, 2.55, tuple(rotm((0, 0, f*90)) @ np.array([0, -o, .62])), (0, 0, f*90), nx=5 if f % 2 == 0 else 4, holes=lower[f], infill=pl, m=wd, t=.17)
        w2, o2 = w+.62, o+.31
        K.tframe(w2, 2.1, tuple(rotm((0, 0, f*90)) @ np.array([0, -o2, 3.32])), (0, 0, f*90), nx=6 if f % 2 == 0 else 4, holes=upper[f], infill=pl, m=wd, t=.17)
    box(6.6, 5.1, .12, (0, 0, 3.2), wd, b=.02)
    for i in range(12):
        for s in sides():
            box(.13, .34, .15, (-2.95+i*.536, s*2.45, 3.07), wd, b=.02)
    for x in (-2.95, 2.95):
        for s in sides():
            extr([(0, 0), (.30, .42), (.30, .52), (0, .52)], .12, (x, 0, 2.62), wd, 'yz', rot=(0, 0, 180 if s > 0 else 0), b=.01) if 0 else tube([(x, s*2.27, 2.45), (x, s*2.36, 2.78), (x, s*2.52, 3.02)], .055, wd, 8, 4)
    K.gable2(6.7, 5.1, 2.9, (0, 0, 5.42), 'clay#a24e36', wall=pl, over=.42, tw=.42, th=.46, rafters=9, frame=wd)
    for s in sides():
        with at(s*3.37, 0, 5.42, (0, 0, s*90)):
            for x, h in ((-1.25, 1.35), (0, 2.75), (1.25, 1.35)):
                box(.15, .08, h, (x, -.05, 0), wd, b=.012, grain='z')
            box(3.3, .09, .15, (0, -.05, .95), wd, b=.012)
            K.leaded(.62, .72, (0, -.09, 1.25), n=3, m=wd)
    # door under a small tiled hood
    _steps(1.5, .32, .62, 3, (0, -2.45, 0))
    K.plankdoor(1.05, 1.98, (0, -2.33, .62), m='wood#5f3a22', frame=wd)
    K.lantern((.92, -2.62, 2.28), 1.0)
    tube([(.92, -2.30, 2.62), (.92, -2.50, 2.66), (.92, -2.62, 2.60)], .014, 'blackiron', 7)
    for x in (-1.98, 1.98):
        K.leaded(.95, 1.15, (x, -2.35, 1.42), n=4, m=wd)
    for x in (-1.95, 0, 1.95):
        K.leaded(.82, 1.05, (x, -2.66, 3.84), n=4, m=wd, shutters='enamel#3f6b52')
    for f, o in ((1, 3.05), (2, 2.33)):
        p = rotm((0, 0, f*90)) @ np.array([0, -o, 1.42])
        K.leaded(.95, 1.15, tuple(p), (0, 0, f*90), n=4, m=wd)
        p = rotm((0, 0, f*90)) @ np.array([0, -o-.32, 3.84])
        K.leaded(.82, 1.05, tuple(p), (0, 0, f*90), n=4, m=wd, shutters='enamel#3f6b52')
    # window boxes in bloom
    for x in (-1.98, 1.98):
        box(1.12, .28, .24, (x, -2.60, 1.13), 'wood#6b4a2e', b=.02)
        foliage([((x+dx, -2.62, 1.46), 1) for dx in (-.36, 0, .36)], .19, 16, .13, .07, tint=('#3a6b28', '#8cba4a'))
        for i in range(15):
            blob(.045, (x-.5+i*.071, -2.70+.05*math.sin(i*2.3), 1.50+.07*math.sin(i*1.7)), pick('leaf#d8324e', 'leaf#f0a53a', 'leaf#f3e8ee'), (1, 1, .8), n=.25, sub=1)
    # stone chimney with pots and smoke-dark top
    with at(2.05, .95, 4.6):
        K.walls(.86, .86, 4.2, m='stone', course=.24, block=.42, depth=.09)
        box(1.12, 1.12, .16, (0, 0, 4.2), 'stone#77746c', b=.04)
        for s in sides():
            lathe([(0, 0), (.15, 0), (.13, .06), (.13, .38), (.16, .41), (.16, .46), (.10, .46), (.09, .1), (0, .1)], (s*.23, 0, 4.36), 'terracotta', 16)
    _ivy([(-2.95, -2.42, .2), (-2.80, -2.50, 1.4), (-2.88, -2.66, 2.6), (-2.70, -2.85, 3.8), (-2.95, -2.86, 4.9)], 17, .36)
    K.cask(.30, .78, (2.75, -2.80, 0), 'oak')
    _pots((-1.05, -2.78, 0), .17, '#d8425a')
    _pots((1.05, -2.80, 0), .15, '#e8b93a')
    for i, (x, y, z, a) in enumerate(((3.45, -.9, 0, 4), (3.45, -.55, 0, -3), (3.45, -.2, 0, 6), (3.45, -.72, .29, 2), (3.45, -.38, .29, -5), (3.45, -.55, .58, 3))):
        with at(x, y, z+.17, (0, 90, a)):
            cyl(.165, .72, (0, 0, -.36), 'wood~.4#6b5440', seg=12, b=0)
            for s in sides():
                cyl(.145, .012, (0, 0, .355 if s > 0 else -.367), 'wood~.4#d0a468', seg=12, b=0)


@asset('buildings', 'castle-tower-round', TOWN+' tower-defense', 'fortress medieval')
def _():
    S.budget = 52000
    K.thrift(1.2)
    slits = ((-35, .13, 3.6, 5.2), (-150, .13, 3.0, 4.6), (-100, .13, 6.0, 7.6), (60, .13, 4.4, 6.0), (150, .13, 5.4, 7.0))
    cyl(2.42, 9.0, m='stone#4f4c47', seg=40, r2=2.22, b=0)
    M4.masonry(3.05, 2.62, 0, 1.15, 3, 20, GREY, gap=.03, rough=.05, holes=((-90, .86, 0, 2.4),), seed=2, dirt=.4)
    torus(2.62, .10, (0, 0, 1.17), 'stone#a39e92', seg=48, seg2=8)
    M4.masonry(2.55, 2.32, 1.2, 8.3, 15, 19, GREY, gap=.022, rough=.045, holes=((-90, .86, 0, 2.4), *slits), seed=5, dirt=.3)
    top = M4.crown(2.36, 8.05, 12, 'stone', GREY, h=.62, out=.36)
    for q, w, z0, z1 in slits:
        r = 2.55-.23*((z0+z1)/2-1.2)/7.1
        with at(rot=(0, 0, q)):
            box(.2, .34, z1-z0, (r-.12, 0, z0), 'paint#17181b', b=0)
            for s in sides():
                box(.22, .16, z1-z0, (r-.02, s*.17, z0), 'stone#a9a498', b=.02)
            box(.26, .56, .18, (r-.01, 0, z1-.02), 'stone#a9a498', b=.03)
            box(.30, .56, .13, (r+.01, 0, z0-.11), 'stone#a9a498', b=.03)
    # gate
    with at(0, -2.72, 0):
        K.archstones(.92, 13, (0, -.02, 1.38), 'stone#a9a498', w=.30, d=.62)
        for s in sides():
            for i in range(4):
                slabstone(.32, .60, .34, (s*1.07, 0, i*.345), 'stone#a9a498', rough=.01, n=5, seed=i+11*(s > 0))
        K.plankdoor(1.75, 1.40, (0, .10, 0), arch=.86, m='wood#5a3a24', frame='walnut', n=7)
        extr(spline([(-.13, .34), (.13, .34), (.15, .10), (0, -.12), (-.15, .10)], 1, True), .05, (0, -.34, 2.40), 'enamel#8f2620', 'xz', b=.015)
        rune(2, .26, (0, -.39, 2.40), 'gold')
    _steps(2.3, .34, .10, 1, (0, -3.0, 0))
    for s in sides():
        M4.torch((s*1.55, -2.42, 1.75), .52, 1.25)
        # long banners from iron rods
        a = math.radians(-90+s*40)
        with at(2.60*math.cos(a), 2.60*math.sin(a), 0, (0, 0, math.degrees(a)+90)):
            rod((-.52, -.10, 6.95), (.52, -.10, 6.95), .025, 'blackiron')
            for x in sides():
                ball(.045, (x*.53, -.10, 6.95), 'brass', seg=10, rows=8)
                rod((x*.40, .15, 6.95), (x*.40, -.10, 6.95), .018, 'blackiron')
            p = sheet(lambda u, v: ((2*u-1)*.43, -.10+.04*math.sin(u*9+v*4)*v+.05*v*math.sin(v*5), 6.93-(2.3+.30*(1-abs(2*u-1)))*v), 14, 14, 'cloth~3#ffffff', .012, soft=70)
            paint(p, lambda P: np.where(((np.abs(P[:, 0]) > .33) | (P[:, 2] > 6.72))[:, None], lin('#d9a53a'), np.where(((np.abs(P[:, 0])/.20+np.abs(P[:, 2]-5.9)/.34 < 1) & (np.abs(P[:, 0])/.20+np.abs(P[:, 2]-5.9)/.34 > .62))[:, None], lin('#e2b648'), lin('#8f2424'))))
    # turret with a slate cone and a pennant
    cyl(1.62, 1.75, (0, 0, top), 'stone#4f4c47', seg=30, b=0)
    M4.masonry(1.70, 1.66, top, top+1.85, 5, 17, GREY, gap=.022, rough=.03, holes=((-90, .30, top+.55, top+1.45), (0, .30, top+.55, top+1.45), (180, .30, top+.55, top+1.45)), seed=9, dirt=.1)
    for i in ring(4, 1.62, -90):
        if i < 4:
            box(.16, .60, .92, (0, 0, top+.54), 'glow#ffb04a*.5', b=0)
            for k in range(3):
                rod((.12, -.2+.2*k, top+.52), (.12, -.2+.2*k, top+1.46), .016, 'blackiron', seg=6)
    lathe([(0, .02), (2.02, 0), (1.95, .10), (.05, 3.25), (0, 3.25)], (0, 0, top+1.80), 'wood#3a2a20', 28)
    M4.shingles(2.08, top+1.78, .07, top+5.12, 15, .25, ('#3f5068', '#4d6079', '#34435a'), 'stone~.4', t=.045, seed=4)
    lathe([(0, 0), (.13, 0), (.15, .12), (.06, .22), (.10, .32), (0, .42)], (0, 0, top+5.05), 'brass', 16)
    cyl(.028, 1.5, (0, 0, top+5.4), 'iron', seg=10)
    p = sheet(lambda u, v: (.03+1.25*u, .16*math.sin(u*7+v)*u, top+6.80+.60*(v-.5)*(1-u*.82)), 20, 6, 'cloth~2#b02a24', .012, soft=75)
    _ivy([(2.75, -1.1, .1), (2.45, -1.15, 1.6), (2.30, -1.05, 3.0), (2.15, -1.32, 4.3), (2.30, -.85, 5.4)], 17, .42)
    for i in range(9):
        a = i*2.4
        rock(rand(.3, .6), rand(.3, .5), rand(.18, .36), (3.15*math.cos(a), 3.15*math.sin(a), 0), 'stone#7f7b73', sub=2) if abs((math.degrees(a)+90+180) % 360-180) > 32 else None
    for x, y in ((2.6, 2.0), (-2.9, -1.2), (-2.3, 2.3)):
        tuft(16, .40, .03, .22, at_=(x, y, 0))


@asset('buildings', 'windmill-dutch', TOWN+' farming-sim', 'farm mill')
def _():
    S.budget = 52000
    K.thrift(1.7)
    wd, wh = 'wood#4f3a28', 'white'
    # brick base, eight sides
    lathe([(0, 0), (3.02, 0), (2.86, 2.75), (0, 2.75)], m='plaster~.5#6f3426', seg=8, soft=20, rot=(0, 0, 22.5))
    with at(rot=(0, 0, 22.5)):
        M4.masonry(3.08*1.0824, 2.92*1.0824, 0, 2.75, 10, 32, BRICK, 'plaster~.5', ns=8, gap=.016, rough=.010, seed=3, dirt=.35)
        # thatched smock with corner boards
        lathe([(0, 0), (2.92, 0), (1.80, 5.2), (0, 5.2)], (0, 0, 2.75), 'wood#5a4630', 8, soft=20)
        M4.shingles(2.98, 2.80, 1.84, 7.98, 15, .44, ('#8f7a58', '#a48d66', '#77644a'), 'wood~.5', ns=8, t=.045, seed=6)
        for i in ring(8):
            beam((3.02, 0, 2.78), (1.88, 0, 7.98), .15, .10, wh, (1, 0, 0))
    # gallery on braces
    for i in ring(8):
        with at(rot=(0, 0, 22.5)):
            beam((2.72, 0, 1.55), (3.95, 0, 2.86), .13, .13, wd)
            beam((2.55, 0, 2.90), (4.18, 0, 2.90), .14, .14, wd)
    n = 40
    for i in ring(n, 3.55):
        box(1.22, TAU*4.12/n-.025, .06, (0, 0, 2.97), 'oak', b=.008, taper=1)
    P = [np.array([4.10*math.cos(a), 4.10*math.sin(a)]) for a in np.arange(24)*TAU/24]
    for i, p in enumerate(P):
        box(.085, .085, .98, (p[0], p[1], 3.02), wh, (0, 0, i*15), b=.012)
        q = P[(i+1) % 24]
        for z, t in ((3.98, .07), (3.52, .045)):
            beam((*p, z), (*q, z), t, .08 if t > .05 else .05, wh)
        beam((*p, 3.10), (*q, 3.92), .03, .04, wh) if i % 2 else beam((*p, 3.92), (*q, 3.10), .03, .04, wh)
    # boat-shaped cap
    with at(0, 0, 7.95):
        pipe(1.98, 1.4, .22, (0, 0, 0), wd, 40)

        def cap(u, v):
            a, t = u*TAU, v*math.pi/2
            k = math.cos(t)**.62
            return 1.98*k*math.cos(a), (2.20 if math.sin(a) > 0 else 1.95)*k*math.sin(a), .20+1.85*math.sin(t)
        paint(sheet(cap, 56, 16, 'wood~.3#ffffff', 0, soft=80), lambda Q: blend(np.clip(.5+.55*waves(Q, 5, 3, 4)+.10*np.sin(Q[:, 2]*26), 0, 1), '#6b5a40', '#a89062', '#c4ab78'))
        E_ = [cap(u, .01) for u in np.linspace(0, 1, 40, endpoint=False)]
        R_ = [cap(u, .52) for u in np.linspace(0, 1, 40, endpoint=False)]
        T_ = [cap(u, .93) for u in np.linspace(0, 1, 40, endpoint=False)]
        K.thatch([(x*1.04, y*1.04, z-.06) for x, y, z in E_], [(x*1.03, y*1.03, z+.02) for x, y, z in R_], 3, 70, 'wood~.3', closed=True, tint=('#6b5a40', '#bfa674'), t=.12, eave=.12)
        K.thatch([(x*1.03, y*1.03, z) for x, y, z in R_], [(x, y, z+.05) for x, y, z in T_], 3, 44, 'wood~.3', closed=True, tint=('#6b5a40', '#bfa674'), t=.10, eave=.06)
        tube([(0, -1.9, 1.05), (0, -1.0, 1.98), (0, 0, 2.14), (0, 1.3, 1.80), (0, 2.15, .75)], .13, wh, 10, 6, flat=.6)
        extr([(-.72, 0), (.72, 0), (.60, .85), (0, 1.35), (-.60, .85)], .12, (0, -1.82, .22), 'enamel#2f6b4f', 'xz', b=.02)
        extr([(-.80, -.04), (.80, -.04), (.68, .90), (0, 1.47), (-.68, .90)], .08, (0, -1.80, .20), wh, 'xz', b=.02)
        text('1784', .24, (0, -1.89, .34), 'brass')
        # tail pole and struts
        for s in sides():
            beam((s*1.1, 1.55, .3), (s*.18, 3.9, -4.2), .10, .10, wd)
        beam((0, 2.0, .5), (0, 4.05, -4.35), .16, .16, wd)
        lathe([(.0, 0), (.30, 0), (.30, .05), (0, .05)], (0, 3.96, -4.15), 'oak', 18, rot=(60, 0, 0))
    cyl(.19, 1.9, (0, -2.15, 8.62), wd, axis='y', seg=20)
    with node('sails', 0, -3.05, 8.62, (0, 14, 0)):
        cyl(.34, .46, m='blackiron', axis='y', seg=22, b=.04)
        ball(.17, (0, -.28, 0), 'brass', seg=16, rows=10)
        for i in ring(4, 0, axis='y'):
            beam((0, 0, 0), (5.25, 0, 0), .20, .15, wd, (0, 1, 0))
            # lattice twisted along the arm
            for k in range(14):
                x = .85+k*.33
                if k % 2 and k < 13:
                    pass
                a = math.radians(24-22*k/13)
                c_, s_ = math.cos(a), math.sin(a)
                beam((x, .10*s_, -.18), (x, 1.12*-s_*.6, 1.10*c_), .045, .035, 'oak', (1, 0, 0))
            for w in (.36, .72, 1.08):
                q = [(.85+k*.33, -.66*w*math.sin(math.radians(24-22*k/13)), w*math.cos(math.radians(24-22*k/13))) for k in range(0, 14)]
                tube(q, .022, 'oak', 5, 0)
            p = sheet(lambda u, v: (.95+4.15*u, .035-.66*(.08+.98*v)*math.sin(math.radians(24-22*u))+.07*math.sin(math.pi*v)*(1-.4*u)+.012*math.sin(u*40), (.08+.98*v)*math.cos(math.radians(24-22*u))), 26, 6, 'canvas~3#efe4cc', .012, soft=75)
            for u in (.02, .34, .66, .98):
                x = .95+4.15*u
                rod((x, -.12, .02), (x, .06, .12), .012, 'rope', seg=5)
    # doors, windows, sacks of flour, millstone
    K.plankdoor(1.15, 2.0, (0, -2.94, .12), arch=.28, m='enamel#2f6b4f', frame=wh)
    _steps(1.6, .30, .16, 1, (0, -3.05, 0), 'stone')
    for a, z, r in ((90, .95, 2.99), (-90, .95, 2.99)):
        with at(rot=(0, 0, a)):
            K.leaded(.72, .92, (0, -r, z), m=wh, lit='paint#33424c', n=3)
    for a, z in ((0, 4.7), (90, 5.6), (-90, 5.6), (0, 6.6), (180, 5.2)):
        with at(rot=(0, 0, a)):
            r = 2.98-1.14*(z-2.8)/5.18
            window(.56, .74, (0, -r-.02, z), (-12.5, 0, 0), wh, bars=(1, 1))
    for x, y, a in ((1.15, -3.45, 10), (1.72, -3.30, -14), (1.42, -3.32, 30)):
        with at(x, y, .02 if a != 30 else .46, (0, 0, a)):
            blob(.27, (0, 0, .25), 'canvas~1.5#d9c69c', (.92, .75, 1), n=.10, freq=3, sub=2)
            tube([(.06*math.cos(t), .05*math.sin(t), .50) for t in np.linspace(0, TAU, 9)[:-1]], .018, 'rope', 6, 2, True)
            blob(.10, (0, 0, .57), 'canvas~1.5#d9c69c', (1, .8, .7), n=.2, sub=2)
    with at(-1.55, -3.32, .62, (76, 0, 14)):
        pipe(.62, .10, .20, (0, 0, -.10), 'stone~.6#b8b1a2', 32)
        for i in ring(12):
            box(.42, .016, .012, (.36, .03, .098), 'stone#77746c', (0, 0, 8), b=0)


@asset('buildings', 'barn-red', TOWN+' farming-sim', 'farm building')
def _():
    S.budget = 52000
    K.thrift(1.3)
    r, wh, rf = '#9c2c22', 'white', ('#57565a', '#66656a', '#48474b')
    K.walls(8.3, 10.3, .42, m='stone', course=.21, block=.55, depth=.12)
    p = [(-4, 0), (4, 0), (4, 3.4), (2.7, 5.6), (0, 6.9), (-2.7, 5.6), (-4, 3.4)]
    extr(np.array(p)*[.985, .99], 9.86, (0, 0, .42), 'wood#5a1c16', b=0, grain='z')
    g = np.random.default_rng(3)
    top = lambda x: np.interp(abs(x), [0, 2.7, 4], [6.9, 5.6, 3.4])

    def board(x, y0, h, turn, z0=.42, w=.262):
        with at(rot=(0, 0, turn)):
            k = g.uniform(.80, 1.12)
            box(w, .055, h, (x, y0+g.uniform(-.008, .008), z0), 'wood~.8#%02x%02x%02x' % tuple(int(np.clip(int(r[i:i+2], 16)*k, 0, 255)) for i in (1, 3, 5)) if 0 else ('wood~.8#9c2c22', 'wood~.8#8d271e', 'wood~.8#ab3428')[g.integers(3)], b=.007, grain='z')
    for f, L in ((0, 8.0), (180, 8.0)):
        for i in range(30):
            x = -L/2+(i+.5)*L/30
            cut = f == 0 and abs(x) < 1.55
            loft_ = f == 0 and abs(x) < .72
            if cut:
                if loft_:
                    board(x, -4.96, 1.05, f, .42+3.02)
                    board(x, -4.96, top(x)-5.55, f, .42+5.55)
                else:
                    board(x, -4.96, top(x)-3.05, f, .42+3.02)
            else:
                board(x, -4.96, top(x)-.03, f)
    for f in (90, -90):
        for i in range(36):
            board(-5+(i+.5)*10/36, -4.02, 3.36, f)
    # trim boards
    for s in sides():
        for a, b in zip(p[2:6], p[3:7]):
            beam((a[0]*1.0, s*5.04, a[1]+.30), (b[0]*1.0, s*5.04, b[1]+.30), .10, .24, wh)
        for x in sides():
            box(.24, .07, 3.4, (x*3.90, s*5.025, .42), wh, b=.01)
            box(.07, .24, 3.4, (x*4.075, s*4.90, .42), wh, b=.01)
        box(8.0, .06, .18, (0, s*5.035, 3.55), wh, b=.01)
    # gambrel roof in separate shingles, with lifted eaves
    for s in sides():
        for (a0, a1), rows in ((((4.55, 2.92), (2.70, 5.92)), .33), (((2.78, 5.80), (0, 7.14)), .33)):
            a, b = np.array([s*a0[0], 0, a0[1]+.34]), np.array([s*a1[0], 0, a1[1]+.34])
            v = (b-a)/np.linalg.norm(b-a)
            H = np.linalg.norm(b-a)
            u = np.array([0, float(s), 0])
            n_ = np.cross(u, v)
            m_ = (a+b)/2-n_*.09
            beam(m_-v*H/2, m_+v*H/2, 10.9, .09, 'wood#4a3626', tuple(n_))
            K.shingles(a-u*5.5-n_*.02, u, v, 11.0, H, 'stone~.5#5b5a5f', tw=.60, th=.50, t=.035, lap=1.3)
    box(.34, 11.0, .10, (0, 0, 7.44), 'metal#6a6c70', b=.03)
    # hay hood and hoist
    for s in sides():
        beam((s*.95, -5.0, 6.42), (0, -6.6, 7.30), .10, .08, wh)
    beam((0, -5.0, 7.02), (0, -6.6, 7.02), .18, .16, 'walnut')
    for z in (6.80,):
        torus(.11, .03, (0, -6.35, z), 'iron', axis='x', seg=18, seg2=7)
        tube([(0, -6.35, z-.10), (.02, -6.36, 5.4), (0, -6.35, 4.35)], .018, 'rope', 6, 3)
        tube([(0, -6.35, 4.35), (.07, -6.35, 4.24), (.04, -6.35, 4.12), (-.05, -6.35, 4.16)], .018, 'iron', 7, 3)
    # open hay loft
    box(1.44, .10, 1.55, (0, -4.90, 4.42), 'paint#17181b', b=0)
    for s in sides():
        box(.13, .09, 1.68, (s*.78, -5.0, 4.36), wh, b=.01)
        with at(s*.80, -5.06, 4.42, (0, 0, -s*112)):
            box(.72, .05, 1.52, (-s*.36, 0, 0), 'wood~.8#9c2c22', b=.008, grain='z')
            for z in (0, .70, 1.40):
                box(.72, .03, .12, (-s*.36, -.035, z), wh, b=.006)
    box(1.70, .10, .13, (0, -5.0, 6.02), wh, b=.01); box(1.70, .22, .10, (0, -5.02, 4.32), wh, b=.01)
    for i, (x, z) in enumerate(((-.32, 4.44), (.34, 4.44), (.0, 4.86))):
        _bale((x, -4.92, z), .60, .30, .40, i*4)
    # sliding doors with cross braces, on a rail
    box(3.9, .10, .14, (0, -5.10, 3.40), 'iron', b=.015)
    for s in sides():
        with node(f"door_{'l' if s > 0 else 'r'}", s*1.5, -5.12, .42):
            with at(-s*.74, 0, 0):
                for i in range(6):
                    box(.238, .055, 2.95, (-.60+i*.24, 0, 0), ('wood~.8#9c2c22', 'wood~.8#8d271e')[i % 2], b=.007, grain='z')
                for z in (.02, 1.40, 2.78):
                    box(1.45, .045, .17, (0, -.05, z), wh, b=.008)
                for x in sides():
                    box(.15, .049, 2.95, (x*.65, -.051, 0), wh, b=.008)
                for z in (.19, 1.57):
                    beam((-.58, -.048, z), (.58, -.048, z+1.20), .13, .035, wh, (0, 0, 1))
                    beam((.58, -.058, z), (-.58, -.058, z+1.20), .13, .035, wh, (0, 0, 1))
                for x in sides():
                    box(.07, .03, .42, (x*.45, -.03, 2.72), 'blackiron', b=.006)
                    cyl(.075, .05, (x*.45, -.03, 3.06), 'iron', axis='y', seg=16)
                tube([(s*.45, -.08, 1.05), (s*.45, -.16, 1.10), (s*.45, -.16, 1.30), (s*.45, -.08, 1.35)], .017, 'blackiron', 7, 0)
    for f, o, q in ((90, 4.10, (-3, 0, 3)), (-90, 4.10, (-3, 0, 3))):
        for x in q:
            with at(rot=(0, 0, f)):
                window(.95, 1.05, (x, -o+.03, 1.75), frame=wh, bars=(2, 1))
    # cupola with louvres and a cockerel vane
    with at(0, 1.2, 7.05):
        box(1.35, 1.35, .75, m=wh, b=.02)
        for i in ring(4):
            box(.05, 1.0, .78, (.63, 0, .82), 'paint#17181b', b=0)
            for k in range(7):
                box(.10, 1.0, .02, (.67, 0, .85+k*.11), wh, (0, 30, 0), b=0)
            with at(rot=(0, 0, 45)):
                box(.13, .13, .90, (.93, 0, .75), wh, (0, 0, 45), b=.012)
        box(1.52, 1.52, .10, (0, 0, 1.63), wh, b=.02)
        K.spire(1.75, 1.05, (0, 0, 1.73), 'stone~.5#5b5a5f', tw=.24, th=.24)
        cyl(.02, 1.0, (0, 0, 2.7), 'blackiron', seg=8)
        ball(.07, (0, 0, 2.9), 'brass', seg=14)
        for a in (0, 90):
            with at(0, 0, 3.12, (0, 0, a)):
                rod((-.30, 0, 0), (.30, 0, 0), .012, 'blackiron', seg=6)
        with at(0, 0, 3.40, (0, 0, 25)):
            extr(spline([(-.34, .0), (-.10, -.02), (.16, .06), (.24, .26), (.30, .34), (.36, .28), (.42, .30), (.36, .42), (.26, .46), (.16, .34), (-.02, .20), (-.20, .30), (-.36, .40), (-.42, .20)], 3, True), .018, (0, 0, -.02), 'copper#8f6a4a', 'xz', b=.004)
    # yard: bales, churn, fork and wheelbarrow barrel
    for i, (x, y, z, a) in enumerate(((2.55, -5.75, 0, 6), (3.45, -5.70, 0, -4), (2.95, -5.72, .46, 14))):
        _bale((x, y, z), .85, .45, .46, 20+i, a)
    K.cask(.30, .82, (-2.45, -5.55, 0), 'oak')
    with at(-3.1, -5.35, .0, (-12, 6, 0)):
        rod((0, 0, .42), (0, 0, 1.9), .019, 'oak', seg=10)
        for x in (-.10, 0, .10):
            tube([(0, 0, .46), (x, 0, .38), (x, 0, .02)], .009, 'iron', 6, 3)
    for x, y in ((3.9, -5.4), (-4.1, -4.9), (4.4, -3), (-4.4, 2)):
        tuft(18, .36, .03, .26, at_=(x, y, 0))


def _bale(at_, w, d, h, seed=1, a=0.):
    """Bale of straw: bristling block tied with twine."""
    with at(*at_, rot=(0, 0, a)):
        blob(1, (0, 0, h/2), 'straw~.5#d6b45e', (w*.5, d*.5, h*.5), n=.02, sub=1) if 0 else box(w, d, h, m='straw~.5#cfae5a', b=.05)
        g = np.random.default_rng(seed)
        n = 90
        V, F, T = [], [], []
        for i in range(n):
            f = g.integers(4)
            x, z = g.uniform(-w/2, w/2), g.uniform(.02, h-.02)
            if f == 0: q, o = np.array([x, -d/2, z]), np.array([0, -1, 0])
            elif f == 1: q, o = np.array([x, g.uniform(-d/2, d/2), h]), np.array([0, 0, 1])
            else: q, o = np.array([(w/2)*(1 if f == 2 else -1), g.uniform(-d/2, d/2), z]), np.array([1 if f == 2 else -1, 0, 0])
            e = q+o*g.uniform(.02, .07)+g.normal(0, .05, 3)
            t = np.cross(e-q, g.normal(size=3)); t = t/np.linalg.norm(t)*.007
            k = len(V); V += [q-t, q+t, e]; F += [(k, k+1, k+2), (k, k+2, k+1)]; T += [blend(g.uniform(), '#a8842f', '#f0d78a')]*3
        emit(np.array(V), F, 'straw~.5#ffffff', soft=10, tint=np.array(T).reshape(-1, 3))
        for x in sides():
            tube([(x*w*.24, -d/2-.006, .01), (x*w*.24, -d/2-.006, h+.004), (x*w*.24, d/2+.006, h+.004), (x*w*.24, d/2+.006, .01)], .008, 'rope#8a5e30', 5, 0, True)


@asset('buildings', 'lighthouse-striped', TOWN+' naval-combat walking-sim', 'coast tower')
def _():
    S.budget = 50000
    K.thrift(1.8)
    red, wt = ('#b8342a', '#c23c30', '#a82e25'), ('#efe9dc', '#e6dfd0', '#f5f0e6')
    r = lambda z: 2.35-1.0*(z/14.2)**.85
    g = np.random.default_rng(4)
    for i in range(18):
        a = i*TAU/18*1.0+g.uniform(-.1, .1)
        d = 3.55+.85*(i % 3)*.5
        if abs((math.degrees(a)+90+180) % 360-180) < 20:
            continue
        rock(g.uniform(1.4, 2.6), g.uniform(1.2, 2.0), g.uniform(.7, 1.7)*(1.25-.18*(i % 3)), (d*math.cos(a), d*math.sin(a), 0), ('stone#6f6d6a', 'stone#7f7a72', 'stone#5f5e5d')[i % 3], (0, 0, math.degrees(a)), seed=i, cuts=14, sub=2 if i % 3 else 3, soft=24)
    cyl(3.5, 1.0, m='stone#77746c', seg=36, r2=3.35)
    M4.masonry(3.62, 3.45, 0, 1.02, 3, 26, GREY, gap=.03, rough=.05, seed=2, dirt=.3)
    K.cobbles(6.4, 6.4, (0, 0, 1.0), 'stone', .42, .06, inside=lambda x, y: r(0) < math.hypot(x, y) < 3.3) if 0 else None
    lathe([(r(z)-.05, z) for z in np.linspace(0, 14.2, 15)], (0, 0, 1.0), 'plaster#8a5a50', 36)
    holes = ((-90, .62, 0, 2.3), (-60, .34, 4.3, 5.4), (-125, .34, 7.6, 8.7), (-70, .34, 10.9, 11.9), (60, .34, 6.0, 7.1), (150, .34, 9.2, 10.3))
    with at(0, 0, 1.0):
        for i in range(7):
            z0, z1 = i*14.2/7, (i+1)*14.2/7
            M4.masonry(r(z0), r(z1), z0, z1, 4, 17-i//2, red if i % 2 else wt, 'plaster~.8', gap=.014, rough=.012, holes=holes, seed=10+i, dirt=.22 if i == 0 else .06)
        for q, w, z0, z1 in holes[1:]:
            with at(rot=(0, 0, q+90)):
                R = r((z0+z1)/2)
                box(.62, .10, z1-z0, (0, -R+.10, z0), 'glow#ffcf7a*.45', b=0)
                for s in sides():
                    box(.10, .30, z1-z0+.1, (s*.34, -R+.02, z0-.05), 'stone#d8d2c4', b=.015)
                    box(.03, .05, z1-z0, (s*.0, -R+.02, z0), 'white', b=0) if s > 0 else None
                box(.86, .38, .13, (0, -R-.01, z0-.14), 'stone#d8d2c4', b=.02)
                extr(np.vstack([[(-.42, 0), (.42, 0)], arc(.42, 20, 160, 8, 0, -.05)]), .34, (0, -R+.0, z1), 'stone#d8d2c4', 'xz', b=.02)
                box(.60, .04, .035, (0, -R+.02, (z0+z1)/2), 'white', b=0)
        # door with a gabled porch
        with at(0, -r(1)-.02, 0):
            K.plankdoor(1.05, 1.92, (0, -.05, .02), arch=.30, m='enamel#2b4a63', frame='white')
            for s in sides():
                box(.22, .42, 2.05, (s*.80, -.06, 0), 'stone#d8d2c4', b=.03)
                beam((0, -.12, 2.92), (s*1.10, -.12, 2.22), .85, .10, 'stone~.5#4b5058')
            extr([(-.92, 0), (.92, 0), (0, .62)], .34, (0, -.02, 2.16), 'plaster#efe9dc', 'xz', b=.01)
            K.lantern((.0, -.46, 2.02), .9)
    _steps(1.9, .42, 1.02, 5, (0, -3.32, 0))
    # gallery: corbels, deck, balusters
    Z = 15.2
    for i in ring(18, 1.40):
        extr([(-.1, -.02), (.10, -.02), (.62, .46), (.62, .56), (-.1, .56)], .13, (0, 0, Z-.55), 'stone#d8d2c4', b=.015)
    lathe([(0, 0), (2.10, 0), (2.16, .05), (2.16, .15), (2.10, .20), (0, .20)], (0, 0, Z), 'stone#cfc8b8', 44)
    for i in ring(28, 2.02):
        rod((0, 0, Z+.2), (0, 0, Z+1.18), .017, 'blackiron', seg=5)
        ball(.032, (0, 0, Z+1.21), 'blackiron', seg=6, rows=4)
    for z, w in ((1.17, .026), (.80, .014), (.46, .014)):
        torus(2.02, w, (0, 0, Z+z), 'blackiron', seg=40, seg2=5)
    # lantern room with a lens of glass rings
    lathe([(0, 0), (1.22, 0), (1.22, .06), (1.12, .10), (1.12, .52), (1.20, .56), (1.20, .64), (0, .64)], (0, 0, Z+.2), 'enamel#a82e25', 32)
    cyl(1.06, 1.75, (0, 0, Z+.84), 'glass', seg=12, b=0)
    for i in ring(12, 1.08):
        box(.055, .055, 1.75, (0, 0, Z+.84), 'blackiron', b=.008)
    for z in (1.42, 2.0):
        torus(1.08, .018, (0, 0, Z+z), 'blackiron', seg=48, seg2=6)
    cyl(.30, .42, (0, 0, Z+.84), 'brass', seg=22)
    L = [(0, .0)]
    for i in range(11):
        t = (i-5)/5
        q = .52-.20*t*t
        L += [(q-.05, .05+i*.098), (q, .10+i*.098)]
    lathe(L+[(0, 1.14)], (0, 0, Z+1.22), 'glass#dff2f0', 28, soft=20)
    lathe([(0, 0), (.13, .04), (.20, .30), (.20, .62), (.13, .88), (0, .92)], (0, 0, Z+1.32), 'glow#fff0b8*1.6', 18)
    lathe([(0, .02), (1.42, 0), (1.46, .06), (1.40, .12), (1.05, .42), (.62, .74), (.30, .90), (.24, 1.12), (.30, 1.18), (.12, 1.30), (0, 1.34)], (0, 0, Z+2.58), 'enamel#a82e25', 36, sm=2)
    for i in ring(12):
        tube([(1.40, 0, Z+2.72), (1.05, 0, Z+3.02), (.62, 0, Z+3.34), (.32, 0, Z+3.49)], .020, 'enamel#7f231c', 6, 3)
    ball(.17, (0, 0, Z+4.02), 'brass', seg=20)
    cyl(.018, 1.0, (0, 0, Z+4.1), 'iron', seg=8)
    # life ring, rope and weed on the rocks
    with at(1.38, -2.22, 1.02+1.15, (0, 0, 32)):
        torus(.34, .085, (0, 0, 0), 'gloss#f2efe6', axis='y', seg=36, seg2=12)
        for a in range(4):
            torus(.34, .089, (0, 0, 0), 'gloss#c8372d', axis='y', seg=10, seg2=12, arc_=34, rot=(0, 28+a*90, 0))
    for x, y in ((3.6, 2.2), (-3.7, 1.6), (4.1, -1.7), (-4.1, -1.6)):
        tuft(20, .5, .035, .4, at_=(x, y, .9), tint=('#4a5a2a', '#a3a45a'))


@asset('buildings', 'shop-corner-bakery', TOWN+' tycoon life-sim', 'store town')
def _():
    S.budget = 50000
    K.thrift(1.4)
    g, b2, st = 'enamel#25564c', 'brick#b9795a', 'stone#ddd6c6'
    box(7.6, 7.2, .18, (0, -.2, 0), 'concrete', b=.03)
    for i in range(9):
        box(.012, 1.2, .004, (-3.6+i*.9, -3.18, .178), 'paint#17181b', b=0)
    box(6.6, 4.8, 3.3, (0, .5, .18), b2, b=.02); box(6.6, 5.4, 3.7, (0, .2, 3.38), b2, b=.02)
    for x in (-2.11, 0, 2.11):
        pass
    for x in (-3.05, 3.05):
        box(.5, .5, 3.2, (x, -2.24, .18), b2, b=.02)
    for x in (-1.0, 1.0):
        box(.34, .5, 3.2, (x, -2.2, .18), b2, b=.02)
    box(6.5, .5, .62, (0, -2.2, 2.78), b2, b=.02)
    # corner stones and string courses
    for x in sides():
        for y in (-2.5, 2.9):
            for i in range(15):
                k = .10 if i % 2 else 0
                box(.42+k, .52-k, .40, (x*(3.3-.19-k/2), y+(.24-k/2 if y < 0 else -.24+k/2), .58+i*.43), st, b=.03) if i > 6 or y > 0 else None
    for z, w, h in ((3.42, .22, .26), (6.72, .16, .16), (7.08, .40, .20)):
        box(6.6+w*2, 5.4+w*2, h, (0, .2, z), st, b=.05)
    for i in range(24):
        box(.13, .20, .16, (-3.22+i*.28, -2.66, 6.90), st, b=.02)
    box(6.9, 5.7, .44, (0, .2, 7.26), b2, b=.02); box(7.05, 5.85, .10, (0, .2, 7.68), st, b=.03)
    # shopfront
    with at(0, -2.5, .18):
        for x in (-3.2, -1.02, 1.02, 3.2):
            box(.24, .22, 3.02, (x, -.10, 0), g, b=.02)
            box(.15, .03, 2.2, (x, -.22, .45), 'enamel#2f6b5f', b=.01)
            box(.33, .30, .30, (x, -.125, 0), g, b=.02)
            box(.33, .28, .16, (x, -.13, 2.82), g, b=.03)
        for s in sides():
            with at(s*2.11, 0, 0):
                box(1.95, .16, .62, (0, -.08, 0), g, b=.02)
                for x in sides():
                    box(.80, .03, .42, (x*.46, -.175, .10), 'enamel#2f6b5f', b=.012)
                box(1.95, .30, .08, (0, -.12, .62), st, b=.02)
                box(1.92, .06, 2.0, (0, .30, .70), 'glow#ffdca0*.32', b=0)
                for x in (-.95, .95):
                    box(.06, .10, 2.05, (x, -.06, .70), g, b=.01)
                box(1.95, .10, .07, (0, -.06, 2.28), g, b=.01)
                for x in (-.48, 0, .48):
                    box(.04, .06, .48, (x, -.06, 2.33), g, b=.006)
                box(1.90, .012, 2.05, (0, -.075, .70), 'glass', b=0)
                for k in range(3):
                    box(1.86, .34, .035, (0, .11, .80+k*.50), 'oak', b=.006)
                    for x in sides():
                        box(.03, .30, .46, (x*.92, .11, .80+k*.50), 'brass', b=0) if 0 else None
                r_ = np.random.default_rng(3+(s > 0))
                for j in range(5):  # loaves
                    with at(-.72+j*.36, .10, .835, (0, 0, r_.uniform(70, 110))):
                        p = sheet(lambda u, v: tuple(np.array([.155*math.cos(v*math.pi), .085*math.sin(v*math.pi)*math.cos(u*TAU), .070+.070*math.sin(v*math.pi)*math.sin(u*TAU)*(1+.10*math.cos(v*math.pi*7))])), 12, 14, 'food~.6#ffffff', 0, soft=75)
                        paint(p, lambda P: blend(np.clip(P[:, 2]/.14+.25*np.cos(P[:, 0]*62), 0, 1), '#d9a860', '#b06a2c', '#7e4318'))
                for j in range(8):  # buns
                    ball(.082, (-.78+j*.222, .10, 1.385), 'food~.6#c4843c', s=(1, 1, .72), seg=10, rows=6); ball(.05, (-.78+j*.222, .10, 1.432), 'food~.6#e9c98a', s=(1, 1, .3), seg=10, rows=5)
                for j in range(4):  # layer cakes and tarts
                    with at(-.68+j*.45, .10, 1.835):
                        cyl(.13, .02, m='ceramic', seg=20); lathe([(0, 0), (.105, 0), (.108, .10), (.095, .115), (0, .115)], (0, 0, .02), ('food~.6#f3dfe0', 'food~.6#6a3c22', 'food~.6#f4e9c8', 'food~.6#e9a8b4')[j], 22)
                        for t in range(6):
                            ball(.018, (.078*math.cos(t*TAU/6), .078*math.sin(t*TAU/6), .148), 'gloss#c8202a', seg=6, rows=4)
        # door
        box(1.9, .05, 2.9, (0, .28, 0), 'glow#ffdca0*.25', b=0)
        box(1.06, .09, 2.12, (0, .10, .06), g, b=.02)
        box(.74, .02, 1.22, (0, .045, .72), 'glass#dfeef0', b=0); box(.70, .02, 1.18, (0, .052, .74), 'glow#ffe0a8*.45', b=0)
        for z in (.70, 1.94):
            box(.80, .04, .05, (0, .04, z), 'brass', b=.008)
        box(.70, .03, .42, (0, .045, .16), 'enamel#2f6b5f', b=.02)
        tube([(.42, .03, 1.02), (.42, -.05, 1.04), (.42, -.05, 1.36), (.42, .03, 1.38)], .014, 'brass', 8, 0)
        box(1.30, .10, .10, (0, .06, 2.20), g, b=.01)
        for s in sides():
            box(.10, .10, 2.3, (s*.60, .06, 0), g, b=.01)
        box(1.5, .50, .07, (0, -.10, 0), st, b=.02)
        with at(0, .035, 1.50):
            extr(rrect(.34, .17, .03, 4), .008, m='wood#7a4f2c', plane='xz', b=.002); text('OPEN', .085, (0, -.006, -.040), 'white')
        # fascia with gilt letters, awning in scalloped stripes
        box(6.7, .24, .62, (0, -.10, 2.98), g, b=.02); box(6.9, .36, .10, (0, -.14, 3.58), st, b=.03); box(6.5, .02, .50, (0, -.225, 3.04), 'enamel#1d463e', b=.004)
        text('BAKERY', .36, (0, -.245, 3.115), 'gold')
        for s in sides():
            for i in range(2):
                tube([(s*(1.75+.55*i), -.245, 3.30), (s*(2.0+.55*i), -.245, 3.36), (s*(2.25+.55*i), -.245, 3.28)], .012, 'gold', 6, 4)
        n = 18
        for s in sides():
            for i in range(n//2):
                x0 = s*(1.10+.5*(2.15/9)*0)+s*i*2.18/9
                x1 = x0+s*2.18/9
                a_, b_ = min(x0, x1), max(x0, x1)
                c_ = 'cloth~2#e2a83c' if i % 2 else 'cloth~2#f6efdf'
                sheet(lambda u, v: (a_+(b_-a_)*u, -.22-1.05*v, 2.92-.52*v-.05*math.sin(v*math.pi)), 2, 6, c_, .012, soft=70)
                sheet(lambda u, v: (a_+(b_-a_)*u, -1.27-.004*v, 2.40-v*(.13+.07*math.sin(math.pi*u))), 8, 2, c_, .012, soft=70)
            for x in (1.12, 3.24):
                rod((s*x, -.20, 2.35), (s*x, -1.25, 2.40), .014, 'blackiron', seg=7)
    # sash windows above
    for x in (-2.15, 0, 2.15):
        with at(x, -2.5, 4.25):
            box(1.06, .10, 1.72, (0, .02, 0), 'paint#17181b', b=0)
            for z0, y in ((.02, -.045), (.86, -.015)):
                box(.98, .02, .84, (0, y+.02, z0), 'gloss#2b3a44', b=0)
                for z in (0, .80):
                    box(1.0, .05, .055, (0, y, z0+z), 'white', b=.008)
                for q in (-.48, 0, .48):
                    box(.05 if q else .028, .05, .84, (q, y, z0), 'white', b=.008)
            for s in sides():
                box(.15, .14, 1.80, (s*.60, -.04, -.04), st, b=.02)
                sheet(lambda u, v: (s*(.45-.24*u*(1-.55*math.sin(v*math.pi*.5))), -.012-.014*math.sin(u*14), 1.66*v+.02), 12, 6, 'cloth~2#f3ead6', .005, soft=70)
            box(1.50, .30, .11, (0, -.10, -.13), st, b=.02)
            extr([(-.74, 0), (.74, 0), (.84, .26), (-.84, .26)], .16, (0, -.04, 1.72), st, 'xz', b=.02); extr([(-.12, -.03), (.12, -.03), (.17, .32), (-.17, .32)], .22, (0, -.05, 1.72), st, 'xz', b=.02)
            box(1.15, .24, .20, (0, -.22, -.02), 'wood#4f3a28', b=.015)
            foliage([((q, -.24, .27), 1) for q in (-.38, 0, .38)], .18, 12, .12, .06, tint=('#3a6b28', '#8cba4a'))
            for i in range(12):
                blob(.043, (-.52+i*.095, -.30+.04*math.sin(i*2), .31+.06*math.sin(i*1.7)), pick('leaf#d8324e', 'leaf#f3e8ee', 'leaf#e86a9a'), n=.25, sub=1)
    # side wall
    for y in (-1.2, 1.4):
        for f in sides():
            with at(f*3.3, y+.2, 4.25, (0, 0, f*90)):
                window(.95, 1.5, (0, 0, .1), frame='white', bars=(1, 1))
                box(1.30, .22, .20, (0, -.04, 1.66), st, b=.02)
    # hanging sign: a gilt pretzel
    with at(3.42, -2.35, 4.75):
        rod((-.15, 0, .42), (1.10, 0, .42), .024, 'blackiron')
        tube([(-.12, 0, .05), (.25, 0, .05), (.50, 0, .22), (.52, 0, .40)], .016, 'blackiron', 7)
        for x in (.36, .92):
            rod((x, 0, .42), (x, 0, .20), .010, 'blackiron', seg=6)
        with at(.64, 0, -.10):
            t = np.linspace(0, 1, 60)
            a = -math.pi/2+(t-.5)*TAU*1.0
            q = spline([(.05, .02, .02), (-.16, .02, .22), (-.33, 0, .20), (-.36, 0, -.02), (-.22, 0, -.22), (0, 0, -.12), (0, 0, -.12), (.22, 0, -.22), (.36, 0, -.02), (.33, 0, .20), (.16, -.02, .22), (-.05, -.02, .02)], 6)
            u = np.linspace(0, 1, len(q))
            tube(q*[1, 1.6, 1]+[0, 0, .02], .040+.026*np.sin(u*math.pi)**2, 'food~.6#a65f24', 12, 0)
            for i in range(18):
                k = q[int(8+i*3.0) % len(q)]
                box(.022, .018, .018, (k[0], -.062, k[2]+.02), 'white', (i*40, i*70, 0), b=.004, c=True)
    # roof: chimney, skylight, vent
    with at(2.2, 1.6, 7.7):
        box(.85, .85, 1.15, m=b2, b=.015); box(1.0, 1.0, .12, (0, 0, 1.15), st, b=.03)
        for s in sides():
            lathe([(0, 0), (.13, 0), (.11, .06), (.11, .34), (.14, .37), (.14, .42), (.08, .42), (.08, .1), (0, .1)], (s*.2, 0, 1.27), 'terracotta', 16)
    with at(-1.6, .6, 7.68):
        lathe([(0, 0), (.30, 0), (.30, .55), (.42, .58), (.42, .64), (0, .82)], m='metal', seg=20)
    # pavement: menu board, planters, crate of flour
    with at(1.55, -3.35, .18, (0, 0, -14)):
        for s in sides():
            with at(0, s*.17, 0, (s*12, 0, 0)):
                box(.62, .03, .98, m='oak', b=.01); box(.52, .012, .74, (0, s*.02, .16), 'paint#17181b', b=.002)
                if s < 0:
                    text('FRESH', .10, (0, -.030, .72), 'white'); text('BREAD', .10, (0, -.030, .58), 'cloth#f0c040')
                    for i in range(3):
                        box(.30-.05*i, .004, .012, (0, -.028, .48-.07*i), 'white', b=0)
    for x in (-3.45, 3.45):
        with at(x*.99, -3.05, .18):
            box(.46, .46, .44, m=g, b=.02, taper=1.12)
            foliage([((0, 0, .86), 1), ((0, 0, 1.18), 1)], .34, 40, .15, .08, tint=('#24501f', '#5f9a3a'))
            cyl(.025, .6, (0, 0, .4), 'wood#5a4632', seg=8)
    K.lantern((-1.02, -2.86, 2.62), .9); K.lantern((1.02, -2.86, 2.62), .9)


@asset('buildings', 'wizard-tower-crooked', TOWN+' mmorpg-lite god-game', 'magic fantasy')
def _():
    S.budget = 52000
    K.thrift(1.8)
    ston = ('#8a8494', '#9d96a8', '#746e80')
    rf = ('#43347c', '#54429a', '#372a68')
    lit = 'glow#ffc04a*.8'
    lean = lambda z: np.interp(z, [0, 2.5, 5.2, 7.6, 10.0, 12.2, 14.2, 15.4], [0, .34, -.10, .10, .12, .28, .92, 1.75])
    sag = lambda z: np.interp(z, [0, 4, 9, 14, 16], [0, .10, -.08, .10, .35])
    holes = ((-90, .72, 0, 2.3), (-52, .36, 3.0, 4.2), (-128, .36, 4.6, 5.8), (0, .36, 5.2, 6.3), (120, .36, 3.6, 4.8))
    n0 = len(S.parts)
    prof = [(0, 2.35), (.6, 1.98), (2.5, 1.66), (5.2, 1.48), (7.3, 1.62)]
    rad = lambda z: np.interp(z, [a for a, _ in prof], [b for _, b in prof])
    for (z0, r0), (z1, r1) in zip(prof, prof[1:]):
        M4.masonry(r0, r1, z0, z1, max(2, round((z1-z0)/.44)), 14, ston, 'stone', gap=.022, rough=.05, holes=holes, seed=int(z0*10)+3, dirt=.25 if z0 < 1 else 0)
    for z0, z1 in zip(np.linspace(0, 7.3, 9), np.linspace(0, 7.3, 9)[1:]):
        lathe([(rad(z0)-.09, z0), (rad(z1)-.09, z1)], m='stone#4a4552', seg=26)

    def arch(w, z=0.):
        return np.vstack([[(-w, 0), (w, 0)], arc(w, 0, 180, 10, 0, z)])
    for q, w, z0, z1 in holes[1:]:
        with at(rot=(0, 0, q+90)):
            R = rad((z0+z1)/2)
            extr(arch(.27, z1-z0-.36), .06, (0, -R+.06, z0+.03), lit, 'xz', b=0)
            K.archstones(.30, 7, (0, -R+.0, z1-.36), 'stone#b5aec0', w=.16, d=.30)
            for s in sides():
                box(.15, .30, z1-z0-.36, (s*.38, -R, z0), 'stone#b5aec0', b=.02)
            box(.98, .40, .12, (0, -R-.02, z0-.11), 'stone#b5aec0', b=.02)
            for x in (-.09, .09):
                rod((x, -R+.0, z0), (x, -R+.0, z1-.08), .010, 'blackiron', seg=6)
            rod((-.27, -R, (z0+z1)/2-.1), (.27, -R, (z0+z1)/2-.1), .010, 'blackiron', seg=6)
    # jettied study: eight timbered walls
    Z = 7.3
    for i in ring(8, 0, 22.5):
        extr([(1.35, -.95), (1.50, -.95), (2.12, .05), (2.12, .20), (1.35, .20)], .15, (0, 0, Z), 'walnut', b=.02)
    lathe([(0, 0), (2.18, 0), (2.18, .14), (0, .14)], (0, 0, Z+.14), 'walnut', 8, soft=20, rot=(0, 0, 22.5))
    w8 = 2*2.0*math.tan(math.pi/8)
    for i in ring(8, 0, 0):
        with at(rot=(0, 0, 90)):
            hole = ((-.42, .42, .55, 1.75),) if i % 2 == 0 or i == 5 else ()
            K.tframe(w8+.02, 2.25, (0, -2.0, Z+.28), nx=2 if not hole else 3, holes=hole, infill='plaster#ddd3e4', m='walnut', t=.13)
            if hole:
                K.leaded(.78, 1.12, (0, -2.045, Z+.86), n=4, lit=lit)
    # the long bent hat of a roof
    zb = Z+2.45
    hat = [(2.72, 0), (2.05, .75), (1.42, 1.95), (.86, 3.35), (.38, 4.7), (.05, 5.75)]
    lathe([(0, .02)]+[(a*.975, b) for a, b in hat], (0, 0, zb), 'wood#2f2740', 24)
    for (r0, z0), (r1, z1) in zip(hat, hat[1:]):
        M4.shingles(r0, zb+z0, r1, zb+z1, max(3, round(math.hypot(r0-r1, z1-z0)/.36)), .36, rf, 'stone~.4', t=.045, seed=int(z0*7)+1)
    torus(2.70, .06, (0, 0, zb), 'walnut', seg=44, seg2=8)
    # dormer
    for a in (-90,):
        with at(rot=(0, 0, a+90)):
            with at(0, -1.75, zb+.72):
                box(.92, 1.0, .85, (0, .15, 0), 'plaster#ddd3e4', b=.02)
                K.leaded(.56, .62, (0, -.36, .12), n=3, lit=lit)
                for s in sides():
                    box(.11, .10, .95, (s*.44, -.38, -.04), 'walnut', b=.012)
                    K.shingles((s*.70, -.62 if s > 0 else .80, .72), (0, s, 0), (-s*.70, 0, .72), 1.42, 1.0, 'stone~.4#4c3c8c', tw=.24, th=.26, t=.035)
                extr([(-.52, 0), (.52, 0), (0, .60)], .90, (0, .14, .82), 'plaster#ddd3e4', 'xz', b=.01)
    lathe([(0, 0), (.10, 0), (.12, .10), (.05, .18), (0, .20)], (0, 0, zb+5.68), 'brass', 14)
    with at(0, 0, zb+6.12):
        for k in range(3):
            torus(.30-.03*k, .016, (0, 0, 0), 'brass', (k*55, k*40, 0), 34, 7)
        blob(.155, m='glow#ffe07a*1.4', n=0, sub=2)
    # leaning side turret held by a bracket
    with at(1.78, .1, 4.9):
        lathe([(0, -1.25), (.10, -1.2), (.18, -.95), (.62, -.12), (.72, 0), (0, 0)], m='stone#8a8494', seg=16)
        M4.masonry(.74, .72, 0, 1.55, 5, 9, ston, 'stone', gap=.018, rough=.02, holes=((-60, .20, .45, 1.15), (30, .20, .45, 1.15)), seed=8, dirt=0)
        cyl(.66, 1.55, m='stone#4a4552', seg=18, b=0)
        for a in (-60, 30):
            with at(rot=(0, 0, a+90)):
                extr(arch(.17, .55), .08, (0, -.68, .45), lit, 'xz', b=0)
                rod((0, -.74, .45), (0, -.74, 1.15), .010, 'blackiron', seg=6)
        lathe([(0, .02), (.98, 0), (.06, 1.95), (0, 1.95)], (0, 0, 1.55), 'wood#2f2740', 16)
        M4.shingles(1.04, 1.52, .06, 3.55, 7, .30, rf, 'stone~.4', t=.04, seed=5)
        lathe([(0, 0), (.06, 0), (.08, .06), (.02, .14), (0, .32)], (0, 0, 3.48), 'brass', 12)
    # telescope balcony
    with at(-1.75, -.55, Z+.30):
        pass
    with at(-2.22, -.0, Z+1.55, (0, -34, 0)):
        lathe([(0, 0), (.09, 0), (.09, .55), (.115, .56), (.115, 1.05), (.14, 1.06), (.14, 1.45), (.12, 1.47), (.10, 1.44), (0, 1.44)], (0, 0, -.45), 'brass', 22)
    # bend everything built so far along the crooked spine
    for p in S.parts[n0:]:
        z = p.V[:, 2].copy()
        p.V[:, 0] += lean(z)
        p.V[:, 1] += sag(z)
    # door, steps and lamp stay upright
    with at(0, -2.10, 0):
        K.archstones(.66, 11, (0, -.04, 1.45), 'stone#b5aec0', w=.24, d=.52)
        for s in sides():
            for i in range(4):
                slabstone(.27, .52, .36, (s*.79, -.04, i*.362), 'stone#b5aec0', rough=.01, n=5, seed=i+7*(s > 0))
        K.plankdoor(1.22, 1.46, (0, .06, 0), arch=.60, m='enamel#3f7a78', frame='walnut')
        with at(0, -.03, 1.52):
            extr(star(5, .13, .055), .02, m='brass', plane='xz', b=.004)
    _steps(1.9, .34, .22, 2, (0, -2.35, 0), 'stone#9d96a8')
    for s in sides():
        with at(s*1.15, -2.55, 0):
            slabstone(.34, .34, .62, m='stone#746e80', n=5, seed=4+(s > 0))
            K.lantern((0, 0, .62), 1.15, glow='glow#8ad8ff*1.5')
    for i in range(10):
        a = i*2.4+.5
        if abs((math.degrees(a)+90+180) % 360-180) > 34:
            rock(rand(.5, .9), rand(.4, .7), rand(.3, .55), (2.45*math.cos(a), 2.45*math.sin(a), 0), 'stone#746e80', seed=i, sub=2)
    _ivy([(1.95, -1.2, .1), (1.95, -1.05, 1.4), (1.98, -.95, 2.5), (1.62, -1.05, 3.6), (1.35, -1.05, 4.4)], 16, .36, ('#2f5030', '#7a9a5a'))
    for x, y, k in ((-1.75, -2.35, 1.), (-2.05, -2.15, .7), (-1.55, -2.62, .55), (2.2, -2.1, .85)):
        with at(x, y, 0, (rand(-6, 6), rand(-6, 6), 0), k):
            lathe([(0, 0), (.09, 0), (.065, .16), (.06, .34), (0, .34)], m='plaster#e6dcc8', seg=14)
            lathe([(0, .02), (.27, -.03), (.29, .02), (.24, .12), (.12, .21), (0, .24)], (0, 0, .30), 'gloss#7a3fa8', 24, sm=2)
            for i, (a, b) in enumerate(dots(5, .19)):
                ball(.028, (a, b, .53-.95*(a*a+b*b)*1.9), 'glow#c8f0ff*.8', s=(1, 1, .5), seg=6, rows=2)


@asset('buildings', 'viking-longhouse', TOWN+' survival-crafting', 'house norse')
def _():
    S.budget = 48000
    K.thrift(2.3)
    n = 34
    wd, dk = 'wood#5f4229', 'wood#3f2c1e'
    wide = lambda x: 1-.17*(x/6.2)**2
    rid = lambda x: 4.45+.85*(x/6.2)**2
    X = np.linspace(-6.45, 6.45, n)
    # turf-backed stone footing
    for s in sides():
        for i in range(11):
            x = -5.65+i*1.13
            slabstone(1.08, .55, .42, (x, s*2.56*wide(x), -.02), pick('stone', 'stone#7f7b73', 'stone#99948a'), (0, 0, rand(-4, 4)), rough=.03, n=4, seed=i+40*(s > 0))
    for s in sides():
        P = [(x, s*2.95*wide(x), 1.02) for x in X]
        M_ = [(x, s*1.62*wide(x), .52*rid(x)+.48*1.02+.42) for x in X]
        Q = [(x, s*.10, rid(x)) for x in X]
        if s > 0:
            P, M_, Q = P[::-1], M_[::-1], Q[::-1]
        K.thatch(P, np.asarray(M_)+(np.asarray(M_)-np.asarray(P))*.10, 5, 46, 'straw~2', tint=('#57431f', '#dcbc78'), t=.17, lap=.95, eave=.30, rag=.22)
        K.thatch(M_, Q, 4, 46, 'straw~2', tint=('#5f4a26', '#e4c684'), t=.15, lap=.95, eave=.16, rag=.20)
        # rope net with weights
        for x in np.linspace(-5.2, 5.2, 7):
            w = wide(x)
            q = [(x, 0, rid(x)+.20), (x+.1, s*1.62*w, .52*rid(x)+.49+.62), (x, s*2.98*w, 1.12), (x, s*3.05*w, .72)]
            tube(q, .022, 'leaf#a98d5d', 5, 4)
            rock(.22, .20, .24, (x, s*3.05*w, .50), 'stone', seed=int(x*9)+99, sub=2)
    q = [(x, 0, rid(x)+.08) for x in X]
    tube(q, .17, 'straw~.8#7a6238', 10, 0)
    for x in np.linspace(-5.6, 5.6, 17):
        for s in sides():
            rod((x-.10*s, -s*.12, rid(x)+.02), (x+.12*s, s*.40, rid(x)+.42) if 0 else (x+.10*s, s*.34, rid(x)-.06), .030, dk, seg=7)
    # plank walls between posts, leaning buttresses
    g = np.random.default_rng(7)
    for s in sides():
        for i in range(26):
            x = -5.65+i*11.3/25
            box(.42, .10, 1.32, (x, s*2.30*wide(x), .02), ('wood~.8#6a4a2e', 'wood~.8#76553a', 'wood~.8#5c3f27')[g.integers(3)], (0, 0, g.uniform(-2, 2)), b=.012, grain='z')
        for x in np.linspace(-5.4, 5.4, 10):
            box(.20, .20, 1.45, (x, s*2.42*wide(x), 0), dk, b=.03, grain='z')
            beam((x, s*(2.42*wide(x)+.98), 0), (x, s*(2.42*wide(x)+.06), 1.42), .15, .15, wd)
    for e in sides():
        with at(e*5.78, 0, 0, (0, 0, 90*e)):
            for i in range(-7, 8):
                y = i*.30
                if e < 0 and abs(y) < .68:
                    box(.29, .11, 4.72-1.35*abs(y)-2.25, (y, 0, 2.25), ('wood~.8#6a4a2e', 'wood~.8#76553a')[i % 2], b=.012, grain='z')
                else:
                    box(.29, .11, 4.72-1.42*abs(y), (y, 0, 0), ('wood~.8#6a4a2e', 'wood~.8#76553a')[i % 2], b=.012, grain='z')
            box(4.3, .16, .20, (0, -.07, 1.42 if e > 0 else 2.24), dk, b=.02) if e > 0 else box(2.6, .16, .20, (0, -.07, 2.24), dk, b=.02)
            # carved bargeboards that cross into dragon heads
            for s in sides():
                pts = spline([(s*3.05, -.42, .72), (s*1.62, -.46, 2.98), (0, -.50, 5.32), (-s*.42, -.54, 5.98), (-s*.50, -.60, 6.52), (-s*.86, -.70, 6.92), (-s*1.26, -.76, 6.76)], 6)
                u = np.linspace(0, 1, len(pts))
                tube(pts, np.interp(u, [0, .62, .80, .90, 1], [.17, .155, .135, .165, .075]), wd, 10, 0, flat=.62)
                h_ = pts[-7]
                for k in range(3):
                    tube([h_+[0, -.02, .08], h_+[s*(.10+.12*k), -.02, .28-.05*k], h_+[s*(.26+.13*k), 0, .30-.09*k]], [.055, .035, .008], wd, 8, 4)
                ball(.045, h_+[-s*.12, -.12, .06], 'brass', seg=8)
                j_ = pts[-1]
                tube([h_+[-s*.05, 0, -.14], j_+[s*.05, 0, -.20], j_+[-s*.02, 0, -.24]], [.075, .05, .015], wd, 8, 3)
                # spiral carving in relief
                for t in np.linspace(.14, .50, 3):
                    c = pts[int(t*(len(pts)-1))]
                    a = np.linspace(0, 4.2*math.pi, 12)
                    tube([(c[0]+.012*b*math.cos(b*1.0+t*30)*.55, c[1]-.105, c[2]+.012*b*math.sin(b+t*30)*.55) for b in a], .013, 'wood#c79a5e', 4, 0)
    # entrance
    with at(-5.86, 0, 0, (0, 0, -90)):
        K.plankdoor(1.18, 2.02, (0, -.02, 0), m='wood#5a3a22', frame=dk, n=6)
        for s in sides():
            lathe([(0, 0), (.13, 0), (.13, .18), (.10, .22), (.115, 1.0), (.10, 1.78), (.14, 1.84), (.14, 2.2), (0, 2.2)], (s*.86, -.10, 0), wd, 14)
            for z in np.linspace(.35, 1.65, 4):
                torus(.112, .016, (s*.86, -.10, z), 'wood#c79a5e', (0, s*24, 0), 18, 6)
            M4.torch((s*1.30, -.06, 1.72), .42, 1.0)
        for x, c, k in ((-1.95, '#2f5a7a', 0), (1.95, '#8f2f28', 1), (0, '#c79a3e', 2)):
            with at(x if k < 2 else 0, -.17 if k < 2 else -.20, 1.42 if k < 2 else 3.10, (90, 0, k*20)):
                r = .46
                lathe([(0, 0), (r, 0), (r, .035), (r*.5, .055), (0, .062)], m='wood'+c, seg=32)
                for i in ring(4):
                    extr([(.10, -.02), (r*.94, -.16), (r*.94, .16), (.10, .02)], .006, (0, 0, .045), 'wood#e6dcc6', 'xy', b=0, rot=(0, 3.5, 0)) if k != 1 else None
                torus(r, .026, (0, 0, .022), 'iron', seg=40, seg2=8)
                lathe([(.13, .05), (.12, .07), (.07, .13), (0, .15)], m='iron', seg=20)
                for i in ring(12, r):
                    ball(.016, (0, 0, .046), 'brass', seg=6, rows=3)
    # smoke hood, woodpile, barrels, drying fish
    with at(1.2, 0, rid(1.2)+.05):
        for x in sides():
            for y in sides():
                box(.09, .09, .55, (x*.42, y*.30, 0), dk, b=.01)
        for s in sides():
            beam((0, s*.02, .98), (0, s*.62, .46), 1.25, .06, 'wood#6a4a2e', (0, s, 1))
    for i in range(14):
        row = (i >= 5)+(i >= 9)+(i >= 12)
        k = i-(0, 5, 9, 12)[row]
        with at(-3.8+k*.27+row*.135, -3.52, .13+row*.235, (90, 0, 0)):
            cyl(.128, .75, (0, 0, -.375), 'wood~.4#6b5440', seg=12, b=0); cyl(.112, .764, (0, 0, -.382), 'wood~.4#d0a468', seg=12, b=0)
    K.cask(.30, .80, (-6.55, 1.95, 0), 'oak'); K.cask(.26, .70, (-6.60, -2.05, 0), 'oak')
    for x, y in ((-6.3, 2.9), (6.4, -1.9), (4.0, -3.6), (0.4, -3.7), (6.3, 2.1)):
        tuft(18, .34, .03, .30, at_=(x, y, 0))
    for x, y, z in ((-2.8, -2.2, 2.9), (2.9, -1.9, 3.1), (4.6, -2.1, 2.7), (.2, -2.5, 2.3)):
        tuft(26, .20, .03, .55, at_=(x, y, z-.06), tint=('#5a6a2e', '#a0ac58'))


@asset('buildings', 'tent-market-desert', TOWN+' open-world-adventure', 'bazaar arabian')
def _():
    S.budget = 40000
    S.lean *= 2
    n = 12
    A = lambda t: t/n*TAU+math.pi/12
    R0 = 2.7
    red, cr = lin('#b5432a'), lin('#ecd9ae')

    def drape(u, v):
        t = u*n
        f = abs(math.sin(math.pi*t))
        r = R0*v
        return r*math.cos(A(t)), r*math.sin(A(t)), 3.95-1.72*v**.58-.17*f*v**1.6-.03*math.sin(v*math.pi)
    p = sheet(drape, n*6, 11, 'cloth~2#ffffff', .014, soft=75)

    def stripe(P):
        a = (np.arctan2(P[:, 1], P[:, 0])-math.pi/12) % TAU/TAU*n
        r = np.hypot(P[:, 0], P[:, 1])/R0
        c = np.where(((a*2) % 2 < 1)[:, None], red, cr)
        c = np.where((np.abs(r-.93) < .035)[:, None], lin('#d9a53a'), c)
        return c*np.clip(1+.10*waves(P, 3, 4, 3), .8, 1.1)[:, None]*(.80+.20*np.clip(r*1.5, 0, 1))[:, None]
    paint(p, stripe)

    def vall(u, v):
        t = u*n
        a = drape(u, 1)
        sc = .30+.17*abs(math.sin(math.pi*t*2))
        k = 1+.03*v+.012*math.sin(t*9)*v
        return a[0]*k, a[1]*k, a[2]-sc*v
    paint(sheet(vall, n*6, 2, 'cloth~2#ffffff', .012, soft=75), lambda P: np.where((np.sin((np.arctan2(P[:, 1], P[:, 0])-math.pi/12)*n) > 0)[:, None], red, cr))
    # gold fringe with tassels
    for u in np.linspace(0, 1, n*2, endpoint=False):
        x, y, z = vall(u, 1)
        lathe([(0, 0), (.022, .015), (.016, .10), (.024, .13), (0, .15)], (x, y, z-.135), 'velvet#e0b040', 6)
    for k in range(n):
        x, y, z = drape(k/n, 1)
        a = A(k)
        if k not in (8, 9):
            lathe([(0, 0), (.075, 0), (.075, .10), (.048, .14), (.042, 1.0), (.055, 1.06), (.042, 1.12), (.040, z-.06), (0, z-.06)], (x*.985, y*.985, 0), 'wood#5f3b22', 12)
        ball(.062, (x, y, z+.03), 'gold', seg=10)
        e = np.array([x, y, 0])*1.52
        if k not in (8, 9):
            tube([(x, y, z), tuple(np.array([x, y, 0])*1.26+[0, 0, z*.47]), tuple(e+[0, 0, .06])], .013, 'rope~1.5', 6, 4)
            with at(*e, rot=(0, 0, math.degrees(a))):
                rod((-.10, 0, -.02) if 0 else (-.05, 0, .20), (.03, 0, 0), .028, 'wood#5f3b22', r2=.016, seg=8)
    # back curtains between the poles, tied at the sides
    for k in (0, 1, 2, 3, 4, 5, 11):
        a0, a1 = A(k), A(k+1)
        p0, p1 = np.array([math.cos(a0), math.sin(a0)])*R0*.965, np.array([math.cos(a1), math.sin(a1)])*R0*.965
        zt = drape(k/n, 1)[2]-.05
        q = sheet(lambda u, v: (*(p0+(p1-p0)*u+np.array([math.cos((a0+a1)/2), math.sin((a0+a1)/2)])*.075*math.sin(u*math.pi*8)*(.5+.5*v)), zt*(1-v)+.03), 20, 3, 'cloth~2#ffffff', .010, soft=75)
        c_ = ('#8a2f3c', '#c9924a')[k % 2]
        paint(q, lambda P: np.where(((P[:, 2] < .28) & (P[:, 2] > .16))[:, None], lin('#e0b45a'), lin(c_))*np.clip(1+.12*waves(P, 4, k, 3), .8, 1.1)[:, None])
    cyl(.075, 4.0, m='wood#5f3b22', seg=16)
    for z in np.linspace(.4, 3.2, 3):
        torus(.078, .012, (0, 0, z), 'gold', seg=12, seg2=5)
    lathe([(0, 0), (.13, 0), (.20, .13), (.07, .26), (.11, .36), (.05, .46), (.025, .75), (0, .78)], (0, 0, 3.88), 'gold', 20, sm=2)

    # rugs with woven patterns
    def rug(x, y, a, w, d, cs, z):
        def pat(P):
            u, v = np.abs(P[:, 0])/(w/2), np.abs(P[:, 1])/(d/2)
            m_ = np.maximum(1-(1-u)*w/min(w, d), 1-(1-v)*d/min(w, d))
            c = np.tile(lin(cs[0]), (len(P), 1))
            dia = np.abs(((P[:, 0]/.30) % 1)-.5)+np.abs(((P[:, 1]/.30) % 1)-.5)
            c = np.where((dia < .30)[:, None], lin(cs[2]), c); c = np.where((dia < .14)[:, None], lin(cs[1]), c)
            med = np.abs(P[:, 0])/(w*.26)+np.abs(P[:, 1])/(d*.30)
            c = np.where((med < 1)[:, None], lin(cs[1]), c); c = np.where((med < .80)[:, None], lin(cs[0]), c); c = np.where((med < .42)[:, None], lin(cs[2]), c); c = np.where((med < .2)[:, None], lin(cs[1]), c)
            c = np.where((m_ > .72)[:, None], lin(cs[1]), c); zig = np.abs(((np.where(u*w > v*d, P[:, 1], P[:, 0])/.12) % 1)-.5)
            c = np.where(((m_ > .76) & (m_ < .92) & (zig < .26))[:, None], lin(cs[2]), c)
            return np.where((m_ > .95)[:, None], lin(cs[0])*.6, c)
        with at(x, y, z, (0, 0, a)):
            nx, ny = int(w/.06), int(d/.06)
            q = sheet(lambda u, v: ((u-.5)*w, (v-.5)*d, .012+.006*math.sin(u*9)*math.sin(v*7)), min(nx, 64), min(ny, 48), 'knit~.6#ffffff', 0, soft=80)
            paint(q, pat)
            box(w*.99, d*.99, .004, (0, 0, 0), 'cloth'+cs[0], b=0)
            for s in sides():
                for i in range(int(w/.2)):
                    e = -w/2+.10+i*.20
                    tube([(e, s*d/2, .010), (e+rand(-.015, .015), s*(d/2+.05), .010), (e+rand(-.02, .02), s*(d/2+.10), .006)], .008, 'rope#e6d6b0', 4, 0)
    rug(0, -.65, 0, 2.7, 1.75, ('#7f2430', '#e0c48a', '#2f4f6b'), .004)
    rug(-.95, .95, 28, 1.9, 1.2, ('#2f5a52', '#e6cf98', '#a8432c'), .020)
    rug(1.15, .85, -30, 1.7, 1.1, ('#8a4a1e', '#ecd8a4', '#5a2a4e'), .022)
    # cushions round a brass tray table
    for i, (x, y, a, c) in enumerate(((-1.05, -.72, 82, '#b5432a'), (1.05, -.72, -80, '#5a3a78'), (-.55, .22, 20, '#d9a53a'), (.55, .24, -18, '#2f7a6b'), (0, -1.62, 4, '#a82f5a'))):
        pillow((x, y, .15), (0, 0, a), .72, .56, .26, 'velvet'+c, 'cloth#d9a53a', i, (12, 9))
    for x, y, a, c in ((-.98, .95, 15, '#8a2f3c'), (1.05, 1.0, -20, '#c9924a')):
        pillow((x, y, .18), (0, 0, a), 1.0, .60, .32, 'velvet'+c, 'gold', 5, (16, 12))
        pillow((x*1.05, y+.40, .52), (62, 0, a), .62, .46, .20, 'velvet#2f4f6b' if x < 0 else 'velvet#b5432a', 'cloth#d9a53a', 7, (14, 10))
    with at(0, -.72, 0):
        for i in ring(8, .27):
            tube([(0, 0, .02), (.05, 0, .16), (-.02, 0, .30)], [.016, .020, .016], 'walnut', 8, 4)
        torus(.26, .014, (0, 0, .09), 'walnut', seg=30, seg2=7)
        lathe([(0, .30), (.42, .30), (.45, .325), (.462, .325), (.455, .305), (.42, .288), (0, .288)], m='gold', seg=44)
        for i in ring(10, .34):
            ball(.018, (0, 0, .302), 'gold', s=(1.4, .7, .3), seg=6, rows=4)
        with at(0, .05, .30):
            lathe([(0, 0), (.075, 0), (.06, .02), (.10, .08), (.105, .13), (.07, .20), (.035, .24), (.04, .27), (.055, .28), (.03, .33), (.012, .36), (.02, .38), (0, .40)], m='silver', seg=26, sm=2)
            tube([(.09, 0, .09), (.17, 0, .13), (.18, 0, .22), (.22, 0, .27)], [.022, .015, .011, .009], 'silver', 10, 5)
            tube([(-.08, 0, .20), (-.17, 0, .22), (-.18, 0, .12), (-.10, 0, .06)], .010, 'silver', 8, 5)
        for i in range(4):
            a = -2.6+i*.75
            with at(.29*math.cos(a), .27*math.sin(a), .302):
                lathe([(0, 0), (.026, 0), (.024, .03), (.033, .07), (.030, .07), (.021, .03), (0, .008)], m='glass#e8d0a0', seg=16); cyl(.024, .035, (0, 0, .012), 'liquid#a8551a', seg=14)
        for i in range(9):
            a = i*2.4
            blob(.026, (-.20+.035*math.cos(a)*math.sqrt(i/9)*1.6, .16+.035*math.sin(a)*math.sqrt(i/9)*1.6, .325+.02*(i < 4)), 'gloss#6a3418', (1.3, .8, .7), n=.08, sub=1)
    # spice sacks and clay jars at the front corner
    for i, (x, y, c) in enumerate(((1.55, -1.85, '#c8501e'), (1.95, -1.50, '#e0a820'), (2.12, -1.95, '#8a3020'), (-1.70, -1.80, '#6f8a2e'), (-2.05, -1.42, '#d8b878'))):
        with at(x, y, 0):
            lathe([(0, 0), (.17, .01), (.215, .10), (.20, .26), (.17, .33), (.205, .37), (.225, .345), (.215, .30)], m='canvas~1.5#b99a68', seg=22, sm=2)
            sheet(lambda u, v: (.172*v*math.cos(u*TAU), .172*v*math.sin(u*TAU), .50-.17*v**1.3+.008*math.sin(u*40)*v), 20, 5, 'cloth~.5'+c, 0, soft=80)
    for x, y, k, c in ((-2.05, .55, 1.15, 'ceramic#b9643f'), (-2.18, -.05, .8, 'ceramic#3a6a80'), (2.12, .35, 1.0, 'ceramic#c08a3a')):
        with at(x, y, 0, s=k):
            lathe([(0, 0), (.12, 0), (.24, .20), (.26, .38), (.17, .58), (.09, .66), (.09, .74), (.125, .77), (.10, .77), (.07, .70), (0, .66)], m=c, seg=28, sm=2)
            for z, r_ in ((.30, .262), (.44, .252)):
                torus(r_, .009, (0, 0, z), 'gold' if c != 'ceramic#b9643f' else 'gold', seg=30, seg2=6)
    # hanging lanterns with coloured glass
    for a, r_, z, c in ((-95, 1.65, 1.92, '#ff8a3a'), (-35, 1.7, 1.95, '#5ad0c0'), (-150, 1.7, 1.90, '#e04a7a'), (90, 1.2, 2.05, '#ffb84a')):
        x, y = r_*math.cos(math.radians(a)), r_*math.sin(math.radians(a))
        zz = 3.95-1.72*(r_/R0)**.58
        chain((x, y, zz-.1), (x, y, z+.44), .05, .006, 'gold')
        with at(x, y, z):
            lathe([(0, 0), (.03, .015), (.04, .05), (.11, .12), (.115, .14), (0, .14)], m='gold', seg=16)
            lathe([(.105, .14), (.13, .22), (.105, .30)], m='glow'+c+'*.9', seg=8, soft=20)
            for i in ring(4, 0):
                tube([(.108, 0, .14), (.134, 0, .22), (.108, 0, .30)], .006, 'gold', 5, 3)
            lathe([(.12, .30), (.115, .32), (.06, .38), (.03, .40), (.02, .44), (0, .45)], m='gold', seg=16)
    K.cask(.0001, .0001) if 0 else None


@asset('buildings', 'factory-smokestacks', TOWN+' factory-automation', 'industrial')
def _():
    S.budget = 52000
    K.thrift(3)
    al, br, ir = 'metal#9fa6aa', 'brick#a05a44', 'metal#4e565c'
    st = 'stone#b5ae9f'
    box(15.4, 13.4, .30, (0, .2, 0), 'concrete', b=.04)
    box(13, 8, 4.7, (0, 1.6, .3), br, b=.02)
    box(13.3, 8.3, .55, (0, 1.6, .3), st, b=.04)
    for i in range(7):
        x = -6.3+i*2.1
        box(.52, .28, 4.75, (x, -2.46, .3), 'brick#8a4634', b=.02)
        box(.62, .36, .20, (x, -2.475, 5.0), st, b=.03)
        box(.62, .36, .30, (x, -2.46, .3), st, b=.03)
    box(13.4, 8.36, .22, (0, 1.6, 4.92), st, b=.04)
    # sawtooth roof: brick gables, sheet slopes, glazed fronts
    for i in range(4):
        x = -4.875+i*3.25
        extr([(-1.625, 0), (1.625, 0), (1.625, 2.1)], 7.9, (x, 1.6, 5.10), br, b=0)
        for k in range(10):
            y = -2.40+k*.89
            beam((x-1.68, y, 5.13), (x+1.66, y, 7.30), .80, .05, 'metal#7d868c', (-.55, 0, 1)); beam((x-1.68, y+.445, 5.15), (x+1.66, y+.445, 7.33), .06, .07, 'metal#7d868c', (-.55, 0, 1))
        box(.10, 7.9, .16, (x+1.66, 1.6, 7.20), 'white', b=.02); box(.14, 7.9, .14, (x+1.66, 1.6, 5.14), 'white', b=.02)
        box(.03, 7.7, 1.95, (x+1.635, 1.6, 5.26), 'gloss#3f6474', b=0)
        for k in range(10):
            box(.07, .055, 1.95, (x+1.66, -2.2+k*.845, 5.26), 'white', b=0)
        box(.06, 7.7, .05, (x+1.66, 1.6, 6.2), 'white', b=.006)
        for s in sides():
            beam((x-1.70, 1.6+s*4.04, 5.235), (x+1.68, 1.6+s*4.04, 7.395), .16, .16, st, (-.55, 0, 1))
    # tall arched windows, some panes lit
    g = np.random.default_rng(2)
    for i in range(6):
        x = -5.25+i*2.1
        if i in (2, 3):
            continue
        with at(x, -2.40, 1.35):
            o = np.vstack([[(-.62, 0), (.62, 0)], arc(.62, 18, 162, 9, 0, 2.05)])
            extr(o, .10, (0, .0, 0), 'gloss#26353d', 'xz', b=0)
            for a in range(4):
                for b in range(6):
                    if g.random() < .28:
                        box(.27, .012, .33, (-.45+a*.30, -.055, .05+b*.38), 'glow#ffc46a*.55', b=0)
            for a in range(5):
                xx = -.60+a*.30
                box(.04, .06, 2.20+.40*math.sqrt(max(0, 1-(xx/.64)**2)), (xx, -.06, 0), 'white', b=.006)
            for b in range(7):
                box(1.24, .06, .04, (0, -.06, b*.38), 'white', b=.006)
            K.archstones(.64, 11, (0, -.05, 2.10), 'brick#8a4634', w=.24, d=.20, a0=14, a1=166)
            box(1.50, .26, .13, (0, -.10, -.13), st, b=.02)
    # loading door, half open, with a dock and hazard edge
    with at(0, -2.42, .3):
        box(3.3, .06, 3.3, (0, .02, 0), 'paint#17181b', b=0)
        for k in range(9):
            box(3.2, .07, .165, (0, -.04, 1.75+k*.175), 'metal#7d868c', b=.02)
        for s in sides():
            box(.18, .18, 3.4, (s*1.68, -.04, 0), ir, b=.02)
        box(3.7, .34, .42, (0, -.08, 3.36), ir, b=.03)
        box(3.7, 1.25, .55, (0, -.72, 0), 'concrete', b=.03)
        K.hazard(3.7, .16, (0, -1.355, .36), n=14)
        for x in (-1.3, 0, 1.3):
            box(.28, .12, .34, (x, -1.40, .10), 'paint#1c1c1e', b=.03)
        _steps(.9, .28, .55, 3, (2.42, -.60, -.01), 'concrete')
        for x, y in ((-.9, -.6), (-.35, -.75)):
            box(.52, .52, .50, (x, y, .55), 'wood#a87c4a', b=.015)
            for k in range(3):
                box(.55, .55, .05, (x, y, .60+k*.18), 'wood#8a6238', b=.008)
        beam((-1.9, -.10, 3.98), (-1.9, -1.0, 3.98), .1, .1, ir) if 0 else None
        for s in sides():
            K.lamp((s*2.02, -.20, 3.05), .10, guard=True) if 0 else (tube([(s*2.1, .0, 2.9), (s*2.1, -.30, 3.12), (s*2.1, -.52, 3.02)], .025, ir, 7), lathe([(0, 0), (.20, -.02), (.10, .13), (.03, .18), (0, .18)], (s*2.1, -.52, 2.88), 'enamel#2f5a4a', 18), ball(.07, (s*2.1, -.52, 2.88), 'glow#ffe8b0*1.3', seg=12))
    with at(0, -2.60, 4.12):
        box(4.6, .10, .62, m='enamel#2f4a5a', b=.02); box(4.45, .11, .50, (0, -.004, .06), 'enamel#26404e', b=.01)
        text('IRONWORKS', .32, (0, -.075, .15), 'white')
    # two brick stacks with iron bands, ladders and warning lights
    for q, (x, h) in enumerate(((3.4, 10.4), (5.6, 9.2))):
        y = 6.0
        with at(x, y, .3):
            box(2.0, 2.0, 1.5, m=br, b=.03); box(2.15, 2.15, .18, (0, 0, 1.5), st, b=.04)
            M4.masonry(.86, .56, 1.68, h, 11, 8, BRICK, 'plaster~.5', gap=.018, rough=.012, seed=3+q, dirt=.05)
            lathe([(.80, 1.68), (.52, h)], m='brick#5a2a1e', seg=22)
            lathe([(.55, 0), (.68, .10), (.70, .30), (.62, .42), (.66, .55), (.66, .68), (.42, .68), (.40, -.4)], (0, 0, h-.05), 'brick#6f3426', 26); cyl(.42, .02, (0, 0, h+.25), 'paint#17181b', seg=20)
            for z in np.linspace(3, h-.8, 5):
                torus(.86-.30*(z-1.68)/(h-1.68)+.03, .028, (0, 0, z), 'iron', seg=30, seg2=7)
            for s in sides():
                rod((s*.17, -.98, 1.7), (s*.17, -.66, h-.1), .018, ir, seg=6)
            for z in np.arange(1.95, h-.2, .36):
                yy = -.98+.32*(z-1.7)/(h-1.8)
                rod((-.17, yy, z), (.17, yy, z), .013, ir, seg=5)
            ball(.07, (.45, -.45, h+.62), 'glow#ff3a2a*1.5', seg=12)
    # storage tank with stair cage, pipes and gauges
    with at(-5.6, -4.0, .3):
        for i in range(6):
            box(.16, .16, .55, (1.02*math.cos(i*TAU/6), 1.02*math.sin(i*TAU/6), 0), ir, b=.02)
        lathe([(0, .5), (1.15, .5), (1.22, .56), (1.22, 3.85), (1.15, 3.92), (.6, 4.25), (.18, 4.36), (.18, 4.5), (0, 4.5)], m=al, seg=36, soft=34)
        for z in (1.2, 2.0, 2.8, 3.6):
            torus(1.22, .022, (0, 0, z), al, seg=44, seg2=6)
        for z in (1.2, 2.8):
            for i in ring(12, 1.23):
                ball(.022, (0, 0, z+.06), 'metal#b0b4b8', seg=5, rows=3)
        for s in sides():
            rod((s*.17, -1.34, .1), (s*.17, -1.30, 4.4), .020, 'paint#e0a81c', seg=7)
        for z in np.arange(.35, 4.2, .28):
            rod((-.17, -1.33, z), (.17, -1.33, z), .014, 'paint#e0a81c', seg=5)
        for z in np.arange(1.9, 4.3, .55):
            torus(.32, .012, (0, -1.60, z), 'paint#e0a81c', seg=20, seg2=5)
        with at(.80, -.93, 1.65, (0, 0, 40)):
            cyl(.12, .05, m='paint#17181b', axis='y', seg=18, c=False); cyl(.10, .055, (0, -.002, 0), 'white', axis='y', seg=18); box(.012, .01, .08, (0, -.032, 0), 'paint#c8281e', (0, 40, 0), b=0)
    for y, z, c in ((-3.55, 1.1, 'paint#c8762a'), (-3.25, 1.65, al), (-3.80, .78, 'paint#3f7a4a')):
        tube([(-4.40, y, z), (-3.55, y, z), (-3.55, y, z+1.6), (-3.55, -2.35, z+1.6)], .11, c, 14, 0) if 0 else tube([(-4.40, y, z), (-3.65, y, z), (-3.42, y+.02, z+.20), (-3.40, y+.05, z+1.4), (-3.40, y+.28, z+1.62), (-3.40, -2.30, z+1.64)], .105, c, 14, 5)
        for x in (-4.25, -3.80):
            pipe(.17, .09, .06, (x, y, z), c, 18, axis='x')
        with at(-4.02, y, z+.14):
            cyl(.03, .16, m='metal#b0b4b8', seg=10); torus(.10, .014, (0, 0, .17), 'paint#c8281e', seg=20, seg2=6)
            for i in ring(3):
                rod((0, 0, .17), (.10, 0, .17), .009, 'paint#c8281e', seg=5)
    # roof plant: ducts and fans; yard drums, pallets and a yard fence
    for x in (-5.4, -2.15):
        with at(x-.55, 3.6, 5.75):
            lathe([(0, 0), (.36, 0), (.36, .75), (.50, .82), (.50, .90), (.30, 1.08), (0, 1.12)], m=al, seg=22)
    for i, (x, y, c) in enumerate(((4.4, -4.3, '#2f6aa8'), (5.1, -4.5, '#c8772a'), (4.8, -3.75, '#2f6aa8'), (5.75, -4.1, '#a83028'))):
        with at(x, y, .3):
            lathe([(0, .02), (.30, .02), (.315, 0), (.32, .02), (.305, .05), (.305, .28), (.32, .30), (.305, .32), (.305, .57), (.32, .59), (.305, .61), (.305, .86), (.32, .90), (.31, .91), (.295, .885), (0, .885)], m='enamel'+c, seg=24)
            cyl(.04, .02, (.15, .08, .885), 'metal#b0b4b8', seg=10)
    for k in range(7):
        box(1.2, .12, .03, (6.55, -2.9+k*.17, .42), 'wood#b48a58', b=.004)
    for y in (-2.9, -2.39, -1.88):
        box(1.2, .10, .10, (6.55, y, .31), 'wood#8a6238', b=.006)
    for i in range(3):
        cyl(.22, 1.0, (6.1+.45*i, -1.9, .68), 'metal#b0b4b8', axis='y', seg=20) if 0 else _coil((6.18+.40*(i % 2)+.2, -2.75+.42*i, .46), .32, .30)


def _coil(at_, r, w):
    """Coil of sheet steel lying on its side."""
    with at(at_[0], at_[1], at_[2]+r):
        for i, k in enumerate((1, .93, .86, .79)):
            pipe(r*k, r*(k-.055), w-.012*(i % 2), m='metal#9aa0a6', seg=20, axis='y')
        for s in sides():
            box(.03, w+.02, .012, (0, 0, s*r), 'paint#17181b', b=0, c=True)


# ---- creatures
def _grain(P, f, seed=3, amt=.12):
    return 1+amt*waves(P, f, seed, 4)


@asset('creatures', 'slime-green', 'action-roguelite monster-collector turn-based-jrpg 2d-platformer', 'enemy blob')
def _():
    S.budget = 34000
    r = np.random.default_rng(4)
    drip = r.uniform(0, 1, 14)

    def skin(u, v):
        a, t = u*TAU, v
        R = .335*max(1-t**2.7, 0)**.5+.006*math.sin(a*3+1)*(1-t)
        foot = .085*math.exp(-(t/.055)**2)*(.5+.75*np.interp(u*14, range(15), np.r_[drip, drip[0]]))
        sag = .012*math.sin(a*5+t*6)*math.sin(t*math.pi)
        R += foot+sag
        return R*math.cos(a), R*math.sin(a)*.96, .43*t**.82+.012
    p = sheet(skin, 72, 34, 'jelly#ffffff', 0, soft=80)
    paint(p, lambda V: blend(V[:, 2]/.43, '#1f7a2a', '#3faa35', '#86e05a')*_grain(V, 8)[:, None])
    # a denser heart, bubbles and the things it has swallowed
    blob(.115, (.03, .06, .17), 'liquid#1c6a26', (1.1, 1, .95), n=.12, freq=6, sub=3)
    for i in range(34):
        a, q = r.uniform(0, TAU), r.uniform(.05, .27)
        ball(r.choice([.006, .009, .014, .02], p=[.4, .3, .2, .1]), (q*math.cos(a), q*math.sin(a), r.uniform(.05, .33)*(1-q)), 'glass#eaffdf', seg=10, rows=7)
    with at(-.13, -.17, .11, (68, 20, 34)):
        lathe([(0, 0), (.026, 0), (.028, .002), (.028, .005), (.022, .0045), (.021, .0055), (0, .0055)], m='gold', seg=26)
    with at(.16, -.12, .10, (20, 40, -20)):
        lathe([(0, 0), (.026, 0), (.028, .002), (.028, .005), (.022, .0045), (.021, .0055), (0, .0055)], m='gold', seg=26)
    with at(.10, .02, .27, (-24, 118, 20)):
        rod((0, 0, -.06), (0, 0, .07), .0075, 'bone#e6dcc0', seg=12)
        for z in (-.062, .072):
            for s in sides():
                ball(.0125, (s*.0085, 0, z), 'bone#e6dcc0', seg=12, rows=9)
    # wet highlights, eyes and mouth ride on the surface
    for s in sides():
        eyeball((s*.098, -.262, .262), (s*.10, -1, .06), .047, '#1d5a22', .62, .80, '#f6fbe8', seg=30)
        torus(.047, .008, (s*.099, -.278, .262), 'gloss#4fb83f', axis='y', seg=28, seg2=9)
        with at(s*.172, -.262, .178, (0, 0, s*32)):
            ball(.026, (0, .004, 0), 'gloss#e88a94', s=(1.15, .22, .62), seg=16, rows=8)
    with at(0, -.312, .176, (-14, 0, 0)):
        q = np.vstack([arc(.062, 180, 360, 16, 0, .012), [(.060, .018), (-.060, .018)]])
        extr(q, .012, (0, 0, 0), 'gloss#3a0f18', 'xz', b=.002)
        extr(np.vstack([arc(.030, 180, 360, 10, 0, -.022), [(.02, -.012), (-.02, -.012)]]), .012, (0, -.004, 0), 'gloss#e0606c', 'xz', b=.002)
        tube([(-.064, -.004, .014), (-.044, -.006, -.030), (0, -.008, -.052), (.044, -.006, -.030), (.064, -.004, .014), (0, -.007, .021)], .0055, 'gloss#4fb83f', 8, 5, True)
        for x in (-.036, .036):
            lathe([(0, 0), (.0085, .001), (.006, .012), (0, .021)], (x, -.007, .017), 'gloss#fbf8ec', 12, (180, 0, 0))
    for a, x, z in ((.6, .37, .02), (2.5, .41, .014), (4.0, .42, .017), (5.3, .43, .012)):
        ball(z*2.1, (x*math.cos(a), x*math.sin(a), z*.4), 'liquid#3faa35', s=(1.3, 1, .55), seg=18, rows=10)
    for s, y, z in ((1, .02, .385), (-1, -.05, .372)):
        ball(.032, (s*.10, y-.06, z), 'gloss#c4f59a', s=(1.4, .7, .22), rot=(18, s*28, 0), seg=16, rows=8)


@asset('creatures', 'dragon-hatchling', 'open-world-rpg monster-collector virtual-pet', 'pet fantasy')
def _():
    S.budget = 46000
    c, d, b, l = '#b8382a', '#7d1f1c', '#efc584', '#d95a38'
    G = [ell((0, .03, .20), (.128, .150, .148), c), ell((0, -.055, .175), (.098, .098, .118), b), cone((0, -.045, .285), (0, -.095, .405), .080, .062, c), cone((0, -.100, .27), (0, -.140, .385), .055, .040, b),
         ell((0, -.125, .475), (.098, .100, .088), c), ell((0, -.215, .438), (.064, .074, .046), c), ell((0, -.262, .446), (.050, .034, .034), l), ell((0, -.205, .398), (.054, .072, .026), b),
         ell((0, -.105, .535), (.060, .075, .040), d), cone((0, .13, .14), (.03, .27, .062), .090, .060, c), cone((.03, .27, .062), (.14, .36, .045), .060, .040, c), cone((.14, .36, .045), (.27, .335, .046), .040, .022, c),
         cone((.27, .335, .046), (.335, .25, .052), .022, .009, d)]
    for s in sides():
        G += [ell((s*.088, .075, .125), (.072, .098, .098), c), cone((s*.118, .015, .060), (s*.128, -.065, .034), .044, .036, c), cone((s*.098, -.055, .255), (s*.128, -.115, .165), .044, .031, c),
              cone((s*.128, -.115, .165), (s*.098, -.170, .118), .030, .024, c), ell((s*.094, -.182, .108), (.027, .029, .020), l), ell((s*.062, -.150, .455), (.040, .042, .036), l), cone((s*.030, -.196, .505), (s*.078, -.118, .528), .021, .017, d),
              ell((s*.024, -.284, .464), (.017, .015, .014), l)]
        for k in range(3):
            G += [cone((s*(.105+.024*k), -.082, .028), (s*(.102+.028*k), -.112, .020), .017, .014, l), cone((s*(.080+.014*k), -.196, .105), (s*(.074+.018*k), -.214, .094), .0115, .0095, l)]
    cut = [ell((s*.0635, -.188, .478), (.030, .030, .029), k=.010) for s in sides()]+[ell((s*.026, -.300, .466), (.0065, .010, .0055), k=.004) for s in sides()]
    cut += [cone((-.036, -.292, .418), (.036, -.292, .418), .005, None, k=.005)]+[cone((s*.036, -.290, .418), (s*.062, -.215, .424), .005, .003, k=.005) for s in sides()]
    V = mould(G, .030, .0072, 'scale~.22#ffffff', cut, tol=.0005, blur=.010, shade=lambda P: (1+.10*waves(P, 14, 3, 4))*(1-.30*np.clip((P[:, 2]-.02)/-.02, 0, 1)))
    for s in sides():
        eyeball((s*.0585, -.178, .478), (s*.55, -1, .06), .0275, '#f2a81e', .52, .86, '#ffe9a0', .42, 'scale~.2#9c2c22', .80, seg=30)
        # ridged horns, cheek frills, nostril glow
        q = spline([(s*.050, -.075, .545), (s*.066, -.020, .600), (s*.070, .045, .622), (s*.060, .090, .610)], 5)
        t = np.linspace(0, 1, len(q))
        tube(q, (.0185*(1-.88*t))*(1+.09*np.cos(t*46)), 'bone#e6d3a8', 14, 0)
        for k in range(3):
            tube([(s*(.090-.004*k), -.092+.018*k, .470-.026*k), (s*(.118-.006*k), -.062+.018*k, .472-.034*k), (s*(.134-.010*k), -.030+.016*k, .474-.040*k)], [.0085, .006, .0009], 'bone#d9b98a', 9, 4)
        for k in range(3):
            tube([(s*(.102+.028*k), -.118, .022), (s*(.101+.030*k), -.134, .020), (s*(.100+.031*k), -.146, .006)], [.0085, .006, .0008], 'gloss#2b2320', 9, 3)
            tube([(s*(.074+.018*k), -.216, .094), (s*(.073+.019*k), -.226, .088), (s*(.073+.019*k), -.230, .078)], [.0062, .0045, .0006], 'gloss#2b2320', 8, 3)
        for x, z in ((.020, .424), (.034, .425)):
            lathe([(0, 0), (.0046, 0), (.003, .008), (0, .014)], (s*x, -.293+.3*(x-.02), z), 'bone#fbf4e2', 9, (180, 0, 0))
        # wings: finger bones with a membrane that sags between them
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.085, .070, .300):
            sh, wr = np.array([0, 0, 0.]), np.array([s*.130, .035, .165])
            tips = [np.array(e) for e in ((s*.300, .075, .335), (s*.385, .125, .165), (s*.345, .175, .010), (s*.205, .185, -.075), (s*.030, .120, -.095))]
            el = np.array([s*.105, .055, .045])
            tube([sh, el*.6+[0, 0, .012], el], [.027, .021, .018], 'scale~.2#8f2620', 14, 4)
            tube([el, (el+wr)/2+[s*.010, 0, 0], wr], [.018, .0145, .0135], 'scale~.2#8f2620', 13, 4)
            ball(.0165, wr, 'scale~.2#8f2620', seg=16, rows=12)
            tube([wr, wr+[s*.004, -.016, .026], wr+[0, -.030, .040]], [.0075, .005, .0007], 'gloss#2b2320', 9, 3)
            bones = []
            for e in tips[:4]:
                mid = (wr+e)/2+np.array([s*.012, -.006, .026])
                q = spline([wr, mid, e], 8)
                bones.append(q)
                tube(q, np.linspace(.0105, .0026, len(q)), 'scale~.2#8f2620', 9, 0)
            root = spline([wr, el, np.array([s*.055, .075, -.010]), tips[4]], 6)
            bones.append(root[np.linspace(0, len(root)-1, len(bones[0])).astype(int)])
            for a, e in zip(bones, bones[1:]):
                def web(u, v):
                    i = v*(len(a)-1)
                    pa, pe = (np.array([np.interp(i, range(len(z)), z[:, j]) for j in range(3)]) for z in (a, e))
                    m = math.sin(math.pi*u)
                    return (pa*(1-u)+pe*u)+(wr-(pa+pe)/2)*.24*m*v**2+np.array([0, .030*m*v, -.008*m*v])
                p = sheet(web, 12, 12, 'leather~.6#ffffff', .0022, soft=75)
                k = np.array([[u, v] for v in np.linspace(0, 1, 13) for u in np.linspace(0, 1, 13)])
                k = np.vstack([k, k])
                vein = np.exp(-((np.sin(k[:, 0]*TAU*2+k[:, 1]*5))/.22)**2)
                paint(p, lambda P: blend(np.clip(k[:, 1]*1.05-.10*vein*k[:, 1]-.16*np.abs(2*k[:, 0]-1)**6, 0, 1), '#a3321f', '#e07a34', '#f6b860'))
    # belly plates, wrapped round the chest
    for i in range(9):
        t = i/8
        z, y, w = .080+.300*t, -.128-.028*math.sin(t*2.6)+.006*t-.012*(t > .7), .078*math.sin(.45+t*2.0)
        near = V[(np.abs(V[:, 0]) < .012) & (np.abs(V[:, 2]-z) < .012) & (V[:, 1] < 0)]
        y = near[:, 1].min() if len(near) else y
        def plate(u, v):
            x = (2*u-1)*w
            q = V[(np.abs(V[:, 0]-x) < .014) & (np.abs(V[:, 2]-z) < .014) & (V[:, 1] < .02)]
            yy = q[:, 1].min() if len(q) else y
            return x, yy-.0045-.004*(1-v)+.006*abs(2*u-1)**4, z-.017+.036*v+.012*abs(2*u-1)**2
        paint(sheet(plate, 10, 3, 'leather~.5#ffffff', .003, soft=70), lambda P: blend((P[:, 2]-z+.02)/.04, '#c98f4e', '#f6dca4'))
    # spines down the back
    top = [(-.115, .562, .030), (-.060, .545, .036), (-.022, .470, .038), (.010, .398, .042), (.070, .345, .046), (.120, .295, .044), (.160, .238, .038)]
    for i, (y, z, h) in enumerate(top):
        n_ = np.array([0, .55, .84])
        q = V[(np.abs(V[:, 0]) < .012) & (np.abs(V[:, 1]-y) < .014)]
        z = q[:, 2].max() if len(q) else z
        tube([(0, y, z-.010), (0, y+.012, z+h*.55), (0, y+.034, z+h)], [h*.42, h*.26, .0008], 'bone#ecc27a', 12, 4, flat=.45)
    for i, (x, y, z, h) in enumerate(((.012, .225, .140, .030), (.040, .285, .118, .026), (.085, .330, .096, .022), (.140, .356, .084, .018), (.195, .352, .076, .015))):
        tube([(x, y, z-.012), (x+.006, y+.008, z+h*.5), (x+.018, y+.014, z+h)], [h*.42, h*.26, .0006], 'bone#ecc27a', 10, 3, flat=.5)
    with at(.345, .222, .052, (0, 0, -62)):
        extr(spline([(-.004, 0), (.018, .024), (.062, 0), (.018, -.024)], 4, True), .009, (0, 0, -.0045), 'bone#ecc27a', 'xy', b=.003)
    # its broken egg
    r = np.random.default_rng(8)
    jag = np.r_[r.uniform(.6, 1, 17)]
    p = sheet(lambda u, v: tuple(np.array([.205*math.cos(u*TAU), .205*math.sin(u*TAU), 0])*math.sin(v*1.35*np.interp(u*17, range(18), np.r_[jag, jag[0]]))+np.array([0, .06, .150-.150*math.cos(v*1.35*np.interp(u*17, range(18), np.r_[jag, jag[0]]))])), 68, 9, 'ceramic#ffffff', .005, soft=60)
    paint(p, lambda P: blend(np.clip(waves(P, 26, 4, 3)*2.4-.9, 0, 1), '#e9dfc6', '#a8785a'))


@asset('creatures', 'giant-spider', 'dungeon-crawler survival-horror loot-action-rpg', 'enemy insect monster')
def _():
    S.budget = 48000
    k, br, lt = '#2a1f1e', '#4a332a', '#8a5c38'
    rid = lambda P: .004*np.sin(P[..., 1]*95)*np.clip((P[..., 1]-.15)/.1, 0, 1)
    mould([ell((0, .43, .52), (.295, .370, .275), k), ell((0, .30, .60), (.20, .20, .17), br, .1), ell((0, .80, .46), (.055, .075, .05), k, .06)]
          + [dict(cone((s*.018, y, .80), (s*w_, y+o, .77), r_, r_*.4, '#c4281c', .014), w=0.) for s in sides() for y, o, w_, r_ in ((.33, -.055, .10, .024), (.37, .050, .12, .024), (.52, .05, .09, .016), (.60, .045, .07, .013))], .05, .012, 'fur~.6#ffffff', (), rid, tol=.0012, blur=.05, shade=lambda P: 1+.22*waves(P, 9, 3, 4))
    fur(.075, (0, .85, -.3), w=.42, n=950, lift=.46, bend=.4, where=lambda P: (P[:, 2] < .74) | (np.abs(P[:, 0]) > .13))
    mould([ell((0, -.055, .425), (.175, .195, .105), br), ell((0, -.175, .455), (.110, .085, .080), k), cone((0, -.02, .505), (0, .09, .50), .035, .02, k), cone((0, .08, .44), (0, .16, .46), .06, .06, k)]
          + [ell((s*.10, .0, .47), (.05, .11, .04), lt) for s in sides()], .03, .011, 'fur~.5#ffffff', [cone((0, .0, .545), (0, .06, .545), .012, .006, k=.012)]+[cone((s*.03, -.03, .545), (s*.15, -.07+.05*i, .50), .008, .004, k=.01) for s in sides() for i in range(3)], tol=.0008, blur=.02)
    fur(.045, (0, .8, -.2), w=.45, n=420, lift=.42, where=lambda P: (P[:, 1] > -.17) | (P[:, 2] < .40))
    for s in sides():
        for i, (y, a, up, far) in enumerate(((-.150, -56, .44, 1.05), (-.075, -20, .40, .98), (.010, 16, .40, 1.0), (.085, 50, .46, 1.12))):
            d = np.array([s*math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
            p0 = np.array([s*.125, y, .425])
            P = [p0, p0+d*.10+[0, 0, .055], p0+d*.40*far+[0, 0, up], p0+d*.56*far+[0, 0, up*.86], p0+d*.80*far+[0, 0, .02], (p0+d*.98*far)*[1, 1, 0]+[0, 0, .055], (p0+d*1.05*far)*[1, 1, 0]+[0, 0, .012]]
            R = [(.044, .040), (.041, .050), (.040, .040), (.043, .026), (.024, .017), (.017, .011)]
            cs = (k, br, lt, br, k, k)
            G = []
            for (a_, b_), (r1, r2), col in zip(zip(P, P[1:]), R, cs):
                e = (b_-a_)/np.linalg.norm(b_-a_)
                G += [cone(a_+e*.012, b_-e*.014, r1, r2*.86, col), ell((a_+b_)/2, (r1+r2)*.56, col)]
            mould(G, .012, .0125, 'fur~.4#ffffff', tol=.0010, blur=.012)
            fur(.040, tuple(d*.9+[0, 0, -.5]), w=.34, n=165, lift=.55, bend=.3)
            for j in (2, 3, 4):
                ball(R[j][0]*1.02, P[j], 'gloss#1b1312', seg=14, rows=10, s=(1, 1, .9))
            for j in sides():
                tube([P[6]+[0, 0, .014], P[6]+d*.018+[j*.010, 0, .010], P[6]+d*.030+[j*.012, 0, -.010]], [.007, .005, .0007], 'gloss#140e0d', 8, 3)
        # fangs, palps and a cluster of eyes
        mould([cone((s*.045, -.225, .440), (s*.052, -.300, .385), .044, .034, br), ell((s*.052, -.262, .425), (.041, .055, .048), k)], .02, .009, 'fur~.4#ffffff', tol=.0008)
        fur(.026, (0, -.4, -.9), w=.4, n=110, lift=.5)
        q = spline([(s*.052, -.310, .372), (s*.054, -.338, .325), (s*.044, -.330, .268), (s*.030, -.300, .232)], 5)
        tube(q, np.linspace(.0215, .0008, len(q)), 'gloss#1a0d0b', 14, 0)
        ball(.007, (s*.031, -.302, .228), 'liquid#8fe04a', s=(.8, .8, 1.5), seg=10)
        mould([cone((s*.105, -.200, .405), (s*.185, -.330, .425), .026, .024, br), cone((s*.185, -.330, .425), (s*.165, -.440, .300), .024, .021, lt), ell((s*.163, -.450, .285), (.027, .030, .034), k)], .012, .0095, 'fur~.4#ffffff', tol=.0008)
        fur(.030, (0, -.5, -.8), w=.4, n=90, lift=.5)
        for x, y, z, r_ in ((.040, -.243, .488, .0300), (.092, -.215, .492, .0205), (.040, -.208, .540, .0185), (.082, -.172, .532, .0150)):
            ball(r_*1.16, (s*x, y+r_*.42, z-r_*.04), 'gloss#1b1312', seg=18, rows=12)
            ball(r_, (s*x, y, z), 'gloss#7c0f0c', seg=20, rows=14)
            ball(r_*.62, (s*x*1.02, y-r_*.52, z+r_*.10), 'glow#ff3a22*.9', seg=14, rows=8)
            ball(r_*.2, (s*x+r_*.34, y-r_*.92, z+r_*.44), 'glow#ffffff', seg=7, rows=5)


@asset('creatures', 'corgi-dog', 'virtual-pet life-sim', 'pet animal')
def _():
    S.budget = 48000
    o, w, dk, lt = '#d07a26', '#fbf3e6', '#a85a1e', '#e6a04e'
    G = [cone((0, .20, .275), (0, -.12, .285), .112, .118, o), ell((0, .02, .300), (.108, .22, .100), dk), ell((0, .06, .185), (.088, .19, .050), w), ell((0, -.175, .255), (.096, .090, .118), w), cone((0, -.16, .33), (0, -.235, .425), .098, .080, o),
         cone((0, -.225, .33), (0, -.255, .39), .066, .058, w), ell((0, .245, .275), (.112, .085, .108), lt),
         ell((0, -.262, .480), (.106, .092, .086), o), ell((0, -.285, .452), (.104, .070, .056), o), ell((0, -.318, .440), (.066, .062, .050), w), cone((0, -.345, .450), (0, -.412, .436), .048, .032, w), ell((0, -.436, .445), (.022, .016, .016), w), ell((0, -.395, .412), (.024, .042, .014), w),
         dict(cone((0, -.300, .570), (0, -.372, .480), .009, .020, w, .012), w=0.), ell((0, .325, .325), (.034, .042, .038), w)]
    for s in sides():
        G += [cone((s*.072, -.145, .225), (s*.076, -.150, .110), .050, .032, o), cone((s*.076, -.150, .110), (s*.077, -.152, .045), .032, .029, w), cone((s*.077, -.158, .030), (s*.079, -.190, .026), .031, .027, w),
              ell((s*.072, .215, .215), (.060, .090, .092), o), cone((s*.082, .245, .150), (s*.084, .262, .085), .038, .028, lt), cone((s*.084, .262, .085), (s*.084, .245, .040), .027, .027, w), cone((s*.084, .240, .029), (s*.086, .200, .025), .030, .026, w),
              ell((s*.052, -.318, .438), (.036, .040, .032), w), ell((s*.040, -.338, .515), (.026, .022, .016), o), ell((s*.018, -.408, .432), (.017, .026, .019), w)]
        for i in range(3):
            G += [ell((s*(.079+(i-1)*.017), -.208, .020), (.0100, .015, .015), w), ell((s*(.086+(i-1)*.016), .182, .019), (.0098, .015, .0145), w)]
    cut = [ell((s*.0415, -.352, .489), (.0165, .017, .0145), k=.008) for s in sides()]+[cone((0, -.442, .422), (s*.024, -.405, .412), .0038, .003, k=.004) for s in sides()]
    V = mould(G, .026, .0085, 'fur~.35#ffffff', cut, tol=.0008, blur=.014, shade=lambda P: 1+.10*waves(P, 16, 3, 4))

    def comb(P):
        f = np.tile([0, .85, -.42], (len(P), 1))
        h = P[:, 1] < -.24
        f[h] = (P[h]-[0, -.46, .47])*[1.4, 1, .5]+[0, .02, .01]
        low = P[:, 2] < .15
        f[low] = [0, .15, -1]
        ch = (P[:, 1] < -.15) & (P[:, 2] < .37) & ~low
        f[ch] = [0, .10, -1]
        return f

    def long(P):
        L = np.full(len(P), .040)
        L[(P[:, 1] < -.13) & (P[:, 2] < .40) & (P[:, 2] > .15)] = .058
        L[(P[:, 1] > .24) & (P[:, 2] > .12)] = .054
        L[(P[:, 1] < -.27) & (P[:, 2] > .40)] = .024
        L[(P[:, 1] < -.36)] = .015
        L[P[:, 2] < .13] = .022
        return L
    clear = lambda P: (np.min([np.linalg.norm(P-[s*.0415, -.356, .489], axis=1) for s in sides()], 0) > .024) & (np.linalg.norm(P-[0, -.45, .440], axis=1) > .026) & (P[:, 2] > .02)
    fur(long, comb, n=2600, w=.70, lift=.20, where=clear, bend=.45)
    for s in sides():
        with at(s*.064, -.250, .518, (8, s*17, s*12), 1.28):
            # cupped ears: fur outside, bare pink inside
            def ear(u, v):
                a = math.pi*(u-.5)*(1.18-.3*v)
                r_ = .041*math.sqrt(max(1-v**2.3, 0))+.0008
                return r_*math.sin(a), .024*(1-v*.6)-.036*math.cos(a)*(1-v)**.5*.35+.010*v, .118*v
            p = sheet(ear, 16, 12, 'fur~.25#ffffff', .006, soft=70)
            half = len(p.V)//2
            k_ = np.arange(len(p.V)) < half
            q0 = np.array([ear(u, v)[1] for v in np.linspace(0, 1, 13) for u in np.linspace(0, 1, 17)])
            front_ = p.local[:half, 1].mean() < p.local[half:, 1].mean()
            paint(p, lambda P: np.where((~k_ if front_ else k_)[:, None], lin('#d8a392'), lin(o)*(1-.35*np.clip(P[:, 2]/.118, 0, 1)[:, None])))
            fur(.020, lambda P: np.tile([0, .1, 1.], (len(P), 1)), [p], 130, .6, .2)
            for i in range(7):
                pass
        eyeball((s*.0405, -.3455, .489), (s*.38, -1, .02), .0150, '#4a2a12', .55, .92, '#e8dccb', lid='skin#2a1a14', open_=.86)
        for i in range(5):
            a = math.radians(-24+12*i)
            q = np.array([s*.024, -.418, .432+.003*i])
            tube([q, q+[s*.040, .004, .010*math.sin(a)*2], q+[s*.078, .022, .030*math.sin(a)-.008]], [.0007, .0006, .0002], 'black', 4, 3)
        for i, (y, h) in enumerate(((-.224, .008), (.166, .008))):
            for j in range(3):
                x = s*((.079 if y < 0 else .086)+(j-1)*.017)
                tube([(x, y+.006, .018), (x, y-.004, .014), (x, y-.008, .006)], [.0042, .0035, .0008], 'gloss#3a2c26', 8, 2)
    with at(0, -.452, .449):
        mould([ell((0, 0, .003), (.0185, .011, .0105)), ell((0, -.002, -.007), (.010, .009, .008))], .006, .0022, 'gloss#1b1412', [ell((s*.0085, -.0095, .001), (.0042, .006, .0034), k=.002) for s in sides()], tol=.00015)
    paint(sheet(lambda u, v: ((2*u-1)*.0145*math.sqrt(max(0, 1-(v*1.02-.02)**6 if v < .98 else .04)), -.402-.050*v, .409-.030*v*v-.003*(1-(2*u-1)**2)), 8, 10, 'gloss#ffffff', .004, soft=75), lambda P: blend(np.exp(-(P[:, 0]/.0022)**2), '#e8707c', '#b84854'))
    with at(0, -.198, .358, (40, 0, 0)):
        torus(.0985, .0085, m='leather~.4#2f5a9a', seg=44, seg2=9)
        with at(0, -.100, -.004, (-40, 0, 0)):
            torus(.009, .0016, (0, -.004, -.008), 'steel', axis='x', seg=18, seg2=7)
            with at(0, -.007, -.034):
                extr(circ(.017, 28), .003, m='gold', plane='xz', b=.0008)
                text('B', .017, (0, -.0022, -.0085), 'gold#8a5a16', t=.0010)
    # a corgi stands low: shorten the legs
    for p in S.parts:
        p.V[:, 2] -= .062*np.clip((p.V[:, 2]-.050)/.11, 0, 1)


@asset('creatures', 'clownfish', 'fishing virtual-pet walking-sim', 'animal sea fish')
def _():
    S.budget = 30000
    oc, kc, wc = lin('#ee6f14'), lin('#14100e'), lin('#f4f3ec')
    st = [(-.0560, .0026, .0030, .0365), (-.0545, .0050, .0066, .0370), (-.0500, .0080, .0114, .0380), (-.0420, .0108, .0172, .0390), (-.0300, .0131, .0222, .0396), (-.0150, .0143, .0256, .0400), (.0000, .0137, .0258, .0402), (.0140, .0117, .0228, .0402), (.0260, .0085, .0164, .0402), (.0360, .0055, .0108, .0402), (.0430, .0034, .0088, .0402), (.0470, .0022, .0086, .0402)]
    st = np.array(st)
    from scipy.interpolate import PchipInterpolator
    f = PchipInterpolator(st[:, 0], st[:, 1:])
    Y, a = np.r_[-.0560, -.0555, np.linspace(-.0545, .047, 62)], np.arange(44)*TAU/44
    R = [np.c_[f(y)[0]*np.sign(np.cos(a))*np.abs(np.cos(a))**.95, np.full(44, y), f(y)[2]+f(y)[1]*np.sin(a)] for y in Y]
    p = loft(R, 'gloss~.2#ffffff', soft=80)

    def coat(P):
        y, z = P[:, 1], (P[:, 2]-.040)/.026
        c = np.tile(oc, (len(P), 1))*np.clip(1.02+.22*(-z)-.10*(z > .6), .7, 1.35)[:, None]
        c = c*(1+.10*np.sin(y*2300+np.where(np.sin(z*30) > 0, 0, math.pi))*np.sin(z*30))[:, None]
        for y0, w_, bow in ((-.0290, .0052, .0048), (.0040, .0070, -.0070), (.0375, .0034, .0)):
            d = np.abs(y-(y0+bow*(1-z*z)))
            wd = w_*(1+.16*np.sin(z*5+y0*90))
            c = np.where((d < wd+.0017)[:, None], kc, c)
            c = np.where((d < wd)[:, None], wc*(1-.12*np.abs(z))[:, None], c)
        return c
    paint(p, coat)
    dark, hot, edge = '#d9560c', '#ff9a34', '#120e0c'
    top = lambda y: f(y)[2]+f(y)[1]

    def dorsal(u, v):
        y = -.022+.052*v
        h = np.interp(v, (0, .12, .42, .55, .74, .92, 1), (.003, .0105, .0105, .0072, .0125, .0095, .002))
        return .0008*math.sin(v*18)*u, y+.010*u, top(y)-.0012+h*u*1.06

    def anal(u, v):
        y = .006+.024*v
        h = np.interp(v, (0, .25, .7, 1), (.002, .010, .009, .002))
        return .0006*math.sin(v*14)*u, y+.008*u, f(y)[2]-f(y)[1]+.0012-h*u

    def tail(u, v):
        q = 2*v-1
        return .0022*math.sin(q*4+u*2)*u, .0455+u*(.0235-.0035*(1-q*q)), .0402+q*(.0075+.0085*u**.8)
    rayfin(dorsal, 9, 44, 15, dark, hot, depth=.0007, t=.0006, edge=edge)
    rayfin(anal, 8, 26, 9, dark, hot, depth=.0007, t=.0006, edge=edge)
    rayfin(tail, 10, 40, 13, dark, hot, depth=.0008, t=.0007, edge=edge)
    for s in sides():
        with node(f"fin_{'l' if s > 0 else 'r'}", s*.0125, -.0175, .0350, (0, 0, -s*34)):
            rayfin(lambda u, v: (s*(.0008+.0035*u*math.sin(v*math.pi)), .021*u*(.62+.38*math.sin(v*math.pi)), (2*v-1)*(.0035+.0105*u**.7)), 9, 28, 11, dark, hot, depth=.0006, t=.0005, edge=edge)
        with at(s*.0050, -.0120, .0160, (0, s*16, 0)):
            rayfin(lambda u, v: (0, -.002+.010*v+.009*u, -.0165*u*(1-.35*v)), 7, 14, 6, dark, hot, depth=.0006, t=.0005, edge=edge)
        x = f(-.0445)[0]
        eyeball((s*(x-.0014), -.0445, .0440), (s*1, -.28, .06), .0043, '#e8872a', .62, .82, '#2a1a10', seg=26)
        torus(.0043, .0006, (s*(x+.0004), -.0446, .0440), 'gloss#c2560e', (0, 0, s*-16), 24, 7, axis='x')
        # gill cover, nostril and lips
        g = [(s*(f(y)[0]*math.cos(t)+.0002), y, f(y)[2]+f(y)[1]*math.sin(t)) for t, y in ((1.0, -.0345), (.55, -.0322), (0, -.0312), (-.55, -.0322), (-1.0, -.0352))]
        tube(g, [.0002, .0005, .0007, .0005, .0002], 'gloss#1a120e', 7, 5)
        ball(.0006, (s*.0056, -.0522, .0428), 'black', seg=7, rows=5)
    tube([(-.0046, -.0535, .0360), (-.0026, -.0560, .0356), (0, -.0568, .0356), (.0026, -.0560, .0356), (.0046, -.0535, .0360)], [.0005, .0011, .0013, .0011, .0005], 'gloss#f08a3a', 9, 4)
    tube([(-.0044, -.0532, .0347), (-.0024, -.0552, .0338), (0, -.0559, .0336), (.0024, -.0552, .0338), (.0044, -.0532, .0347)], [.0005, .0010, .0012, .0010, .0005], 'gloss#d9640f', 9, 4)


@asset('creatures', 'barn-owl', 'open-world-adventure walking-sim virtual-pet', 'animal bird')
def _():
    S.budget = 48000
    w, t, dk, gy = '#f5eee0', '#c08c4a', '#8a5a2a', '#8f8a86'
    V = mould([ell((0, .015, .215), (.074, .070, .118), t), ell((0, -.018, .200), (.064, .056, .112), w), ell((0, .0, .335), (.066, .064, .060), t), cone((0, .01, .27), (0, .0, .32), .060, .056, t), cone((0, .070, .115), (0, .115, .040), .040, .022, t)]
              + [cone((s*.034, -.008, .110), (s*.036, -.016, .052), .029, .012, w) for s in sides()], .022, .0085, 'fur~.3#ffffff', tol=.0006, blur=.012)
    P, F = S.parts[-1].V, S.parts[-1].F
    N = np.zeros_like(P)
    q = np.cross(P[F[:, 1]]-P[F[:, 0]], P[F[:, 2]]-P[F[:, 0]])
    for i in range(3):
        np.add.at(N, F[:, i], q)
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]
    # body feathers in even rows, small ones first at the head
    r = np.random.default_rng(12)
    pick_, last = [], np.zeros((0, 3))
    ctr = P[F].mean(1)
    area = np.linalg.norm(q, axis=1)
    cand = r.choice(len(F), 9000, p=area/area.sum())
    bb = r.random((9000, 2))
    bb = np.where(bb.sum(1, keepdims=True) > 1, 1-bb, bb)
    C_ = P[F[cand, 0]]+(P[F[cand, 1]]-P[F[cand, 0]])*bb[:, :1]+(P[F[cand, 2]]-P[F[cand, 0]])*bb[:, 1:]
    M_ = N[F[cand, 0]]
    keep = []
    from scipy.spatial import cKDTree
    gap = np.where(C_[:, 2] > .30, .0082, .0115)
    grid = np.empty((0, 3))
    for i in range(len(C_)):
        if C_[i, 2] < .055 or (C_[i, 2] > .29 and C_[i, 1] < -.040):
            continue
        if keep and np.min(((np.array([C_[j] for j in keep[-700:]])-C_[i])**2).sum(1)) < gap[i]**2:
            continue
        keep.append(i)
        if len(keep) >= 860:
            break
    C_, M_ = C_[keep], M_[keep]
    o_ = np.argsort(C_[:, 2])
    C_, M_ = C_[o_], M_[o_]
    face = C_[:, 1]+.25*(C_[:, 2]-.2) < -.018
    back = np.where(face[:, None], lin(w), blend(np.clip(.5+.6*waves(C_, 20, 5, 4), 0, 1), dk, t, '#d9ac6c'))
    ends = np.where(face[:, None], np.where((r.random(len(C_)) < .16)[:, None], lin('#a87c48'), lin('#ffffff')), np.where((r.random(len(C_)) < .3)[:, None], lin(gy), lin('#e4c08a')))
    size = np.where(C_[:, 2] > .30, .021, .032)
    plumage(C_+M_*.0012, np.tile([0, .10, -1.], (len(C_), 1)), M_, size*1.15, size*.95, back, ends, .20, .08)
    # facial disc: rings of fine feathers round each eye, a heart-shaped rim
    for s in sides():
        c0 = np.array([s*.0285, -.0600, .3420])
        nn = np.array([s*.30, -1, .02])
        nn /= np.linalg.norm(nn)
        e1 = np.cross([0, 0, 1.], nn)
        e1 /= np.linalg.norm(e1)
        e2 = np.cross(nn, e1)
        for k_, (rr, l, m_) in enumerate(((.0315, .015, 26), (.0225, .016, 22), (.0135, .015, 18))):
            an = np.arange(m_)*TAU/m_+k_*.2
            dirs = np.cos(an)[:, None]*e1+np.sin(an)[:, None]*e2
            stretch = 1+.16*np.sin(an)-.10*(np.cos(an)*s*np.sign(e1[0]) < 0)
            plumage(c0+dirs*(rr*stretch)[:, None]-nn*(.006*rr/.03-.001), dirs, np.tile(nn, (m_, 1)), l*1.1, .0125, lin(w), lin('#c08a48') if k_ == 0 else lin('#ffffff'), .10, -.10)
        ball(.0150, c0+nn*.0005, 'cloth~.2#d8b088', s=(1, .5, 1), seg=20, rows=12)
        eyeball(c0+nn*.0022, nn, .0118, '#2a1710', .72, .94, '#1a100c', lid='cloth~.2#d9c2a4', open_=1.05)
        # folded wing: coverts, then long barred flight feathers
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.068, .010, .275, (4, s*5, 0)):
            mould([ell((0, .012, -.045), (.020, .052, .062), t), cone((0, .020, -.07), (s*-.006, .075, -.165), .018, .006, t)], .02, .0085, 'fur~.3#ffffff', tol=.0008)
            for row, (z0, z1, n_, L, W, a_, b_) in enumerate(((-.075, -.150, 9, .115, .024, dk, '#b98a52'), (-.050, -.112, 9, .072, .023, '#a87038', '#e2bd84'), (-.024, -.080, 9, .046, .021, t, gy), (-.004, -.052, 9, .034, .019, '#b8803c', '#ecd3a4'), (.012, -.028, 8, .026, .016, t, '#f0dcb4'))):
                k_ = np.linspace(0, 1, n_)
                Q = np.c_[s*(.0215-.0035*np.abs(2*k_-1)**2+.0032*(row)-.005*k_), -.034+.078*k_, z0+(z1-z0)*(.25*k_)]
                D = np.c_[-s*.10*np.ones(n_), .34+.32*k_, -1.05+.1*k_]
                plumage(Q, D, np.tile([s, -.12, .06], (n_, 1)), L*(.92+.3*k_), W*1.25, blend(k_*.6+.2*(row % 2), a_, t), lin(b_), .05, .07, 'barred' if row < 2 else 'feather', seg=4)
        # feathered shanks, scaled toes, talons on the branch
        for k_ in range(9):
            a = k_*TAU/9
            plumage(np.array([[s*.035+.017*math.cos(a), -.012+.017*math.sin(a), z] for z in (.105, .080, .060)]), np.tile([.1*math.cos(a), .1*math.sin(a), -1], (3, 1)), np.tile([math.cos(a), math.sin(a), .1], (3, 1)), .032, .018, lin(w), None, .10, .10)
        for k_ in range(4):
            a = math.radians((-128, -90, -52, 90)[k_])
            dd = np.array([math.cos(a)*s if k_ < 3 else 0, math.sin(a), 0])
            b0 = np.array([s*.035, -.014, .036])
            q = spline([b0, b0+dd*.016+[0, 0, .004], b0+dd*.030+[0, 0, -.004], b0+dd*.036+[0, 0, -.018]], 4)
            u = np.linspace(0, 1, len(q))
            tube(q, (.0062-.0016*u)*(1+.08*np.cos(u*50)), 'scale~.12#c9a878', 10, 0)
            e = q[-1]
            tube([e+[0, 0, .003], e+dd*.004+[0, 0, -.007], e+dd*-.002+[0, 0, -.017]], [.0044, .0030, .0004], 'gloss#1f1916', 9, 3)
    q = spline([(0, -.0600, .3420), (0, -.0790, .3340), (0, -.0830, .3200), (0, -.0770, .3095)], 5)
    tube(q, np.linspace(.0078, .0007, len(q)), 'gloss#e9d2b4', 12, 0, flat=.8)
    plumage(np.array([[x, -.0655-.004*(1-abs(x)/.006), .352-.004*i] for i in range(4) for x in (-.006, 0, .006)]), np.tile([0, -.35, -1], (12, 1)), np.tile([0, -1, .25], (12, 1)), .018, .011, lin('#efe2cc'), lin('#ffffff'), .1, .1)
    tq = np.linspace(-1, 1, 9)
    plumage(np.c_[tq*.024, .062+.012*(1-tq**2), .105-.004*np.abs(tq)], np.c_[tq*.16, np.full(9, .42), np.full(9, -1.)], np.tile([0, 1, .42], (9, 1)), .125, .030, blend(np.abs(tq), t, dk), lin('#e4c08a'), .05, .04, 'barred', seg=4)
    # the perch
    q = spline([(-.225, -.004, .004), (-.10, -.018, .018), (0, -.012, .016), (.10, -.016, .016), (.225, .004, .010)], 8)
    u = np.linspace(0, 1, len(q))
    tube(q, .0185+.0025*np.sin(u*21)+.002*np.sin(u*47), 'bark~.5#6a5038', 18, 0)
    for s in sides():
        with at(*(q[0] if s < 0 else q[-1]), rot=(0, s*90, 0)):
            cyl(.0150, .003, m='wood~.4#caa878', seg=18)
    tube([(.13, -.018, .022), (.165, -.045, .062), (.190, -.050, .108)], [.0095, .0065, .003], 'bark~.5#6a5038', 9, 5)
    foliage([((.188, -.050, .106), 1), ((.170, -.040, .075), 1)], .030, 30, .030, .015, tint=('#3f6a2a', '#93b850'))
    moss(.034, (-.13, -.014, .040), (1.6, .8, .2))


@asset('creatures', 'stone-golem', 'soulslike loot-action-rpg god-game', 'enemy boss monster')
def _():
    S.budget = 48000
    a, b, c, e = 'stone~.6#8b877d', 'stone~.6#77736b', 'stone~.6#9c978a', 'glow#46ffd0*1.3'
    j = [0]

    def r(sx, sy, sz, x, y, z, m=None, rot=(0, 0, 0), cuts=17):
        j[0] += 1
        k = 1.16 if max(sx, sy) > .3 else 1.06
        cuts = min(cuts, 14)
        rock(sx*k, sy*k, sz*k, (x, y, max(0, z-sz*(k-1)/2)), m or (a, b, c)[j[0] % 3], rot, seed=j[0]*7, cuts=cuts, sub=3 if max(sx, sy, sz) > .59 else 2, soft=24)
    # joints glow through the cracks between the boulders
    for p, k in (((0, .02, 1.50), .36), ((0, .02, 1.05), .25), ((0, .04, 2.12), .20)):
        blob(k, p, e, (1, .8, .8), n=.1, sub=2)
    r(1.42, .98, .78, 0, .02, 1.62)
    r(.70, .52, .50, -.32, -.34, 1.56, c)
    r(.66, .50, .48, .33, -.35, 1.58, a)
    r(.98, .74, .40, 0, .02, 1.20, b)
    r(1.0, .74, .50, 0, .02, .80, a)
    r(.56, .44, .30, 0, -.16, 1.36, c)
    r(1.0, .5, .5, 0, .36, 1.75, b)
    # head: brow, cheeks and jaw as separate stones
    r(.54, .52, .40, 0, -.14, 2.24, a)
    r(.60, .22, .15, 0, -.42, 2.44, b, (10, 0, 0))
    r(.42, .30, .20, 0, -.36, 2.07, c)
    r(.15, .14, .20, 0, -.47, 2.26, a)
    for s in sides():
        r(.18, .20, .17, s*.19, -.36, 2.24, c)
        ball(.060, (s*.115, -.475, 2.395), e, s=(1.25, .7, .75), seg=16, rows=10)
        r(.13, .12, .30, s*.24, -.05, 2.52, b, (-14, s*22, 0))
        # shoulders, arms and fists
        blob(.17, (s*.80, .04, 1.76), e, n=.1, sub=2)
        r(.74, .70, .56, s*.96, .0, 1.78, a)
        r(.40, .42, .28, s*1.05, -.02, 2.20, b, (0, s*14, 0))
        blob(.105, (s*1.06, .02, 1.70), e, n=.1, sub=2)
        r(.50, .50, .52, s*1.08, -.02, 1.22, c)
        blob(.115, (s*1.10, -.04, 1.20), e, n=.1, sub=2)
        r(.60, .56, .62, s*1.13, -.12, .56, a)
        r(.30, .18, .40, s*1.24, -.36, .66, b)
        r(.52, .46, .24, s*1.12, -.18, .34, b)
        for k in range(3):
            r(.17, .24, .19, s*(.95+.175*k), -.42, .30, c)
            r(.15, .20, .17, s*(.95+.170*k), -.46, .13, a)
        r(.18, .30, .18, s*.80, -.28, .24, b, (0, 0, s*28))
        # legs
        blob(.12, (s*.34, .04, .86), e, n=.1, sub=2)
        r(.54, .58, .52, s*.36, .0, .42, c)
        r(.34, .20, .22, s*.37, -.28, .50, b)
        blob(.11, (s*.38, .03, .42), e, n=.1, sub=2)
        r(.58, .72, .36, s*.40, -.05, 0, a)
        for k in range(3):
            r(.18, .22, .17, s*.40+(k-1)*.185, -.42, 0, c)
    # carved chest: a ring of runes round a core gem
    with at(0, -.625, 1.70, (6, 0, 0)):
        torus(.150, .026, (0, 0, 0), 'stone~.6#5e5b54', axis='y', seg=36, seg2=10)
        ball(.118, (0, .010, 0), 'gem#1fc8a0', s=(1, .55, 1), seg=28, rows=16)
        ball(.070, (0, -.022, 0), e, s=(1, .6, 1), seg=18, rows=10)
        for i in range(4):
            q = math.radians(45+90*i)
            box(.05, .06, .09, (.150*math.cos(q), -.012, .150*math.sin(q)), 'bronze', (0, 45-90*i, 0), b=.010, c=True)
    for i, (x, y, z, k, tl) in enumerate(((-.46, -.545, 1.72, .17, 6), (.48, -.545, 1.74, .17, -6), (-.98, -.345, 1.98, .20, 4), (.98, -.345, 1.98, .20, -4), (-1.12, -.418, .86, .17, 0), (1.12, -.418, .86, .17, 0), (-.37, -.375, .62, .10, 0), (.37, -.375, .62, .10, 0))):
        rune(i, k, (x, y+.03, z), e, (0, tl, 0))
    for i in range(3):
        tube([(-.5+.44*i, -.34, 1.26), (-.44+.44*i, -.40, 1.36), (-.47+.44*i, -.44, 1.47)], [.004, .014, .004], e, 6, 4)
    # what has grown on it
    for x, y, z, k in ((-.34, .16, 2.40, .30), (.46, .26, 2.35, .26), (1.02, .02, 2.60, .24), (-1.02, .04, 2.60, .25), (0, .02, 2.80, .19), (-1.12, -.10, 1.28, .16), (.42, -.10, .44, .15), (.05, .42, 2.36, .24)):
        moss(k, (x, y, z), (1.1, .95, .24))
    for x, y, z, n_ in ((-1.00, .05, 2.52, 26), (.45, .28, 2.24, 24), (1.02, .05, 2.52, 20), (-.30, .28, 2.26, 22), (.02, .02, 2.68, 14)):
        tuft(n_, .20, .017, .10, at_=(x, y, z-.05), seg=4)
    for s, x, y, z in ((1, .72, -.36, 1.98), (-1, -.70, -.36, 2.0), (1, 1.30, -.12, 1.98)):
        q = spline([(x, y+.20, z+.12), (x, y, z), (x+s*.03, y-.05, z-.28), (x+s*.01, y-.02, z-.52)], 5)
        tube(q, np.linspace(.011, .004, len(q)), 'bark~.4#54462c', 7, 0)
        for i in range(1, len(q)):
            for o in sides():
                leaf(.075, .050, q[i]+[o*.01, -.012, 0], 'leaf', (20, 28+rand(-15, 15), -90+o*50), tint=('#3a5c22', '#7fa544'))
    for x, y, z in ((-.92, -.18, 2.50), (-.84, -.10, 2.50), (.40, .12, 2.28)):
        lathe([(0, 0), (.013, 0), (.009, .075), (0, .075)], (x, y, z), 'plaster#e6dac0', 10)
        lathe([(0, .012), (.045, 0), (.040, .022), (.020, .040), (0, .045)], (x, y, z+.066), 'gloss#c2482a', 16)


@asset('creatures', 'sea-turtle', 'open-world-adventure fishing walking-sim', 'animal ocean reptile')
def _():
    S.budget = 46000
    s1, s2, s3 = '#5f7a56', '#e0d6a6', '#33442f'

    def cells_(P):
        # the pale net between dark scales on head and flippers
        from scipy.spatial import cKDTree
        g = np.random.default_rng(6)
        lo, hi = P.min(0), P.max(0)
        pts = lo+(hi-lo)*g.random((1500, 3))
        d, _ = cKDTree(pts).query(P, k=2)
        return np.clip((d[:, 1]-d[:, 0])/.011, 0, 1)

    def net(P):
        e = cells_(P)[:, None]
        c = lin('#c9c690')*(1-e)+blend(np.clip(.5+.7*waves(P, 6, 4, 3), 0, 1), s3, s1)*e
        under = np.clip((.118-P[:, 2])/.03, 0, 1)[:, None]*.75
        return c*(1-under)+lin(s2)*under
    G = [ell((0, .0, .135), (.235, .305, .048)), cone((0, -.27, .150), (0, -.385, .185), .062, .052), ell((0, -.440, .196), (.054, .070, .050)), ell((0, -.492, .184), (.034, .036, .030)), cone((0, .28, .120), (0, .375, .095), .030, .008)]
    for s in sides():
        G += [cone((s*.185, -.200, .150), (s*.300, -.275, .150), .046, .040), ell((s*.022, -.462, .222), (.024, .034, .020))]
        # blade-like flippers built from flat ellipsoids
        fl = spline([(s*.290, -.270, .150), (s*.430, -.235, .128), (s*.545, -.120, .092), (s*.610, .030, .058)], 5)
        for i, q in enumerate(fl):
            t = i/(len(fl)-1)
            G.append(ell(q, (.052*(1-.62*t)+.012, .062*(1-.55*t)+.010, .021*(1-.62*t)+.004), rot=(0, s*12, s*(-28+68*t))))
        rf = spline([(s*.165, .215, .135), (s*.245, .300, .112), (s*.300, .390, .078)], 4)
        for i, q in enumerate(rf):
            t = i/(len(rf)-1)
            G.append(ell(q, (.045*(1-.25*t), .055*(1-.2*t), .020*(1-.55*t)), rot=(0, s*10, s*(-34+10*t))))
    cut = [ell((s*.047, -.468, .212), (.0135, .0165, .0135), k=.006) for s in sides()]+[cone((s*.004, -.526, .172), (s*.047, -.455, .168), .0036, .0028, k=.004) for s in sides()]+[ell((s*.010, -.525, .190), (.0036, .006, .0030), k=.002) for s in sides()]
    V = mould(G, .022, .0092, 'gloss~.3#ffffff', cut, tol=.0007)
    p = S.parts[-1]
    refine(p, .017, 24000)
    paint(p, net)
    S.parts[-1].mat = 'skin~2#ffffff'
    for s in sides():
        eyeball((s*.0425, -.467, .212), (s*1, -.30, .10), .0132, '#3a2a18', .7, .9, '#0f0b09', lid='skin#5a6a48', open_=.80)

    def top(x, y):
        q = 1-(x/.272)**2-((y-.01)/(.352-.03*(y > 0)))**2
        return .150+.128*math.sqrt(max(0, q))**.92
    ball(1, (0, .01, .150), 'gloss#2c2014', s=(.264, .338, .118), lo=0, seg=40, rows=18)

    def scute(P, key, h=.0085):
        """A horny plate: outline P draped on the dome, raised, ringed with growth lines, rayed with colour."""
        P = np.asarray(P, float)
        c = P.mean(0)
        d = np.vstack([P[i]+(P[(i+1) % len(P)]-P[i])*t for i in range(len(P)) for t in (0, .25, .5, .75)])
        f_ = (1.0, .955, .90, .72, .70, .48, .46, .22, .04)
        z_ = (-.010, .55, 1., 1.03, .93, 1.08, .98, 1.12, 1.14)
        R = [[(*(c+(q-c)*f), top(*(c+(q-c)*f))+h*z) for q in d] for f, z in zip(f_, z_)]
        k = len(S.parts)
        loft(R, 'gloss~.4#ffffff', soft=34)
        an = lambda Q: np.arctan2(Q[:, 1]-c[1]-.02, Q[:, 0]-c[0])
        rad = lambda Q: np.hypot(Q[:, 0]-c[0], Q[:, 1]-c[1])/np.abs(d-c).max()
        paint(S.parts[k], lambda Q: blend(np.clip(.42+.34*np.sin(an(Q)*9+key*2)+.24*np.sin(an(Q)*17+key)-.20*rad(Q)+.2*waves(Q, 9, key, 3), 0, 1), '#3a2412', '#6e4320', '#a8702c', '#d9a950'))
    ys = np.array([-.305, -.205, -.085, .040, .160, .262])
    hw = np.array([.045, .062, .072, .070, .058, .040])
    g = .0035
    mids = [.5*(a+b) for a, b in zip(ys, ys[1:])]
    for i in range(5):
        y0, y1, ym = ys[i]+g, ys[i+1]-g, mids[i]
        scute([(-hw[i]*.62, y0), (hw[i]*.62, y0), (hw[i]*1.10+.006, ym), (hw[i+1]*.62, y1), (-hw[i+1]*.62, y1), (-hw[i]*1.10-.006, ym)], i)
    edge = lambda y, k: k*.272*math.sqrt(max(0, 1-((y-.01)/(.352-.03*(y > 0)))**2))
    rows = np.array([-.262, -.145, -.022, .100, .212])
    for s in sides():
        for i in range(4):
            y0, y1 = rows[i]+g, rows[i+1]-g
            x = lambda y: np.interp(y, [ys[0], mids[0], ys[1], mids[1], ys[2], mids[2], ys[3], mids[3], ys[4], mids[4], ys[5]], [hw[0]*.62, hw[0]*1.1+.006, .040, hw[1]*1.1+.006, .046, hw[2]*1.1+.006, .044, hw[3]*1.1+.006, .037, hw[4]*1.1+.006, .025])+.0045
            m = .5*(y0+y1)
            P = [(x(y0), y0), (x(m), m), (x(y1), y1), (edge(y1, .80), y1), (edge(m, .815), m), (edge(y0, .80), y0)]
            P = [(s*a, b) for a, b in P]
            scute(P if s < 0 else P[::-1], 7+i+5*(s > 0))
        # marginal plates round the rim
        an = np.radians(np.linspace(-84, 86, 12))
        for i in range(11):
            a0, a1 = an[i]+.018, an[i+1]-.018
            ell_ = lambda t, k: (s*k*.290*math.cos(t), .01+k*(.366-.03*(t > 0))*math.sin(t))
            def rim(u, v):
                t = a0+(a1-a0)*u
                k = .80+.24*v
                x_, y_ = ell_(t, k)
                return x_, y_, (top(x_, y_)+.0065 if k < .92 else .150+.052*max(0, 1-(k-.80)/.24)**.7+.003)
            q = sheet(rim if s > 0 else (lambda u, v: rim(1-u, v)), 5, 6, 'gloss~.4#ffffff', .006, soft=45)
            paint(q, lambda Q: blend(np.clip(.5+.5*waves(Q, 11, i, 3)+.25*np.sin(np.arctan2(Q[:, 1], Q[:, 0])*60), 0, 1), '#3a2412', '#8a5a28', '#d0a050'))
    # pale belly plates and a few barnacles
    for i in range(5):
        for s in sides():
            y0 = -.235+i*.100
            w_ = .165*math.sqrt(1-((y0+.05)/.33)**2)
            box(w_-.006, .090, .012, (s*w_/2, y0+.05, .082), 'leather~.6#e6dcae', b=.005)
    for x, y in ((.10, .20), (.13, .17), (-.17, -.10), (.055, .235)):
        with at(x, y, top(x, y)+.006):
            lathe([(0, .003), (.004, .009), (.0065, .008), (.013, 0), (0, 0)], m='bone#d9d2c0', seg=14, flute=(7, .10))


@asset('creatures', 'skeleton-warrior', 'dungeon-crawler soulslike isometric-crpg', 'enemy undead')
def _():
    S.budget = 50000
    b, bd, lt = '#d8ccac', '#a8936a', '#e8dfc4'
    age = lambda P: (1+.14*waves(P, 11, 3, 4))*(1-.20*np.clip(waves(P, 34, 8, 3), 0, 1))

    def bone(p, q, r, ends=1.75, twist=0., k=None):
        """Long bone: thin shaft, twin knuckles at each end."""
        p, q = np.array(p, float), np.array(q, float)
        d = (q-p)/np.linalg.norm(q-p)
        x = np.cross(d, [0, 1, 0]) if abs(d[1]) < .9 else np.array([1., 0, 0])
        x /= np.linalg.norm(x)
        G = [cone(p+d*r*2, (p+q)/2, r*1.08, r*.80, b), cone((p+q)/2, q-d*r*2, r*.80, r*1.02, b)]
        for e in (p, q):
            G += [ell(e+x*r*.85, r*ends*.72, bd), ell(e-x*r*.85, r*ends*.66, bd)]
        mould(G, r*.8, max(.0058, r*.42), 'bone#ffffff', tol=.0006, blur=r, shade=age)
    # skull and jaw
    with at(0, -.020, 1.625, (6, 0, -8)):
        G = [ell((0, .018, .040), (.071, .092, .073), b), ell((0, -.040, -.006), (.052, .046, .050), b), ell((0, -.066, -.046), (.031, .026, .024), lt), cone((-.045, -.066, .032), (.045, -.066, .032), .0125, None, b), cone((0, -.076, .022), (0, -.088, .004), .007, .006, b)]
        for s in sides():
            G += [cone((s*.040, -.062, -.014), (s*.066, -.010, -.008), .0095, .0075, b), ell((s*.036, -.066, -.014), (.017, .016, .013), b), ell((s*.060, -.012, .032), (.012, .030, .030), bd)]
        cut = [ell((s*.0285, -.088, .010), (.0185, .030, .0165), k=.008) for s in sides()]+[cone((s*.004, -.098, -.020), (s*.0065, -.094, -.031), .0048, .0060, k=.004) for s in sides()]+[ell((s*.064, -.030, .012), (.008, .020, .017), k=.008) for s in sides()]
        cut += [cone((.020, -.075, .090), (.046, -.030, .108), .0022, .0012, k=.003), cone((.046, -.030, .108), (.040, .015, .112), .0012, .0018, k=.003)]
        mould(G, .012, .0044, 'bone#ffffff', cut, tol=.00025, blur=.006, shade=age)
        J = [cone((s*.056, -.012, -.022), (s*.050, -.022, -.070), .0085, .0095, bd) for s in sides()]+[cone((s*.050, -.022, -.070), (s*.014, -.076, -.094), .0105, .0115, b) for s in sides()]+[cone((-.014, -.078, -.094), (.014, -.078, -.094), .0125, None, b)]
        mould(J, .008, .0046, 'bone#ffffff', tol=.0003, blur=.006, shade=age)
        for i in range(10):
            a = math.radians(-90+(i-4.5)*14)
            x, y = .0300*math.cos(a), -.0480+.0390*math.sin(a)
            if i != 7:
                box(.0072, .0070, .0125, (x, y, -.0720), 'bone#ede3c4', (0, 0, math.degrees(a)+90), b=.0022, taper=1.25)
            if i != 2:
                box(.0068, .0066, .0120, (x*1.02, y*1.0+.001, -.0880), 'bone#e4d8b6', (0, 0, math.degrees(a)+90), b=.0022, taper=.82)
        for s in sides():
            ball(.0070, (s*.0285, -.066, .010), 'glow#5fd8ff*1.5', seg=14, rows=9)
            ball(.0165, (s*.0285, -.058, .010), 'black', seg=14, rows=9)
        # dented iron cap with a nasal bar
        p = sheet(lambda u, v: tuple(np.array([.0785*math.cos(u*TAU), .100*math.sin(u*TAU)+.018, 0])*(math.sin(.06+v*1.50)+.03*(v > .95))+np.array([0, 0, .040+.092*math.cos(.06+v*1.50)-.006*math.sin(u*TAU*2+1)*v])), 44, 12, 'rust~.6#6f6660', .0045, soft=60)
        torus(1, .055, (0, .018, .046), 'iron#5d5650', seg=44, seg2=8) if 0 else tube([(.0825*math.cos(t), .1045*math.sin(t)+.018, .0455-.006*math.sin(t*2+1)) for t in np.linspace(0, TAU, 40, endpoint=False)], .0062, 'iron#5d5650', 9, 0, True)
        extr([(-.007, .052), (.007, .052), (.0085, .010), (0, -.004), (-.0085, .010)], .006, (0, -.094, 0), 'iron#5d5650', 'xz', b=.002)
        for i in ring(10, 0):
            pass
        for t in np.arange(10)*TAU/10:
            ball(.0048, (.0880*math.cos(t), .110*math.sin(t)+.018, .0455-.006*math.sin(t*2+1)), 'rust', seg=9, rows=6)
    # spine: drum, wings and spur to every vertebra
    sp = lambda z: .030-.030*math.sin((z-.95)*5.2)
    for i in range(13):
        z = .965+i*.0445
        k = 1.15-.035*i
        with at(0, sp(z), z, (6*math.sin(i*.6), 0, 0)):
            lathe([(0, 0), (.0215*k, 0), (.0235*k, .004), (.0190*k, .013), (.0190*k, .020), (.0235*k, .029), (.0215*k, .033), (0, .033)], m='bone#cbbc96', seg=16)
            tube([(0, .014*k, .016), (0, .040*k, .008), (0, .054*k, -.006)], [.009*k, .0065*k, .003], 'bone#bba980', 8, 3)
            for s in sides():
                tube([(s*.014*k, .010, .018), (s*.036*k, .020, .020)], [.0070*k, .0035], 'bone#bba980', 8, 0)
    # ribs, each its own size, two broken
    for s in sides():
        for i, w in enumerate((.098, .120, .134, .142, .143, .136, .118, .088)):
            z = 1.135+i*.040
            y0 = sp(z)
            if (s, i) == (1, 2):
                pts = [(0, y0, z+.03), (s*w*.72, y0+.035, z+.034), (s*w, y0-.020, z+.006)]
            else:
                pts = [(0, y0, z+.03), (s*w*.72, y0+.035, z+.034), (s*w, y0-.020, z+.006), (s*w*.86, -.080, z-.020), (s*w*.42, -.112, z-.018), (s*.016, -.118+.010*(i > 5), z-.004+.012*(i < 3))]
            q = spline(pts, 6)
            u = np.linspace(0, 1, len(q))
            tube(q, .0088*(1-.25*u), 'bone#cfc19c' if i % 2 else 'bone#d8ccac', 9, 0, flat=.62)
    mould([block_((0, -.118, 1.29), (.013, .0055, .100), .005, b), ell((0, -.116, 1.405), (.024, .010, .018), b), cone((0, -.118, 1.19), (0, -.110, 1.155), .008, .003, bd)], .01, .0055, 'bone#ffffff', tol=.0003, shade=age)
    # pelvis
    G = [ell((0, .032, .955), (.038, .022, .045), bd)]
    for s in sides():
        G += [cone((s*.030, .030, .965), (s*.098, .005, 1.000), .017, .015, b), cone((s*.098, .005, 1.000), (s*.112, -.045, .965), .015, .010, b), cone((s*.112, -.045, .965), (s*.078, -.020, .895), .010, .023, b), cone((s*.078, -.020, .890), (s*.018, -.052, .875), .014, .010, b), cone((s*.074, .000, .885), (s*.040, .012, .845), .014, .010, bd), ell((s*.066, .012, .975), (.040, .014, .034), b)]
    mould(G, .016, .0065, 'bone#ffffff', tol=.0005, blur=.01, shade=age)
    for s in sides():
        tube([(s*.014, -.112, 1.425), (s*.070, -.092, 1.437), (s*.125, -.030, 1.450), (s*.175, .004, 1.442)], [.0095, .0075, .0080, .0100], 'bone#d8ccac', 10, 5)
        extr(spline([(s*.030, .02), (s*.128, .155), (s*.150, .175), (s*.070, .182), (s*.034, .160)], 4, True), .007, (0, .092, 1.265), 'bone#c4b68e', 'xz', b=.0025)
        sh, el = np.array([s*.182, .008, 1.425]), np.array([s*.232, .030, 1.150])
        wr = np.array([-.235, -.205, 1.060]) if s < 0 else np.array([.225, -.215, 1.105])
        bone(sh, el, .0165)
        o = np.array([.012, 0, .004])
        bone(el-o, wr-o*.8, .0098, 1.6)
        bone(el+o, wr+o*.8, .0086, 1.6)
        d = (wr-el)/np.linalg.norm(wr-el)
        for i in range(6):
            ball(.0085, wr+d*(.012+.012*(i // 3))+np.array([((i % 3)-1)*.013, 0, ((i % 3)-1)*.004]), 'bone#bba980', seg=9, rows=7)
        # hand closed round the grip
        c0 = wr+d*.040
        for k in range(4):
            a0 = c0+np.array([s*.018, 0, .024-.016*k])
            q = [a0, a0+np.array([s*.004, -.034, 0]), a0+np.array([-s*.022, -.050, -.002]), a0+np.array([-s*.040, -.030, -.004])]
            for i in range(3):
                e0, e1 = q[i], q[i+1]
                tube([e0, (e0+e1)/2, e1], [.0058, .0040, .0054], 'bone#d8ccac', 8, 2)
        hp, kn, an = np.array([s*.092, -.012, .892]), np.array([s*.105, -.052, .495]), np.array([s*.105, .020, .090])
        bone(hp+[s*.012, 0, .0], kn+[0, 0, .012], .0205, 1.7)
        ball(.0265, (s*.078, -.012, .905), 'bone#d8ccac', seg=16, rows=12)
        ball(.0200, kn+[0, -.026, .002], 'bone#e0d5b6', s=(1, .6, 1.1), seg=14, rows=10)
        bone(kn+[0, .002, -.022], an, .0165, 1.8)
        bone(kn+[s*.022, .012, -.030], an+[s*.022, .006, .0], .0078, 1.6)
        mould([ell((s*.106, .045, .030), (.021, .036, .025), bd), ell((s*.106, -.005, .048), (.026, .036, .024), b), cone((s*.106, -.020, .044), (s*.108, -.070, .028), .022, .018, b)], .012, .0065, 'bone#ffffff', tol=.0005, shade=age)
        for k in range(5):
            x0 = s*.107+(k-2)*.0115
            x1 = s*.110+(k-2)*.0180
            L = .125-.010*abs(k-1.5)
            tube([(x0, -.062, .028), ((x0+x1)/2, -.090, .024), (x1, -L, .013)], [.0066, .0045, .0062], 'bone#d8ccac', 8, 3)
            tube([(x1, -L-.004, .012), (x1*1.0, -L-.020, .012), (x1, -L-.034, .006)], [.0056, .0044, .0024], 'bone#d0c39e', 8, 2)
    # what is left of its armour
    with at(-.205, .010, 1.440, (0, -16, 0)):
        for i in range(3):
            sheet(lambda u, v: tuple((.078+.010*i)*np.array([math.sin((v-.08)*1.25-.25)*1.0-.05, math.cos(math.pi*u)*(.92), math.cos((v-.08)*1.25-.25)])*np.array([-1, 1, 1])*(np.array([1, 1, 1]))+np.array([-.028*i, 0, -.030*i])) if 0 else
                  (-(.030*i+.052*v+.030*math.sin(math.pi*u)*v), .080*math.cos(math.pi*u)*(1+.05*i), .064*math.sin(math.pi*u)*(1-.25*v)-.034*i-.018*v), 16, 5, 'rust~.5#7a6a5e' if i != 1 else 'iron~.6#625b55', .004, soft=60)
        for t in (.12, .5, .88):
            ball(.0055, (-.012, .078*math.cos(math.pi*t), .064*math.sin(math.pi*t)+.002), 'brass#8a6a34', seg=10, rows=6)
    tube([(-.150, -.075, 1.455), (-.045, -.128, 1.33), (.060, -.128, 1.17), (.125, -.055, 1.02), (.100, .062, .995), (-.020, .098, 1.16), (-.130, .100, 1.36), (-.165, .030, 1.475)], .012, 'leather~.5#4a3020', 9, 5, True, flat=.32)
    with at(.055, -.136, 1.180, (0, 46, 0)):
        pipe(.020, .013, .006, (0, 0, 0), 'brass#8a6a34', 20, axis='y')
    torus(1, .1, m='black', seg=3) if 0 else tube([(.128*math.cos(t), .078*math.sin(t)-.010, .985+.010*math.sin(t*2)) for t in np.linspace(0, TAU, 28, endpoint=False)], .0165, 'leather~.5#4a3020', 9, 0, True, flat=.35)
    r_ = np.random.default_rng(5)
    jag = r_.uniform(.35, 1, 34)
    for y, w0, k0 in ((-.094, .078, 1.), (.076, .070, .85)):
        p = sheet(lambda u, v: ((2*u-1)*w0*(1+.25*v), y-np.sign(-y)*0+(-1 if y < 0 else 1)*(.006+.020*v+.012*math.sin(u*15+v*2)*v), .985-.36*k0*v*np.interp(u*33, range(34), jag)), 33, 12, 'cloth#ffffff', .003, soft=70)
        paint(p, lambda P: blend(np.clip((P[:, 2]-.60)/.38+.25*waves(P, 14, 2, 3), 0, 1), '#241214', '#5a1f20', '#7a2a26'))
    # notched blade and split shield
    with at(-.232, -.262, 1.078, (32, -10, 0)):
        e = np.array([(.0235, .00), (.0230, .12), (.0170, .135), (.0228, .152), (.0222, .30), (.0150, .312), (.0212, .335), (.0200, .52), (.0140, .60), (0, .665)])
        L_ = np.vstack([e, (e*[-1, 1])[-2::-1]])
        L_[len(e)+3:len(e)+5, 0] *= .9
        q = lambda k: np.c_[L_[:, 0]*k, L_[:, 1]]
        extr(L_, .0024, (0, 0, .062), 'rust~.4#7d6a5c', 'xz', b=.0008)
        extr(np.c_[L_[:, 0]*.62, L_[:, 1]*.965+.006], .0072, (0, 0, .062), 'steel#8b8681', 'xz', b=.0028)
        tube([(-.088, 0, .066), (-.050, 0, .054), (0, 0, .052), (.050, 0, .054), (.088, 0, .066)], [.0100, .0080, .0095, .0080, .0100], 'rust#6a584a', 10, 5)
        for s in sides():
            ball(.0125, (s*.090, 0, .067), 'rust#6a584a', seg=12, rows=9)
        grip(.0125, .118, (0, 0, -.066), 'leather~.4#3a261a', 10)
        lathe([(0, -.030), (.012, -.028), (.020, -.014), (.012, 0), (0, 0)], (0, 0, -.064), 'rust#6a584a', 16)
    with at(.262, -.300, 1.105, (82, 0, 16)):
        n_ = 8
        for i in range(n_):
            x0, x1 = -.235+i*.470/n_+.0015, -.235+(i+1)*.470/n_-.0015
            h = lambda x: math.sqrt(max(.0001, .238**2-x*x))
            xs = np.linspace(x0, x1, 5)
            up_, dn_ = [h(x) for x in xs], [-h(x) for x in xs]
            if i == 6:
                up_ = [v*f_ for v, f_ in zip(up_, (.62, .55, .66, .50, .60))]
            extr([(x, y) for x, y in zip(xs, dn_)]+[(x, y) for x, y in zip(xs[::-1], up_[::-1])], .015, m='wood~.5#%s' % ('6a4e36', '5a4330', '745840')[i % 3], plane='xy', b=.003, grain='y')
        for a0, a1 in ((75, 300), (-52, 34)):
            t = np.radians(np.linspace(a0, a1, 30))
            tube(np.c_[.238*np.cos(t), .238*np.sin(t), np.full(30, .008)], .0095, 'iron#5d5650', 9, 0)
        for i in range(12):
            if i not in (1, 2):
                ball(.0060, (.222*math.cos(i*TAU/12+.2), .222*math.sin(i*TAU/12+.2), .0165), 'rust', seg=9, rows=6)
        lathe([(.082, .014), (.080, .020), (.058, .022), (.052, .040), (.030, .058), (0, .064)], m='iron#5d5650', seg=28)
        for i in range(6):
            ball(.0055, (.069*math.cos(i*TAU/6), .069*math.sin(i*TAU/6), .022), 'brass#8a6a34', seg=9, rows=6)
        for x in (-.12, .10):
            tube([(x, -.150, -.004), (x, 0, -.040), (x, .150, -.004)], .012, 'leather~.5#4a3020', 8, 5, flat=.35)


@asset('creatures', 'unicorn-plush', 'virtual-pet merge-puzzle party-minigames', 'toy cute')
def _():
    S.budget = 42000
    w, pk, sh = '#f3edf0', '#f0aac2', '#e3d5de'
    G = [ell((0, .040, .155), (.096, .122, .096), w), ell((0, -.065, .185), (.074, .068, .080), w), cone((0, -.075, .205), (0, -.110, .285), .066, .062, w), ell((0, -.125, .335), (.084, .086, .080), w), ell((0, -.210, .305), (.058, .054, .048), pk)]
    for s in sides():
        for y in (-.070, .125):
            G += [cone((s*.060, y, .115), (s*.074, y-.008, .055), .043, .042, w), cone((s*.075, y-.009, .034), (s*.075, y-.009, .026), .044, .042, pk)]
    seams = lambda P: -.0022*np.exp(-(P[..., 0]/.0026)**2)+.0010*waves(P.reshape(-1, 3), 30, 4, 4).reshape(P.shape[:-1])
    V = mould(G, .020, .0072, 'velvet~.6#ffffff', [ell((s*.070, -.178, .352), (.006, .012, .006), k=.012) for s in sides()], seams, tol=.0005, blur=.004, shade=lambda P: 1+.05*waves(P, 12, 3, 4))
    fur(.011, (0, .5, -.8), n=2300, w=1.0, lift=.35, vary=.05, bend=.3, where=lambda P: P[:, 2] > .012)
    th = 'cloth~.2#c98aa6'

    def sew(pts, n, l=.0062, r_=.0010, m=th):
        q = spline(np.asarray(pts, float), 6)
        s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        for t in np.linspace(.02, .98, n)*s_[-1]:
            a, b_ = ([np.interp(np.clip(t+o, 0, s_[-1]), s_, q[:, i]) for i in range(3)] for o in (-l/2, l/2))
            rod(a, b_, r_, m, seg=5)
    fr = lambda x, z: (x, front(V, x, z)-.0008, z)
    # embroidered eyes with lashes, smile, nostrils and blush
    for s in sides():
        c0 = np.array([s*.0655, -.1815, .3500])
        nn = np.array([s*.62, -1, .12])
        nn /= np.linalg.norm(nn)
        eyeball(c0-nn*.0035, nn, .0165, '#6a4a9a', .55, .90, '#251c33', seg=30)
        for k in range(4):
            a = math.radians(28+k*26)
            d = np.array([s*math.cos(a)*.75, .10, math.sin(a)])
            p0 = c0+nn*.004+d*.0145
            tube([p0, p0+d*.007+nn*.002, p0+d*.013+np.array([s*.004, 0, .002])], [.0014, .0012, .0004], 'cloth~.2#3a2c48', 6, 3)
        ball(.012, (s*.066, -.1905, .3200), 'velvet~.4#f08aa8', s=(1, .35, .8), rot=(0, 0, s*40), seg=14, rows=8)
        x = s*.020
        ball(.0050, (x, front(V, x, .314)+.001, .314), 'cloth~.2#b85a80', s=(1, .5, 1.3), seg=12, rows=8)
        # ears with satin lining, bow stitching at the hooves
        with at(s*.048, -.098, .398, (6, s*22, s*-14)):
            loft([np.c_[circ(.0215*k, 14, ry=.0100*k), np.full(14, z)] for z, k in ((-.006, .85), (.008, 1.05), (.024, 1.02), (.040, .72), (.052, .34), (.057, .05))], 'velvet~.6#f3edf0', soft=75)
            loft([np.c_[circ(.0145*k, 12, ry=.0042*k)+[0, -.0080*min(1, k+.1)], np.full(12, z)] for z, k in ((.002, .7), (.012, 1.05), (.024, 1.0), (.038, .62), (.047, .10))], 'silk#f2a0bc', soft=75)
        for y in (-.070, .125):
            sew([(s*.075+.0445*math.cos(t), y-.009+.0445*math.sin(t), .0470) for t in np.linspace(0, TAU, 13)], 16)
        with at(s*.093, .062, .168, (0, 0, s*90)):
            h_ = lambda k: [(k*.0155*math.sin(t)**3, k*(.0125*math.cos(t)-.0050*math.cos(2*t)-.0020*math.cos(3*t)-.0010*math.cos(4*t))) for t in np.linspace(0, TAU, 28, endpoint=False)]
            extr(h_(1.25), .005, (0, -.0015, 0), 'velvet~.4#ef7fa6', 'xz', b=.0018)
            sew([(a, -.0045, c_) for a, c_ in h_(1.02)]+[(0, -.0045, .0055)], 16, .0045, .0007, 'cloth~.2#fff2f6')
    q = [fr(x, z) for x, z in ((-.026, .292), (-.014, .283), (0, .280), (.014, .283), (.026, .292))]
    tube(q, .0013, 'cloth~.2#b85a80', 6, 4)
    # twisted satin horn
    with at(0, -.158, .402, (24, 0, 0)):
        t = np.linspace(0, 1, 30)
        round_loft([(.0185*(1-k)**.85+.0008, .115*k) for k in t], 'gold', 24, wob=[(3, .11, 74)], soft=70)
        torus(.0175, .0035, (0, 0, .002), 'cloth~.2#e8b93a', seg=24, seg2=8)
    # yarn mane and tail in five colours
    cs = ('#ee6f9f', '#f6bf45', '#58c4ae', '#6a92ec', '#a56ede')
    g = np.random.default_rng(9)

    def yarn(pts, c_, r_=.0042):
        q = spline(np.asarray(pts, float), 6)
        k = np.arange(len(q))
        tube(q, r_*g.uniform(.9, 1.1)*(1+.10*np.sin(k*2.1+g.uniform(0, 6)))*np.interp(k/len(q), (0, .92, 1), (1, 1, .5)), 'knit~.12'+c_, 7, 0)
    for i in range(44):
        t = (i+.5)/44
        c0 = np.array([g.normal(0, .0015), -.128+.112*t**1.35, .412+.010*math.sin(t*3)-.185*t**1.5])
        s = -1 if i % 3 else 1
        if t < .16:
            yarn([c0, c0+[g.uniform(-.018, .018), -.030, .012+.0009*i], c0+[g.uniform(-.030, .030), -.058, -.018], c0+[g.uniform(-.034, .034), -.066, -.044]], cs[i % 5])
            continue
        L = g.uniform(.085, .125)
        yarn([c0, c0+[s*.030, .010, .012], c0+[s*(.062+.018*(1-t)), .008+g.normal(0, .006), -L*.45], c0+[s*(.066+.016*(1-t))+g.normal(0, .005), .012+g.normal(0, .010), -L]], cs[int(t*4.99) if i % 2 else i % 5])
    for i in range(24):
        a, k = i*2.4, math.sqrt((i+.5)/24)
        o = np.array([math.cos(a), math.sin(a), 0])*.020*k
        yarn([np.array([0, .150, .190])+o*.4, np.array([0, .200, .215])+o*.6, np.array([0, .238, .160])+o*1.4, np.array([0, .236, .085])+o*1.7+[0, 0, .012*k], np.array([0, .222+.01*k, .040+.02*k])+o*1.1], cs[i % 5])
    torus(.0125, .0042, (0, .172, .206), 'silk#ef7fa6', (58, 0, 0), 20, 8)
    # satin neck bow and a hang tag
    with at(0, -.158, .236, (-20, 0, 0)):
        for s in sides():
            pillow((s*.024, 0, 0), (90, 0, s*10), .042, .030, .014, 'silk#b478e0', n=(14, 10), square=2.4)
            sheet(lambda u, v: (s*(.004+.024*v+(2*u-1)*.008*(1+.5*v)), -.002-.004*math.sin(v*5), -.004-.048*v+.006*abs(2*u-1)*v), 6, 8, 'silk#a868d6', .0014, soft=75)
        ball(.0095, (0, -.004, 0), 'silk#c48cf0', s=(1, .8, 1.1), seg=16, rows=10)
    tube([(.064+.0*t, -.05, .18) for t in range(1)]+[(.066, -.070, .200), (.090, -.082, .176)], .0007, 'cloth~.2#ffffff', 4, 4)
    with at(.092, -.083, .160, (0, 0, 46)):
        extr(h_(1.3), .0016, (0, 0, 0), 'paper#e84f86', 'xz', b=.0004)
