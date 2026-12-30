"""Builders for whole families of models. Each takes the features that set one member apart."""
from shapes import *  # noqa: F401,F403
from shapes import S


def sword(pts, t=.009, curve=0., guard='bar', gw=.2, gm='brass', gl=.17, gr=.0145, wrap='leather', pommel='disc', m='steel', fuller=.5, z=.26):
    """Blade stations, guard style, grip length and radius, pommel style."""
    blade(pts, t, m, (0, 0, z), curve=curve)
    H = pts[-1][1]
    if fuller:
        box(pts[0][0]*.45, t*1.15, H*fuller, (0, 0, z+.01), 'darksteel', b=.0015)
    g = z-.02
    if guard == 'bar':
        box(gw, .022, .022, (0, 0, g), gm, b=.006)
    elif guard == 'curved':
        tube([(-gw/2, 0, g+.05), (-gw*.3, 0, g+.012), (0, 0, g+.008), (gw*.3, 0, g+.012), (gw/2, 0, g+.05)], [.006, .01, .014, .01, .006], gm, 8)
    elif guard == 'disc':
        cyl(gw/2, .008, (0, 0, g+.008), gm, seg=28)
    elif guard == 'basket':
        cyl(.045, .008, (0, 0, g+.008), gm, seg=24)
        box(gw, .012, .012, (0, 0, g+.012), gm)
        for i in ring(4, 0, 20):
            tube([(.043, 0, g+.01), (.055, 0, g-.05), (.04, 0, g-.12), (.012, 0, g-gl)], .0035, gm, 6)
    elif guard == 'knuckle':
        box(gw, .02, .016, (0, 0, g+.004), gm, b=.005)
        tube([(gw*.42, 0, g+.01), (gw*.5, 0, g-.06), (gw*.35, 0, g-gl), (0, 0, g-gl-.01)], .0055, gm, 7)
    grip(gr, gl, (0, 0, g-gl), wrap)
    p = g-gl
    if pommel == 'disc':
        cyl(.024, .016, (0, 0, p-.018), gm, axis='y', seg=20)
    elif pommel == 'ball':
        ball(.02, (0, 0, p-.014), gm, seg=14)
    elif pommel == 'ring':
        torus(.02, .005, (0, 0, p-.02), gm, axis='y', seg=20, seg2=6)
    elif pommel == 'cap':
        cyl(gr*1.15, .014, (0, 0, p-.012), gm, seg=14)


def haft(h, r=.016, m='walnut', wrap=(.1, .2), cap='iron'):
    tube([(0, 0, 0), (0, 0, h*.5), (0, 0, h)], [r, r*.92, r], m, 10, 3)
    if wrap:
        grip(r*1.18, wrap[1], (0, 0, wrap[0]), 'leather#3e2a1c', 10)
    if cap:
        cyl(r*1.25, .04, m=cap, seg=12)


def quadruped(L=1., H=1., body=.2, chest=None, neck=(.25, .35), head=(.12, .3), leg=.06, coat='#8a5a34', belly=None, sock=None, tail=('thin', .4), ears=('point', .08),
              horns=None, mane=None, snout=None, m='fur', res=62, hoof=None, nose='#1c1614', hump=0., eye=.018, k=.03, belly_drop=0., spots=None, neck_r=None, tusk=False):
    """Standing four-legged animal facing -Y. L is the body length and H the shoulder height. neck is (forward, up),
    head is (radius, length)."""
    c2, sk = belly or coat, sock or coat
    ch = chest or body
    by, fy = L*.42, -L*.36
    zc = H-ch*.95
    nr = neck_r or ch*.55
    n1 = np.array((0, fy-neck[0], zc+ch*.45+neck[1]))
    hr, hl = head
    sr = snout or hr*.62
    P = [((0, by*.75, H-body), (0, fy*.7, zc), body, ch, coat), ((0, 0, H-body*1.15-belly_drop), None, (body*.86, L*.36, body*.95), 0, c2),
         ((0, fy*.8, zc+ch*.3), n1, nr*1.15, nr*.72, coat), (n1+[0, -hr*.3, hr*.15], None, (hr*.95, hr*1.1, hr), 0, coat),
         (n1+[0, -hr*.5, 0], n1+[0, -hl, -hl*.32], hr*.74, sr, coat if not snout else c2)]
    if hump:
        P.append(((0, fy*.55, H-ch*.2), None, (ch*.6, L*.18, hump), 0, coat))
    for s in sides():
        for y, fr in ((fy*.8, 1), (by*.82, 0)):
            x = s*(ch if fr else body)*.62
            kx = (x, y+(.0 if fr else L*.05), H*.33)
            P += [((x, y, H*.62), kx, leg*(1.5 if fr else 1.9), leg*.85, coat), (kx, (x, y+(0 if fr else L*.02), H*.07), leg*.8, leg*.62, sk),
                  ((x, y-leg*.1, leg*.55), (x, y-leg*(.4 if hoof else 1.1), leg*.5), leg*.72, leg*.62, hoof or sk)]
    kind, tl = tail
    t0 = np.array((0, by*.75+body*.8, H-body*.55))
    if kind in ('thin', 'bushy', 'up'):
        d = (0, .35, -.9) if kind != 'up' else (0, .5, .85)
        a = t0+np.array(d)*tl*.5
        b = t0+np.array(d)*tl
        r = {'thin': (.035, .02), 'bushy': (.05, .085), 'up': (.045, .035)}[kind]
        P += [(t0-[0, body*.3, 0], a, r[0]*H, r[1]*H, coat), (a, b, r[1]*H, r[1]*.5*H, coat if kind != 'bushy' else (sock or coat))]
    elif kind == 'stub':
        P.append((t0+[0, body*.05, 0], None, (tl, tl, tl), 0, c2))
    V = sdf(P, k*H, res, m)
    ey = n1+[0, -hr*.55, hr*.4]
    ex = flank(V, ey[1], ey[2])
    ty, el = ears
    ec = m+coat
    for s in sides():
        e = n1+[s*hr*.62, hr*.15, hr*.85]
        if ty == 'point':
            loft([np.c_[circ(el*.42*q, 8, ry=el*.18*q), np.full(8, z*el)] for z, q in ((-.2, 1), (.3, 1), (.75, .55), (1.05, .06))], ec, tuple(e), (0, s*16, 0), soft=70)
        elif ty == 'side':
            leaf(el, el*.55, tuple(n1+[s*hr*.75, hr*.1, hr*.5]), ec, (0, 5, 0 if s > 0 else 180), t=.012*H, droop=.25)
        elif ty == 'round':
            ball(el*.5, tuple(e), ec, s=(1, .5, 1), seg=12, rows=8)
        elif ty == 'flop':
            ball(el*.5, tuple(n1+[s*hr*.95, 0, -hr*.05]), ec, s=(.3, .6, 1.1), rot=(0, s*8, 0), seg=12, rows=8)
        elif ty == 'big':
            ball(el*.5, tuple(n1+[s*(hr*.9+el*.3), hr*.5, -hr*.1]), ec, s=(.95, .13, 1.1), rot=(0, 0, s*28), seg=18, rows=12)
        ball(eye, (s*(ex-eye*.1), ey[1], ey[2]), 'gloss#15100d', seg=10, rows=8)
        ball(eye*.3, (s*(ex+eye*.6), ey[1]-eye*.45, ey[2]+eye*.45), 'white', seg=6, rows=4)
        tip = n1+[0, -hl-sr*.72, -hl*.32+sr*.3]
        ball(sr*.18, (s*sr*.35, front(V, sr*.35, tip[2])+sr*.05, tip[2]), 'gloss'+nose, seg=8, rows=6)
        if horns:
            hm, pts, r = horns
            tube([tuple(n1+[s*x*hr, y*hr, z*hr]) for x, y, z in pts], [r, r*.7, r*.1], hm, 8)
        if tusk:
            tube([tuple(n1+[s*sr*.8, -hl*.8, -hl*.4]), tuple(n1+[s*sr*1.3, -hl*1.15, -hl*.45]), tuple(n1+[s*sr*1.2, -hl*1.4, -hl*.15])], [sr*.25, sr*.2, .002], 'bone', 8)
    if mane:
        mm, ml = mane
        a, b = np.array((0, fy*.55, H+.01)), n1+[0, hr*.35, hr*1.05]
        for i in range(16):
            p = a+(b-a)*i/15
            for s in sides():
                tube([p, p+[s*nr*.75, .02, -ml*.35], p+[s*nr*.95, .05, -ml*rand(.8, 1.1)]], [.02*H, .022*H, .004], mm, 5, 3)
    if spots:
        sm, n, r = spots
        for i in range(n):
            a = rand(-1.2, 1.2)
            y = rand(fy*.7, by*.8)
            f = (y-fy*.7)/(by*.75-fy*.7)
            R = ch+(body-ch)*np.clip(f, 0, 1)
            ball(r*rand(.6, 1.2), (R*1.01*math.sin(a), y, (zc+(H-body-zc)*np.clip(f, 0, 1))+R*1.01*math.cos(a)), sm, s=(1, 1.2, .14), rot=(0, math.degrees(a), 0), seg=9, rows=5)


