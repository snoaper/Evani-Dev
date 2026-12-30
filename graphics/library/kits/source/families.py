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
    sdf(P, k*H, res, m)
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
        ball(eye, tuple(n1+[s*hr*.8, -hr*.62, hr*.32]), 'gloss#15100d', seg=10, rows=8)
        tip = n1+[0, -hl-sr*.72, -hl*.32+sr*.3]
        ball(sr*.18, tuple(tip+[s*sr*.35, 0, 0]), 'gloss'+nose, seg=8, rows=6)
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