def gun(L=.7, rec=(.22, .06, .036), barrel=(.3, .01), stock='fixed', mag=(.12, .05, 12), guard=.2, sight='iron', m='gunmetal', fm='black', pump=False, drum=False, muzzle=None,
        gripped=True, scope=None, bipod=False, twin=False, top=0.):
    """Long gun pointing along -Y, resting level with its receiver at the origin."""
    rl, rh, rw = rec
    box(rw, rl, rh, (0, 0, -rh/2), m, b=.007)
    bl, br = barrel
    for x in ((-br*1.15, br*1.15) if twin else (0,)):
        cyl(br, bl, (x, -rl/2-bl/2+.01, rh*.15), 'darksteel', axis='y', seg=14)
        pipe(br*1.25, br*.62, .02, (x, -rl/2-bl-.004, rh*.15), 'darksteel', 14, axis='y')
    if guard:
        box(rw*1.12, guard, rh*.72, (0, -rl/2-guard/2, -rh*.42), fm, b=.01)
    if pump:
        box(rw*1.3, .13, .042, (0, -rl/2-guard*.75, -rh*.62), fm, b=.012)
        for i in range(6):
            box(rw*1.34, .006, .03, (0, -rl/2-guard*.75-.05+i*.02, -rh*.55), 'rubber')
        cyl(br*.9, bl*.85, (0, -rl/2-bl*.42, -rh*.22), 'darksteel', axis='y', seg=12)
    if gripped:
        extr([(rl*.2, -rh*.4), (rl*.2+.045, -rh*.4), (rl*.2+.075, -rh/2-.1), (rl*.2+.035, -rh/2-.11)], rw*.85, m=fm, plane='yz', b=.007)
    tube([(0, rl*.2+.005, -rh*.45), (0, rl*.2, -rh/2-.035), (0, rl*.2-.055, -rh/2-.035), (0, rl*.2-.065, -rh*.45)], .003, m, 6)
    box(.005, .008, .024, (0, rl*.2-.025, -rh/2-.028), 'darksteel')
    if mag:
        ml, mw, lean = mag
        with at(0, -rl*.12, -rh*.4, (-lean, 0, 0)):
            if drum:
                cyl(.055, rw*1.3, (0, 0, -.055), fm, axis='x', seg=24)
                cyl(.02, rw*1.4, (0, 0, -.055), 'darksteel', axis='x', seg=12)
            else:
                box(rw*.68, mw, ml, (0, 0, -ml), m, b=.004)
                box(rw*.74, mw*1.08, .012, (0, 0, -ml-.002), fm, b=.003)
    y0 = rl/2
    if stock == 'fixed':
        extr([(y0-.01, rh*.3), (y0+.2, rh*.25), (y0+.23, rh*.25), (y0+.23, -.09), (y0+.19, -.085), (y0+.05, -rh*.4), (y0-.01, -rh*.4)], rw*.9, m=fm, plane='yz', b=.01)
        box(rw*.95, .012, rh*.3+.1, (0, y0+.234, -.093), 'rubber')
    elif stock == 'wood':
        extr(spline([(y0-.01, rh*.4), (y0+.06, rh*.1), (y0+.2, rh*.12), (y0+.3, 0), (y0+.29, -.12), (y0+.16, -.07), (y0+.05, -.055), (y0-.01, -rh*.45)], 4, True), rw*.95, m=fm, plane='yz', b=.012)
        box(rw*.9, .01, .115, (0, y0+.302, -.117), 'darksteel')
    elif stock == 'wire':
        for s in sides():
            tube([(s*rw*.3, y0, rh*.2), (s*rw*.3, y0+.2, rh*.1), (s*rw*.3, y0+.21, -.08)], .005, 'darksteel', 6, 0)
        box(rw, .012, .1, (0, y0+.21, -.09), 'rubber')
    zt = rh/2
    if sight == 'iron':
        box(.006, .008, .022, (0, -rl/2-bl*.86, rh*.15+br*.5), m)
        box(.02, .012, .016, (0, rl*.3, zt-.002), m)
    if scope:
        sl, sr = scope
        for y in sides():
            box(.014, .02, .022, (0, y*sl*.22, zt-.003), m)
        cyl(sr*.72, sl, (0, 0, zt+.016+sr), fm, axis='y', seg=18)
        for y in sides():
            cyl(sr, sl*.24, (0, y*sl*.42, zt+.016+sr), fm, axis='y', seg=20)
        cyl(sr*.82, sl*1.09, (0, 0, zt+.016+sr), 'gloss#3a5aa8', axis='y', seg=18)
        cyl(sr*.4, .02, (0, 0, zt+.016+sr*1.8), fm, seg=12)
    if muzzle:
        r, l, mm = muzzle
        cyl(r, l, (0, -rl/2-bl-l/2, rh*.15), mm, axis='y', seg=16)
        cyl(br*.8, l+.002, (0, -rl/2-bl-l/2, rh*.15), 'black', axis='y', seg=12)
    if bipod:
        for s in sides():
            rod((0, -rl/2-bl*.7, -.01), (s*.1, -rl/2-bl*.74, -.17), .005, 'darksteel')
            ball(.009, (s*.1, -rl/2-bl*.74, -.17), 'rubber', seg=8, rows=6)


def house(w=8, d=6, floors=1, h=2.8, wall='plaster', roof='gable', rm='tile', rh=2.2, trim='white', dm='walnut', win=2, lit=False, base='stone', chimney=None, porch=False, wm=(1.0, 1.2),
          over=.35, dx=0., shutters=None, bars=(1, 1), garage=False, side=2):
    """Rectangular house facing -Y with evenly placed windows. Returns the height of the eaves."""
    box(w+.3, d+.3, .35, m=base, b=.04)
    z = .35
    H = floors*h
    box(w, d, H, (0, 0, z), wall, b=.02)
    for s in sides():
        for y in sides():
            box(.2, .2, H, (s*(w/2-.07), y*(d/2-.07), z), trim)
    for f in range(floors):
        zz = z+f*h
        if f:
            box(w+.08, d+.08, .14, (0, 0, zz-.07), trim)
        xs = [-w/2+w*(i+.5)/win for i in range(win)]
        for x in xs:
            if f == 0 and (abs(x-dx) < wm[0]*.5+.75 or (garage and x > w*.12)):
                continue
            window(wm[0], wm[1], (x, -d/2, zz+.85), frame=trim, bars=bars, lit='glow#ffd08a*.5' if lit else None)
            for s in sides() if shutters else ():
                box(wm[0]*.42, .05, wm[1], (x+s*wm[0]*.73, -d/2-.02, zz+.85), shutters)
        for s in sides():
            for j in range(side):
                y = -d/2+d*(j+.5)/side
                window(wm[0]*.9, wm[1], (s*w/2, y, zz+.85), (0, 0, s*90), trim, bars=bars)
    door(1.0, 2.1, (dx, -d/2, z), m=dm, frame=trim)
    for i in range(2):
        box(1.7, .35, .35-.17*i, (dx, -d/2-.3-.35*i, 0), base)
    if garage:
        gx = w*.3
        box(w*.36, .08, 2.2, (gx, -d/2-.02, .3), trim)
        for k in range(4):
            box(w*.34, .05, .5, (gx, -d/2-.05, .34+k*.53), 'paint#d9d6cc')
    t = z+H
    if roof == 'gable':
        gable(w, d, rh, (0, 0, t), rm, wall, over, .14)
    elif roof == 'hip':
        hip(w, d, rh, (0, 0, t), rm, over)
    elif roof == 'flat':
        box(w+over, d+over, .25, (0, 0, t), trim)
        box(w+over-.3, d+over-.3, .05, (0, 0, t+.24), 'concrete')
    elif roof == 'mansard':
        V = [np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)])*[w/2*k+q, d/2*k+q] for k, q in ((1, over), (.84, 0))]
        hull(np.vstack([np.c_[V[0], np.full(4, t)], np.c_[V[1], np.full(4, t+rh)]]), rm)
        for x in np.linspace(-w*.3, w*.3, max(2, win-1)):
            box(1.0, .9, 1.3, (x, -d/2+.35, t+.25), trim)
            window(.7, .85, (x, -d/2-.1, t+.45), frame=trim)
            box(1.2, 1.1, .1, (x, -d/2+.3, t+1.55), rm)
    if chimney:
        box(.7, .7, rh+1.0, (chimney, d*.18, t), 'brick', b=.02)
        box(.85, .85, .14, (chimney, d*.18, t+rh+1.0), base)
        cyl(.15, .35, (chimney, d*.18, t+rh+1.1), 'terracotta')
    if porch:
        box(w, 1.7, .3, (0, -d/2-.9, 0), 'oak')
        for i in range(5):
            x = -w/2+.12+(w-.24)*i/4
            if abs(x-dx) > .6:
                box(.12, .12, h-.25, (x, -d/2-1.6, .3), trim)
        beam((0, -d/2+.05, z+h+.2), (0, -d/2-2.0, z+h-.3), w+.5, .1, rm)
        for s in sides():
            box((w-1.8)/2, .05, .07, (s*(w/2+.9)/2, -d/2-1.6, 1.05), trim)
            for i in range(int(w)):
                x = s*(.95+i*(w/2-1)/max(1, w-1))
                box(.05, .04, .8, (x, -d/2-1.6, .3), trim)
    return t


def chair(w=.45, d=.45, h=.45, back=.5, m='oak', seat=None, slats=3, arms=False, style='slat', t=.045):
    """Dining-style chair with the back at +Y."""
    for x in sides():
        box(t, t, h, (x*(w/2-t/2), -d/2+t/2, 0), m, taper=1.15)
        beam((x*(w/2-t/2), d/2+.03, 0), (x*(w/2-t/2), d/2-t/2, h), t, t, m)
        beam((x*(w/2-t/2), d/2-t/2, h-.02), (x*(w/2-t/2), d/2+.06, h+back), t, t*.8, m)
        box(t*.5, d-t*1.5, .04, (x*(w/2-t/2), 0, h*.42), m)
        if arms:
            beam((x*w/2, d/2+.03, h+.22), (x*w/2, -d/2, h+.22), .055, .03, m)
            box(t*.8, t*.8, .23, (x*w/2, -d/2+.05, h), m)
    for y in sides():
        box(w-t*1.5, t*.6, .06, (0, y*(d/2-t*.6), h-.06), m)
    box(w+.02, d+.02, .03, (0, 0, h), m)
    if seat:
        box(w-.03, d-.03, .055, (0, 0, h+.025), seat, b=.025)
    a = -math.degrees(math.atan2(.07, back))
    with at(0, d/2-t/2, h, (a, 0, 0)):
        if style == 'slat':
            for i in range(slats):
                box(w-t, .02, back*.5/slats, (0, 0, back*(.42+.55*i/slats)), m)
        elif style == 'spindle':
            for i in range(5):
                rod(((i-2)*w*.17, 0, 0), ((i-2)*w*.17, 0, back*.9), .009, m)
            box(w, .03, back*.14, (0, 0, back*.88), m)
        elif style == 'pad':
            box(w-t*1.6, .06, back*.72, (0, -.01, back*.24), seat or m, b=.025)
            box(w-t, .03, .05, (0, 0, back*.94), m)
        elif style == 'cross':
            for s in sides():
                beam((-s*w*.42, s*.004, back*.1), (s*w*.42, s*.004, back*.9), .04, .016, m, (0, 1, 0))
            box(w-t, .025, .06, (0, 0, back*.9), m)


def fruit(profile, m, seg=26, sm=4, flute=None, stem=None, leaves=0, at_=(0, 0, 0), tint=None, lm='leaf#5b9a38'):
    lathe(profile, at_, m, seg, sm=sm, flute=flute, tint=tint)
    z = at_[2]+profile[-1][1]
    if stem:
        r, h, b = stem
        tube([(at_[0], at_[1], z-h*.1), (at_[0]+b*.3, at_[1], z+h*.6), (at_[0]+b, at_[1], z+h)], [r, r*.8, r*1.2], 'bark#5f6a35', 6)
    for i in range(leaves):
        leaf(profile_max(profile)*1.0, profile_max(profile)*.42, (at_[0], at_[1], z+.001), lm, (0, -14, i*360/leaves+15), droop=.35, t=.0006)


def profile_max(p):
    return max(r for r, _ in p)


def ship(R, m='paint#d9dee4', n=16, sm=4, z=0., sq=1.):
    """Fuselage from (half width, half height, y, z offset) stations; sq above 1 squares the section."""
    a = np.arange(n)*TAU/n
    e = 2/(1+sq)
    q = np.c_[np.sign(np.cos(a))*np.abs(np.cos(a))**e, np.sign(np.sin(a))*np.abs(np.sin(a))**e]
    return loft([np.c_[q[:, 0]*w, np.full(n, y), q[:, 1]*h+z+dz] for w, h, y, dz in R], m, sm=sm)


def wing(root, tip, span, t=.1, at_=(0, 0, 0), m='paint#d9dee4', dihedral=0., both=True, x0=0., tt=None):
    """Tapered wing. root and tip are (leading y, trailing y)."""
    def sec(y0, y1, k):
        c = y1-y0
        return [(y0, 0), (y0+c*.12, k*.42), (y0+c*.4, k*.5), (y1, .02*k), (y0+c*.5, -k*.4), (y0+c*.12, -k*.36)]
    X, Y, Z = at_
    for s in sides() if both else (1,):
        A, B = sec(*root, t), sec(*tip, tt or t*.45)
        loft([[(X+s*x0, Y+y, Z+z) for y, z in A], [(X+s*(x0+span), Y+y, Z+z+dihedral) for y, z in B]], m, soft=40)


def engine(r, L, at_=(0, 0, 0), m='gunmetal', glow='glow#4fc3ff'):
    x, y, z = at_
    cyl(r, L*.75, (x, y-L*.12, z), m, axis='y', seg=20)
    lathe([(r*.8, -L*.12), (r*1.12, L*.02), (r*1.0, L*.16), (r*.82, L*.14), (r*.7, 0), (r*.8, -L*.12)], (x, y+L*.36, z), 'darksteel', 20, rot=(-90, 0, 0))
    cyl(r*.74, .02*L, (x, y+L*.38, z), glow, axis='y', seg=20)


def bottle(profile, liq, fill=.6, stopper='cork', neck=None, seg=24, rot=(0, 0, 0), glass='glass', at_=(0, 0, 0), flute=None, wall=.88):
    """Glass vessel from an outer profile, filled to a share of its height, with a cork, glass or wax stopper."""
    P = np.asarray(profile, float)
    H, r = P[-1][1], P[-1][0]
    with at(*at_, rot=rot):
        lathe([(0, 0), *profile, (r*.72, H), (r*.7, H*.93), (0, H*.92)], m=glass, seg=seg, sm=0, flute=flute)
        z = np.linspace(H*.03, H*fill, 12)
        lathe([(0, H*.03), *[(np.interp(q, P[:, 1], P[:, 0])*wall, q) for q in z], (0, H*fill)], m=liq, seg=seg, flute=flute)
        if stopper == 'cork':
            cyl(r*.68, r*1.5, (0, 0, H-r*.6), 'wood#b98a58', r2=r*.85, seg=14)
        elif stopper == 'glass':
            cyl(r*.68, r, (0, 0, H-r*.6), glass, seg=14)
            ball(r*1.25, (0, 0, H+r*1.4), glass, seg=14, rows=10)
        elif stopper == 'wax':
            lathe([(r*1.08, -r*1.1), (r*1.12, -r*.2), (r*1.0, r*.35), (0, r*.45)], (0, 0, H), 'wax#a3262a', 14)
        torus(r*1.05, r*.14, (0, 0, H-r*.12), glass, seg=seg, seg2=6)


def bird(L=.3, H=.3, body=.07, neck=(.05, .08), head=.045, beak=(.05, .012), coat='#7a5a3a', belly=None, cap=None, wing=None, tail=(.12, .05, 0), leg=(.1, .006), lm='skin#d8902a',
         bm='gloss#e0a030', tilt=30, m='fur', eye=.008, wing_l=1., hook=False, web=False, neck_r=.5, fan=5, spread=0, wing_m=None, k=.02):
    """Standing bird facing -Y. L is the body length, H the height of the body centre, tilt lifts the chest."""
    a = math.radians(tilt)
    d = np.array([0, -math.cos(a), math.sin(a)])
    c = np.array([0, 0, H])
    f, b = c+d*L*.28, c-d*L*.3
    n1 = f+[0, -neck[0], neck[1]]
    be, wi = belly or coat, wing or coat
    V = sdf([(tuple(f), tuple(b), body, body*.62, coat), (tuple(c+d*L*.12+[0, -body*.25, -body*.28]), None, (body*.86, body*1.15, body*.86), 0, be),
         (tuple(f+[0, 0, body*.2]), tuple(n1), body*neck_r*1.25, head*.8, cap or coat), (tuple(n1), None, (head, head*1.1, head), 0, cap or coat)], k, 44, m)
    up = np.cross((1, 0, 0), d)
    ey = n1+[0, -head*.45, head*.25]
    ex = flank(V, ey[1], ey[2])
    wm = (wing_m or m)+wi
    for s in sides():
        for i in range(6):
            t = i/5
            p = c+d*L*(.2-.2*t)+[s*(body*(.93-.03*t)), 0, body*(.35-.5*t)]
            l = L*wing_l*(.5+.3*t)*(1 if i < 5 else .9)
            with at(*p, rot=(0, 0, -90 if s > 0 else -90)):
                with at(rot=(0, 0, 180)):
                    sheet(lambda u, v: (l*u*math.cos(a)+math.sin(a)*(v-.5)*body*.75*math.sin(math.pi*min(1, u*.8+.2)), -s*(body*.16*math.sin(math.pi*u)-u*body*.35+s*0)*1.0-s*i*.0012*body/.07, -l*u*math.sin(a)+math.cos(a)*(v-.5)*body*.75*math.sin(math.pi*min(1, u*.8+.2))), 6, 3, wm, body*.05)
        if eye:
            ball(eye, (s*(ex-eye*.1), ey[1], ey[2]), 'gloss#15100d', seg=8, rows=6)
            ball(eye*.32, (s*(ex+eye*.6), ey[1]-eye*.45, ey[2]+eye*.45), 'white', seg=6, rows=4)
        if leg[0]:
            hip = c+[s*body*.45, 0, -body*.55]
            rod(tuple(hip), (s*body*.5, 0, leg[1]*1.2), leg[1], lm, seg=7)
            for q in (-28, 0, 28):
                r = math.radians(q)
                rod((s*body*.5, 0, leg[1]), (s*body*.5+math.sin(r)*body*.7, -math.cos(r)*body*.75, leg[1]*.7), leg[1]*.8, lm, leg[1]*.5, 6)
            rod((s*body*.5, 0, leg[1]), (s*body*.5, body*.35, leg[1]*.7), leg[1]*.8, lm, leg[1]*.5, 6)
            if web:
                extr([(0, 0), (-body*.36, -body*.7), (0, -body*.76), (body*.36, -body*.7)], leg[1]*.9, (s*body*.5, 0, 0), lm, 'xy', b=0)
    bl, br = beak
    tip = n1+[0, -head*.85, 0]
    if hook:
        tube([tuple(tip), tuple(tip+[0, -bl*.6, br*.2]), tuple(tip+[0, -bl*.95, -bl*.25]), tuple(tip+[0, -bl*.85, -bl*.62])], [br*1.1, br, br*.6, br*.08], bm, 9)
    else:
        rod(tuple(tip+[0, head*.1, 0]), tuple(tip+[0, -bl, -bl*.12]), br, bm, br*.12, 9)
    tl, tw, lift = tail
    e = c-d*L*.42
    for i in range(fan):
        q = (i-(fan-1)/2)
        with at(*e, rot=(0, 0, 90+q*(8+spread))):
            sheet(lambda u, v: (tl*u-body*.4, (v-.5)*tw*math.sin(math.pi*(.25+.6*u)), (-math.sin(a)*.8+lift)*tl*u+abs(q)*-.002), 5, 2, wm, body*.04)
    return n1, e


def fish(L, R, m='scale', fin='leaf', n=16, eye=.02, dorsal=(.2, .6, .2), tail=.25, sweep=.4, pec=.15, anal=.12, tint=None, z=0., mouth=True):
    """Fish facing -Y. R lists (half width, half height, position 0..1, z offset)."""
    a = np.arange(n)*TAU/n
    r = np.array(R, float)
    q = np.linspace(0, 1, 18)
    w, h, o = (np.interp(q, r[:, 2], r[:, i]) for i in (0, 1, 3))
    rings = [np.c_[w[i]*np.cos(a), np.full(n, (q[i]-.5)*L), h[i]*np.sin(a)+o[i]+z] for i in range(18)]
    V = np.array(rings).reshape(-1, 3)
    T = None
    if tint:
        lo, hi = lin(tint[0]), lin(tint[1])
        k = np.clip(.5+.75*np.tile(np.sin(a), 18), 0, 1)[:, None]
        T = lo+(hi-lo)*k
        T = np.vstack([T, T[:n].mean(0), T[-n:].mean(0)])
    loft(rings, m, tint=T, soft=70)
    zz = lambda y, s: float(np.interp(y, q, o)+s*np.interp(y, q, h)*.93)+z
    y0, y1, dh = dorsal
    if dh:
        P = [((y-.5)*L, zz(y, 1)) for y in np.linspace(y0, y1, 6)]
        extr(P+[((y1+.06-.5)*L, zz(y1, 1)+dh*.45), ((y0+(y1-y0)*.45-.5)*L, zz(.5*(y0+y1), 1)+dh), ((y0+.05-.5)*L, zz(y0, 1)+dh*.6)][::1], .012*L, m=fin, plane='yz', b=0)
    if anal:
        extr([((.62-.5)*L, zz(.62, -1)), ((.78-.5)*L, zz(.78, -1)), ((.82-.5)*L, zz(.78, -1)-anal*.8), ((.72-.5)*L, zz(.66, -1)-anal)], .01*L, m=fin, plane='yz', b=0)
    if tail:
        e = L*.5
        zt = float(o[-1])+z
        extr([(e-.05*L, zt-h[-1]*.8), (e-.05*L, zt+h[-1]*.8), (e+tail*sweep*1.6, zt+tail), (e+tail*.95, zt+tail*.75), (e+tail*sweep, zt), (e+tail*.95, zt-tail*.75), (e+tail*sweep*1.6, zt-tail)], .012*L, m=fin, plane='yz', b=0)
    for s in sides():
        if pec:
            i = 5
            leaf(pec*1.6, pec*.8, (s*w[i]*.9, (q[i]-.5)*L, o[i]+z-h[i]*.3), fin, (0, 22, 48 if s > 0 else 132), droop=.2, t=.006*L)
        i = 2
        ball(eye, (s*w[i]*.86, (q[i]-.5)*L, o[i]+z+h[i]*.35), 'gloss#f4f0dc', s=(.5, 1, 1), seg=12, rows=8)
        ball(eye*.62, (s*(w[i]*.86+eye*.25), (q[i]-.5)*L-.0, o[i]+z+h[i]*.35), 'gloss#101010', s=(.6, 1, 1), seg=10, rows=7)


def shop(w=6, d=5, h=3.2, wall='brick', awn=('cloth#c8453a', 'cloth#f2ebdc'), floors=1, trim='white', sign='enamel#2f4f5a', roof='concrete', front='walnut', stripes=8, up=2, base='stone', dx=None):
    """Flat-roofed shopfront facing -Y: glazed ground floor, sign board, striped awning. Returns the roof height."""
    H = h*floors+.35
    box(w+.2, d+.2, .15, m=base)
    box(w, d, H, (0, 0, .15), wall, b=.02)
    y = -d/2
    dx = w*.28 if dx is None else dx
    box(w*.96, .12, 2.75, (0, y-.02, .15), front)
    x0, x1 = -w*.46, dx-.65
    box(x1-x0, .06, 1.75, ((x0+x1)/2, y-.07, .75), 'gloss#35505c')
    for i in range(4):
        box(.06, .1, 1.8, (x0+(x1-x0)*i/3, y-.08, .72), front)
    box(x1-x0, .12, .08, ((x0+x1)/2, y-.08, 2.48), front)
    box(1.0, .07, 2.15, (dx, y-.07, .17), 'gloss#35505c')
    for s in sides():
        box(.09, .1, 2.2, (dx+s*.5, y-.09, .15), trim)
    box(1.09, .1, .1, (dx, y-.09, 2.32), trim)
    box(.03, .06, .5, (dx-.36, y-.14, 1.0), 'brass')
    box(w*.98, .16, .55, (0, y-.06, 2.92), sign)
    box(w*1.0, .2, .06, (0, y-.07, 3.47), trim)
    if awn:
        k = stripes
        for i in range(k):
            x = -w*.47+w*.94*(i+.5)/k
            beam((x, y-.12, 2.9), (x, y-1.1, 2.42), w*.94/k, .025, awn[i % 2])
            box(w*.94/k, .02, .16, (x, y-1.1, 2.26), awn[i % 2])
    for f in range(1, floors):
        for i in range(up):
            window(1.0, 1.4, (-w/2+w*(i+.5)/up, y, .5+f*h+.55), frame=trim)
    for s in sides():
        box(.14, d+.24, .35, (s*(w/2+.05), 0, H), trim)
        box(w, .14, .35, (0, s*(d/2+.05), H), trim)
    box(w-.05, d-.05, .05, (0, 0, H+.13), roof)
    return H+.15


GLYPH = {  # strokes on a 0..4 by 0..6 grid
    'A': '0026 4026 1232', 'B': '00063645340304 033442413000', 'C': '4536160501103041', 'D': '000626442000', 'E': '46060040 0333', 'F': '460600 0333', 'G': '45361605011030414323',
    'H': '0006 4046 0343', 'I': '2026', 'J': '4641301001', 'K': '0006 4603 1440', 'L': '060040', 'M': '0006234640', 'N': '00064046', 'O': '011030414536160501', 'P': '00063645443303',
    'Q': '011030414536160501 2240', 'R': '00063645443303 2340', 'S': '011030414233130405163645', 'T': '0646 2620', 'U': '060110304146', 'V': '062046', 'W': '0610233046', 'X': '0046 0640',
    'Y': '062346 2320', 'Z': '06460040', '0': '011030414536160501', '1': '152620', '2': '05163645420040', '3': '064624334241301001', '4': '30360242', '5': '460603334241301001', '6': '36160501103041423303', '7': '064620', '8': '13040516364544331302011030414233', '9': '10304145361605041343', '.': '2021', '+': '2125 0343', '-': '1333', '!': '2622 2120', '&': '4005 0516252401103042',
}


def text(s, h, at_=(0, 0, 0), m='white', rot=(0, 0, 0), t=None, w=None):
    """Raised lettering facing -Y, centred on x with its foot at at_. h is the capital height."""
    t = t or h*.12
    w = w or h*.15
    k = h/6
    adv = {'.': 2.4, 'I': 2.6, ' ': 3., '1': 4., '!': 2.6, 'M': 6.2, 'W': 6.2}
    total = sum(adv.get(c, 5.6) for c in s)*k
    with at(*at_, rot=rot):
        x = -total/2
        for c in s:
            a = adv.get(c, 5.6)*k
            for n, st in enumerate(GLYPH.get(c, '').split()):
                p = [(int(st[i])*k+x+(a-4*k)/2, int(st[i+1])*k) for i in range(0, len(st)-1, 2)]
                for q, r in zip(p, p[1:]):
                    d = np.subtract(r, q)
                    e = d/max(np.linalg.norm(d), 1e-9)*w*.45
                    beam((q[0]-e[0], 0, q[1]-e[1]), (r[0]+e[0], 0, r[1]+e[1]), w, t, m, (0, -1, 0))
            x += a


def person(H=1.75, sk='#d9a07a', top='#3f6a9a', low='#3a3f4a', shoe='#2a211c', hair='#3a2618', w=1., arms=None, sleeve=None, hs='short', robe=None, belt='leather#3a2618', belly=0., stance=.1,
           head=1., beard=None, eye='gloss#1c1512', m='cloth', nose=True, lean=0., foot=0.):
    """Standing figure facing -Y. arms holds (elbow, hand) for the right (-X) and left (+X) arm, in shares of the height.
    Returns the centre of the head and both hands."""
    h = H/1.75
    s_ = sleeve or top
    A = arms or (((-.17, .01, .62), (-.175, -.05, .47)), ((.17, .01, .62), (.175, -.05, .47)))
    P = [((0, 0, 1.0*h), (0, lean*.5, 1.3*h), .125*w*h, .15*w*h, top), ((0, lean, 1.38*h), (0, lean, 1.46*h), .12*w*h, .055*h, top)]
    if belly:
        P.append(((0, -.05*h, 1.05*h), None, (.17*w*h, belly, .19*h), 0, top))
    if robe:
        P += [((0, 0, 1.0*h), (0, .01, .12*h), .13*w*h, .23*w*h, robe)]
    else:
        P.append(((0, 0, .95*h), None, (.15*w*h, .11*w*h, .1*h), 0, low))
        for s in sides():
            P += [((s*.075*w*h, 0, .9*h), (s*(.08+stance*.4)*h, -.01, .5*h), .082*w*h, .06*w*h, low), ((s*(.08+stance*.4)*h, -.01, .5*h), (s*(.08+stance*.6)*h, .015, .12*h), .06*w*h, .045*w*h, low)]
    hands = []
    for s, (e, q) in zip(sides(), A):
        a = np.array((s*.17*w*h, lean, 1.39*h))
        e, q = np.array(e)*H, np.array(q)*H
        P += [(tuple(a), tuple(e), .06*w*h, .047*w*h, s_), (tuple(e), tuple(q+(e-q)*.18), .046*w*h, .036*w*h, s_)]
        d = (q-e)/np.linalg.norm(q-e)
        c = q+d*.03*h
        ball(.045*h, tuple(c), 'skin'+sk, s=(.8, .95, 1.1), seg=12, rows=9)
        rod(tuple(q-d*.06*h), tuple(c), .028*h, 'skin'+sk, seg=9)
        hands.append(c)
    sdf(P, .022*h, 60, m, cuts=[((0, 0, -3), None, (9, 9, 3.05))] if robe else ())
    for s in sides():
        x = s*(.08+stance*.6)*h if not robe else s*.09*h
        sdf([((x, .03*h, .06*h), (x*1.12, -.11*h, .042*h), .052*h, .043*h, shoe)], .01, 20, 'plastic')
    if belt:
        torus(.142*w*h, .017*h, (0, -(belly*.25), 1.0*h), belt, seg=26, seg2=6)
        box(.05*h, .02*h, .04*h, (0, -.158*w*h-belly*.25, .98*h), 'brass')
    c = np.array((0, lean-.012*h, 1.6*h))
    r = .105*h*head
    sdf([(tuple(c+[0, 0, r*.25]), None, (r*.92, r*1.05, r*1.0), 0, sk), (tuple(c+[0, -r*.18, -r*.45]), None, (r*.68, r*.75, r*.66), 0, sk), (tuple(c-[0, -.01, r*.6]), (0, lean, 1.44*h), .05*h, .055*h, sk)], .02*h, 30, 'skin')
    for s in sides():
        ball(r*.17, tuple(c+[s*r*.36, -r*.88, r*.18]), 'gloss#f4f1ea', s=(1, .5, 1), seg=10, rows=7)
        ball(r*.1, tuple(c+[s*r*.36, -r*.965, r*.18]), eye, s=(1, .5, 1.15), seg=8, rows=6)
        rod(tuple(c+[s*r*.18, -r*1.0, r*.47]), tuple(c+[s*r*.55, -r*.89, r*.47]), r*.055, 'cloth'+(hair or '#4a3a2a'), seg=6)
        ball(r*.24, tuple(c+[s*r*.92, 0, r*.05]), 'skin'+sk, s=(.4, .8, 1.1), seg=9, rows=7)
    if nose:
        ball(r*.17, tuple(c+[0, -r*1.02, -r*.06]), 'skin'+sk, s=(.8, 1, 1.1), seg=9, rows=7)
    rod(tuple(c+[-r*.24, -r*.86, -r*.5]), tuple(c+[r*.24, -r*.86, -r*.5]), r*.04, 'skin#8a3f36', seg=6)
    if hair:
        hm = 'fur'+hair
        ball(r*1.13, tuple(c+[0, r*.15, r*.34]), hm, s=(.95, 1.02, .98), rot=(-22, 0, 0), seg=20, rows=12, lo=2)
        if hs == 'short':
            ball(r*1.03, tuple(c+[0, r*.24, r*.06]), hm, s=(.98, .9, 1.02), seg=18, rows=12)
        if hs in ('long', 'bun', 'pony'):
            ball(r*1.05, tuple(c+[0, r*.32, r*.12]), hm, s=(.98, .85, 1.12), seg=18, rows=12)
        if hs == 'long':
            tube([tuple(c+[0, r*.5, 0]), tuple(c+[0, r*.75, -r*1.2]), tuple(c+[0, r*.95, -r*2.6])], [r*.9, r*.85, r*.3], hm, 12, 4, flat=.5)
        elif hs == 'bun':
            ball(r*.45, tuple(c+[0, r*.75, r*1.05]), hm, seg=14, rows=10)
        elif hs == 'pony':
            tube([tuple(c+[0, r*.9, r*.7]), tuple(c+[0, r*1.7, r*.2]), tuple(c+[0, r*1.6, -r*1.4])], [r*.25, r*.34, r*.05], hm, 9, 4)
        elif hs == 'spiky':
            for i in range(14):
                a, e = i*2.4, .35+.9*(i % 5)/5
                d = np.array([math.cos(a)*math.cos(e), math.sin(a)*math.cos(e), math.sin(e)])
                rod(tuple(c+[0, r*.12, r*.34]+d*r*.7), tuple(c+[0, r*.12, r*.34]+d*r*1.6), r*.3, hm, .002, 6)
    if beard:
        l = beard[1]*r
        tube([tuple(c+[0, -r*.62, -r*.42]), tuple(c+[0, -r*.85, -r*.6-l*.4]), tuple(c+[0, -r*.75, -r*.6-l])], [r*.62, r*.5, r*.06], 'fur'+beard[0], 12, 4, flat=.65)
        for s in sides():
            tube([tuple(c+[0, -r*1.0, -r*.3]), tuple(c+[s*r*.35, -r*.95, -r*.36]), tuple(c+[s*r*.55, -r*.82, -r*.6])], [r*.13, r*.12, r*.03], 'fur'+beard[0], 7)
    return c, hands[0], hands[1]


def hullboat(L, W, D, m='wood', bow=.35, stern=.75, sheer=.25, deck=.8, n=18, inner=None, z=0., dm='oak', keel=.6, wall=.03, gunwale='walnut', tint=None):
    """Open boat hull facing -Y with a floor at a share of its depth. Returns half width at y in -.5..5."""
    t = np.linspace(0, 1, n)
    wf = lambda q: W/2*(np.clip(q/bow, 0, 1)**.62 if q < bow else 1-(1-stern)*((q-bow)/(1-bow))**2)
    top = lambda q: D+sheer*(2*q-1)**2*(1.3 if q < .5 else .7)
    A = np.linspace(0, math.pi, 13)
    def sec(q, o):
        w, tz = max(wf(q)-o, .004), top(q)
        b = o+D*.5*max(0, (1-q/bow))**2 if q < bow else o
        return [(w*math.copysign(abs(math.cos(a))**keel, math.cos(a)), -L/2+L*q+(o*1.5 if q < .5 else -o)*(1-abs(2*q-1) < .12), z+tz-(tz-b)*math.sin(a)**.8) for a in A]
    O = np.array([sec(q, 0) for q in t])
    I = np.array([sec(q, wall) for q in t])
    k = len(A)
    def skin(G, flip, mat):
        F = []
        for i in range(n-1):
            for j in range(k-1):
                a, b, c, d = i*k+j, i*k+j+1, (i+1)*k+j+1, (i+1)*k+j
                F += [(a, b, c), (a, c, d)] if flip else [(a, c, b), (a, d, c)]
        emit(G.reshape(-1, 3), F, mat, grain='y')
    skin(O, True, m)
    skin(I, False, inner or m)
    for i, fl in ((n-1, 1),):
        for G, f in ((O, 1), (I, 0)):
            c = len(G[i])
            V = np.vstack([G[i], G[i].mean(0)])
            emit(V, [(j, c, j+1) if f else (j, j+1, c) for j in range(c-1)]+[(c-1, c, 0) if f else (c-1, 0, c)], m if f else (inner or m))
    for s in (0, k-1):
        tube((O[:, s]+I[:, s])/2, wall*1.05, gunwale, 7, 0)
    beam(tuple((O[-1, 0]+I[-1, 0])/2), tuple((O[-1, -1]+I[-1, -1])/2), wall*2, wall*2, gunwale)
    if deck is not None:
        zf = z+D*deck
        P = [(wf(q)-wall*1.2, -L/2+L*q) for q in np.linspace(.05, .985, 16)]
        fz = max(0., deck)
        P = [(max(.01, x*(1-(1-fz)**2.2 if fz < 1 else 1)), y) for x, y in P]
        extr(P+[(-x, y) for x, y in P[::-1]], wall, (0, 0, zf), dm, 'xy', b=0, grain='y')
    return wf, top


def sail(w0, w1, h, at_=(0, 0, 0), m='canvas#efe6d0', belly=.18, rot=(0, 0, 0), rows=8):
    """Square sail bulging towards -Y, hanging from its top edge down by h."""
    sheet(lambda u, v: ((u-.5)*(w0+(w1-w0)*v), -belly*math.sin(math.pi*u)**.7*math.sin(math.pi*(v*.85+.12)), -h*v), 12, rows, m, .006, at_, rot)


def hextile(top='leaf#6fae3f', side='soil#7a5638', h=.22, lip=.05, R=1.):
    """Flat-topped terrain tile: a hexagon with its corners R from the centre and flat sides at front and back."""
    a = circ(R, 6)
    extr(a, h-lip, m=side, plane='xy', b=.012)
    extr(a*.998, lip+.004, (0, 0, h-lip-.004), top, 'xy', b=.012)
    return h


def track(L, w, h, at_=(0, 0, 0), m='rubber', wheels=5, shoes=30, hub='gunmetal', slope=.18):
    """Crawler track with road wheels, running along Y."""
    x, y, z = at_
    r = h/2
    e = spline([(-L/2+slope*.5, r*.12), (-L/2+r*.9, 0), (L/2-r*.9, 0), (L/2-slope*.5, r*.12), (L/2, r), (L/2-r*.5, h*.96), (0, h), (-L/2+r*.5, h*.96), (-L/2, r)], 4, True)
    with at(x, y, z):
        extr(e, w, m=m, plane='yz')
        q = np.vstack([e, e[:1]])
        l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        for i in range(shoes):
            t = l[-1]*i/shoes
            a, b = (np.array([np.interp(k % l[-1], l, q[:, j]) for j in (0, 1)]) for k in (t, t+.02*L))
            d = b-a
            box(w*1.06, L*.022, h*.07, (0, a[0], a[1]), 'darksteel', (math.degrees(math.atan2(d[1], d[0])), 0, 0), c=True, b=0)
        for i in range(wheels):
            yy = (i-(wheels-1)/2)*(L-1.5*h)/max(1, wheels-1)
            cyl(h*.33, w*1.1, (0, yy, h*.42), hub, axis='x', seg=18)
            cyl(h*.12, w*1.16, (0, yy, h*.42), 'darksteel', axis='x', seg=10)
        for s in sides():
            cyl(h*.3, w*1.1, (0, s*(L/2-r*1.05), r*1.06), hub, axis='x', seg=18)


def cabin(w, d, h, at_=(0, 0, 0), m='paint#e8a820', glass='gloss#22384a', roof=None, lean=0.):
    """Glazed operator cab facing -Y."""
    x, y, z = at_
    with at(x, y, z):
        box(w, d, h*.42, m=m, b=.04)
        box(w*.93, d*.93, h*.56, (0, 0, h*.4), glass, b=.02)
        for a in sides():
            for b in sides():
                box(.07, .07, h*.56, (a*(w/2-.04), b*(d/2-.04), h*.4), m)
        box(w*1.06, d*1.08, .08, (0, 0, h*.95), roof or m, b=.02)


def flower(h, head, stem=.006, leaves=3, at_=(0, 0, 0), bend=.05, lm='leaf#4f8f3a', lsize=.16):
    """Stem with alternating leaves; head(is called with the frame at the tip."""
    with at(*at_):
        tube([(0, 0, 0), (bend*.3, 0, h*.5), (bend, 0, h)], [stem*1.2, stem, stem*.85], lm, 7, 4)
        for i in range(leaves):
            z = h*(.12+.5*i/max(1, leaves))
            leaf(lsize*rand(.8, 1.1), lsize*.28, (bend*.3*z/h, 0, z), lm, (0, -42, i*137+20), droop=.5)
        with at(bend, 0, h, (0, bend*120, 0)):
            head()


def petals(n, L, w, tilt, m, r=0., z=0., start=0., droop=.2, t=0., fold=.2, shape=.6):
    for i in ring(n, r, start):
        leaf(L, w, (0, 0, z), m, (0, -tilt, 0), droop=droop, t=t, fold=fold, shape=shape, n=5)
