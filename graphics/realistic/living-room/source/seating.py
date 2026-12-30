"""Sofas, armchairs, footstools and other upholstered seats."""
from kit import *


def walnut(): return mat('walnut', 'walnut', tint=(.36, .235, .155))
def oak(): return mat('oak', 'oak', gain=1.08)


def back_cushion(w, h, t, m, at, lean=16, **k):
    """Loose cushion standing against a back: built flat, then stood up."""
    a = dict(puff=5, k=.8, hold=.25, ease=.055, folds=1, r=.03, res=.022, piping=m); a.update(k)
    return cushion((w, h, t), m, at, (90-lean, 0, R.uniform(-1.2, 1.2)), **a)


def seat_cushion(w, d, t, m, at, **k):
    a = dict(puff=4, k=.72, hold=.42, ease=.05, folds=1, dent=.018, r=.025, res=.022, piping=m); a.update(k)
    return cushion((w, d, t), m, at, **a)


def throw(m, at, s=.46, rot=(70, 0, 10), piping=None):
    """Scatter cushion: two sewn squares, full in the middle, with pleats running in from the corners and seams."""
    g = np.random.default_rng(R.randrange(9999)); n = 33; t = np.sin(np.linspace(-1, 1, n)*math.pi/2)*.55+np.linspace(-1, 1, n)*.45; U, V = np.meshgrid(t, t, indexing='ij')
    au, av = np.abs(U), np.abs(V); X = U*(1-.075*(1-V**2)*au**5); Y = V*(1-.075*(1-U**2)*av**5); full = ((1-au**2.2)*(1-av**2.2)).clip(0)**.5
    d = np.minimum(1-au, 1-av); along = np.where(au > av, V, U); sides = []; off = g.uniform(0, 1, 2)
    for sg in (1, -1):
        z = full*.092
        for cx in (-1, 1):
            for cy in (-1, 1):                # corner pleats fan out from each point
                r = np.hypot(U-cx, V-cy); a = np.arctan2(V*-cy+1, U*-cx+1); z += .0042*np.exp(-r/.42)*np.clip(r/.10, 0, 1)*np.cos(a*g.uniform(9, 13)+g.uniform(0, 6))
        for k in range(5): z += .0013*np.exp(-d/.10)*np.clip(d/.03, 0, 1)*np.sin(along*g.uniform(12, 34)+g.uniform(0, 6))
        for k in range(4): w = g.uniform(0, 3.14); z += .0022*full*np.sin((U*math.cos(w)+V*math.sin(w))*g.uniform(2, 5)+g.uniform(0, 6))
        P = np.stack([X*s/2, Y*s/2, sg*np.maximum(z, 0)], 2); f = []; uv = []
        for i in range(n-1):
            for j in range(n-1):
                q = [(i, j), (i+1, j), (i+1, j+1), (i, j+1)]; q = q if sg > 0 else q[::-1]; f.append([a*n+b for a, b in q]); uv += [(X[c]*s/2+off[0], Y[c]*s/2+off[1]) for c in q]
        sides.append(mesh('throw', P.reshape(-1, 3), f, uv, m))
    o, back = sides; child(back, o); E = [(i, 0) for i in range(n-1)]+[(n-1, j) for j in range(n-1)]+[(i, n-1) for i in range(n-1, 0, -1)]+[(0, j) for j in range(n-1, 0, -1)]
    child(sweep([(X[c]*s/2, Y[c]*s/2, 0) for c in E], piping or m, .0034, 8, True, 'piping'), o); return put(o, at, rot)


@model('linen-three-seat-sofa', 'Linen three-seat sofa', 'sofa', 'couch', 'seat', 'linen', 'modern')
def _():
    c = mat('oat-linen', 'linen', tint=(.70, .66, .59)); w = oak(); W, D = 2.24, .95
    pad((W-.03, D-.08, .17), c, (0, 0, .235))
    for s in (-1, 1): pad((.18, D, .47), c, (s*(W/2-.09), 0, .385), r=.045, piping=c)
    pad((W-.37, .2, .56), c, (0, D/2-.11, .52), (-6, 0, 0), r=.05)
    n = 3; sw = (W-.375)/n
    for i in range(n):
        x = (i-1)*sw; seat_cushion(sw-.004, .71, .16, c, (x, -.105, .405)); back_cushion(sw-.01, .47, .17, c, (x+R.uniform(-.004, .004), .175, .695))
    throw(mat('rust-throw', 'basket', tint=(.52, .30, .21)), (-.70, -.115, .665), rot=(66, 0, 10)); throw(mat('stripe-throw', 'herringbone', tint=(.45, .47, .47)), (.74, -.12, .66), .42, (64, 0, -11))
    for x in (-1, 1):
        for y in (-1, 1): taper(w, x*(W/2-.13), y*(D/2-.12), .155, .014, .024, 9)


def tufted_shell(m, but, W, D, H, z0, seat_y, thick, roll, pu, pv, wing=None):
    """Buttoned U-shaped back and arms with a rolled top, as one padded sheet."""
    rc = .23; hx, hy = W/2-thick, D/2-thick; y0 = -D/2+.03
    pts = [(-hx, y0)]+[(-hx, t) for t in np.linspace(y0, hy-rc, 14)[1:]]+[(-hx+rc-rc*math.cos(a), hy-rc+rc*math.sin(a)) for a in np.linspace(0, math.pi/2, 9)[1:]]
    pts += [(-p[0], p[1]) for p in reversed(pts)]
    P = np.array(pts); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); L = s[-1]; nu = int(L/.02); q = np.linspace(0, L, nu)
    X = np.interp(q, s, P[:, 0]); Y = np.interp(q, s, P[:, 1]); tx, ty = np.gradient(X), np.gradient(Y); l = np.hypot(tx, ty); ox, oy = -ty/l, tx/l     # outward
    top = H-roll; prof = [(0, z) for z in np.linspace(z0, top, 16)]+[(roll*.9-roll*.9*math.cos(a)-0*a, top+roll*math.sin(a)) for a in np.linspace(0, math.pi*1.28, 18)[1:]]
    ex, ez = prof[-1]; prof += [(p.x, p.y) for p in smooth_path([(ex, ez, 0), (thick*.80, ez-.035, 0), (thick*.86, ez-.10, 0), (thick*.88, .30, 0), (thick*.88, .13, 0)], 5)[1:]]
    prof = np.array(prof); pl = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]); vv = np.arange(0, pl[-1], .018); O = np.interp(vv, pl, prof[:, 0]); Z = np.interp(vv, pl, prof[:, 1])
    G = np.zeros((nu, len(vv), 3)); G[..., 0] = X[:, None]+ox[:, None]*O; G[..., 1] = Y[:, None]+oy[:, None]*O; G[..., 2] = Z
    skip = .30-z0; zr = top-.30; pu = L/round(L/pu); uu, vg = np.meshgrid(q, vv, indexing='ij'); v1 = vg-skip; tl = pv*round((zr+roll*1.1)/pv*2)/2
    D_ = tuft(uu, v1, pu, pv, .029); fade = np.clip((tl+.02-v1)/.03, 0, 1)*np.clip(v1/.02+1, 0, 1); ends_ = np.clip(np.minimum(q, L-q)/.03, 0, 1)[:, None]
    pleat = .02*np.abs(np.sin(math.pi*uu/pu))**.4*np.clip(1-(v1-tl)/.10, 0, 1)*(v1 > 0)+.006
    disp = (D_*fade+pleat*(1-fade)*(vg < pl[-1]*.72)+0)*ends_
    G2, N = push(G, disp, flip=True)
    c = np.array([X.mean(), Y.mean()]); inward = (N[nu//2, 4] @ np.array([0, -1, 0])) > 0
    if not inward: G2, N = push(G, disp)
    surf(G2, m, 'shell', flip=inward)
    sg = 1
    for i in range(int(2*L/pu)+1):
        for j in range(int(2*tl/pv)+1):
            if (i+j) % 2 or not i*pu/2 > .03 or not i*pu/2 < L-.03: continue
            v_ = j*pv/2
            if v_ < .02 or v_ > tl+.001: continue
            a, b = min(nu-1, round(i*pu/2/L*(nu-1))), min(len(vv)-1, round((v_+skip)/.018)); p, n = G2[a, b], Vector(N[a, b])
            o = lathe([(0, 0), (.013, 0), (.0145, .004), (.011, .009), (0, .0115)], but, n=14, name='button'); o.rot = facing(n); o.location = Vector(p)+n*.0015
    # closed front ends of the arms, edged with nails
    for e in (0, -1):
        loop = G2[e]; f = [list(range(len(loop)))]; f = [f[0][::-1]] if e == 0 else f
        cen = [(p[0], p[1]-.004, p[2]) for p in loop]; k = mesh('arm-front', cen, f, [(p[0], p[2]) for p in (cen if e else cen[::-1])], m)
        if k.normal()[1] > 0: k.flip()
        sweep([(p[0], p[1]-.003, p[2]) for p in loop], m, .0055, 8, name='piping')
    return G2


def chesterfield(W, n, leather):
    w = mat('dark-oak', 'mahogany'); D, H = .93, .74
    tufted_shell(leather, leather, W, D, H, .112, 0, .17, .085, .19, .17)
    pad((W-.10, D-.38, .20), leather, (0, -.15, .215), r=.02); sw = (W-.36)/n
    for i in range(n): seat_cushion(sw-.003, .66, .15, leather, ((i-(n-1)/2)*sw, -.12, .39), dent=.02)
    block((W-.10, .03, .05), leather, (0, -D/2+.05, .125), r=.012)
    for x in (-1, 1):
        for y in (-1, 1): lathe([(0, 0), (.02, 0), (.022, .004), (.022, .016), (.034, .03), (.040, .052), (.034, .074), (.024, .084), (.034, .092), (.034, .12), (0, .12)], w, (x*(W/2-(.12 if y < 0 else .20)), y*(D/2-.11) if y < 0 else .205, 0), n=28)


@model('leather-chesterfield-sofa', 'Buttoned leather chesterfield sofa', 'sofa', 'couch', 'chesterfield', 'leather', 'classic')
def _(): chesterfield(2.12, 3, mat('oxblood-leather', 'leather', tint=(.33, .13, .09)))


@model('chesterfield-armchair', 'Buttoned chesterfield armchair', 'armchair', 'chair', 'chesterfield', 'leather', 'classic')
def _(): chesterfield(1.06, 1, mat('tan-leather', 'leather', tint=(.50, .30, .17)))


@model('velvet-loveseat', 'Channelled velvet loveseat', 'sofa', 'loveseat', 'velvet', 'art deco')
def _():
    v = mat('green-velvet', 'velvet', tint=(.10, .25, .20)); W, D = 1.56, .86
    n = 15; rc = .34; hx, hy = W/2-.09, D/2-.09; path = [(-hx, -D/2+.1)]+[(-hx, t) for t in np.linspace(-D/2+.1, hy-rc, 6)[1:]]+[(-hx+rc-rc*math.cos(a), hy-rc+rc*math.sin(a)) for a in np.linspace(0, math.pi/2, 9)[1:]]
    path += [(-p[0], p[1]) for p in reversed(path)]; P = np.array(path); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); L = s[-1]; q = np.linspace(0, L, n*12+1)
    X, Y = np.interp(q, s, P[:, 0]), np.interp(q, s, P[:, 1]); tx, ty = np.gradient(X), np.gradient(Y); l = np.hypot(tx, ty); ox, oy = -ty/l, tx/l
    ch = np.abs(np.sin(math.pi*q/L*n))**.55; H = .60+.17*np.clip(np.sin(math.pi*q/L), 0, 1)**.8; A = np.linspace(0, math.pi, 13)
    G = []
    for i in range(len(q)):
        row = [(.0-.028*ch[i], z) for z in np.linspace(.15, H[i]-.055, 13)]+[(.055-(.055+.028*ch[i])*math.cos(a), H[i]-.055+(.040+.018*ch[i])*math.sin(a)) for a in A[1:]]+[(.11+.004*ch[i], z) for z in np.linspace(H[i]-.055, .15, 9)[1:]]
        G.append([(X[i]+ox[i]*o, Y[i]+oy[i]*o, z) for o, z in row])
    G = np.array(G); o = surf(G, v, 'shell')
    for e in (0, -1):
        lp = G[e]; k = mesh('end', lp, [list(range(len(lp)))], [(p[0], p[2]) for p in lp], v)
        if k.normal()[1] > 0: k.flip()
        sweep(lp, v, .006, 8, name='piping')
    out = [(X[i]+ox[i]*-.0, Y[i]+oy[i]*-.0) for i in range(0, len(q), 6)]
    pad((W-.24, D-.12, .16), v, (0, -.0, .225), r=.03)
    seat_cushion(W-.24, .66, .15, v, (0, -.09, .375), piping=v, shape=lambda p: (p.x*(1-.18*max(0, p.y/.33)**3), p.y, p.z), dent=.012, ease=.02)
    b = brass()
    for x in (-1, 1):
        for y in (-1, 1): taper(b, x*(W/2-.17), y*(D/2-.15), .15, .008, .015, 6)
    throw(mat('gold-throw', 'velvet', tint=(.66, .46, .20)), (.40, -.02, .60), .40, (66, 0, -20))


@model('corner-sectional-sofa', 'Corner sectional sofa with chaise', 'sofa', 'sectional', 'chaise', 'corner', 'modern')
def _():
    c = mat('grey-weave', 'basket', tint=(.44, .45, .455)); W, D, C = 2.76, .96, 1.62; b = black()
    pad((W-.02, D-.06, .17), c, (0, 0, .22), res=.05); pad((.94, C-D+.06, .17), c, (W/2-.48, -D/2-(C-D)/2, .22), res=.05)
    pad((.2, D, .43), c, (-W/2+.1, 0, .345), r=.04, res=.04, piping=c); pad((W-.2, .2, .56), c, (.1, D/2-.1, .50), (-5, 0, 0), r=.045, res=.05)
    sw = (W-.22-.94)/2
    for i in range(2): seat_cushion(sw-.005, .74, .17, c, (-W/2+.2+sw*(i+.5), -.10, .395), res=.03, dent=.018)
    seat_cushion(.93, C-.23, .17, c, (W/2-.475, -.10-(C-D)/2, .395), res=.034, dent=.014)
    for i in range(3): back_cushion([sw, sw, .92][i]-.012, .50, .19, c, ([-W/2+.2+sw*.5, -W/2+.2+sw*1.5, W/2-.475][i], .165, .695), res=.03, k=.85)
    throw(mat('mustard-throw', 'felt', tint=(.72, .50, .18)), (-.92, -.125, .665), .45, (64, 0, 9)); throw(mat('cream-throw', 'boucle', tint=(.86, .82, .74)), (1.0, -.135, .665), .48, (64, 0, -7))
    for x, y in ((-W/2+.1, -D/2+.1), (-W/2+.1, D/2-.1), (W/2-.1, D/2-.1), (W/2-.1, -D/2-(C-D)+.1), (W/2-.86, -D/2-(C-D)+.1), (0, D/2-.1), (0, -D/2+.1)): block((.05, .05, .14), b, (x, y, .07), r=.003)


@model('track-arm-armchair', 'Track-arm armchair', 'armchair', 'chair', 'wool', 'modern')
def _():
    c = mat('navy-wool', 'herringbone', tint=(.18, .23, .31)); W, D = .86, .88
    pad((W-.03, D-.08, .16), c, (0, 0, .25)); [pad((.13, D, .45), c, (s*(W/2-.065), 0, .40), r=.03, piping=c) for s in (-1, 1)]
    pad((W-.27, .17, .60), c, (0, D/2-.1, .56), (-8, 0, 0), r=.04); seat_cushion(W-.272, .68, .15, c, (0, -.09, .41), dent=.02); back_cushion(W-.28, .46, .16, c, (0, .185, .69), 18)
    for x in (-1, 1):
        for y in (-1, 1): taper(walnut(), x*(W/2-.1), y*(D/2-.1), .17, .012, .021, 8)


@model('wingback-armchair', 'Wingback armchair', 'armchair', 'chair', 'wingback', 'fireside', 'classic')
def _():
    c = mat('sage-weave', 'basket', tint=(.45, .50, .42)); w = mat('mahogany', 'mahogany', gain=1.15); W, D = .78, .84
    pad((W-.05, D-.14, .15), c, (0, -.03, .30), r=.02)
    bk = lambda p: (p.x*(1+.10*(p.y/.4)), p.y+(.045*math.cos(p.x/.3*1.5) if p.y > .2 else 0), p.z-.03*math.cos(p.x/.3)*(1 if p.z > 0 else -.2))
    cushion((W-.16, .80, .13), c, (0, D/2-.14, .76), (80, 0, 0), puff=2, k=.5, hold=.7, r=.035, res=.025, piping=c, shape=bk)
    for s in (-1, 1):
        sh = lambda p, s=s: (p.x*(1-.55*max(0, -(p.y)/.27)*max(0, (p.x*s)/.2)) if False else p.x, p.y, p.z)
        # wing: a thick padded board, narrow at the arm and full at the top
        def wing(p):
            t = p.y/.52+.5; wd = .55+.45*math.sin(min(1, t*1.25)*math.pi*.62); return (p.x*wd+(1-wd)*.13, p.y*(1-.05*(p.x < 0)), p.z)
        cushion((.27, .50, .075), c, (s*(W/2-.062), .185, .875), (90, 0, 90), puff=1.5, k=.4, hold=.8, r=.028, res=.022, piping=c, shape=lambda p, s=s: (lambda q: (q[0], q[1], q[2]+(-.05*max(0, -(q[0])/.13))*1))(wing(p)))
        pad((.095, .60, .30), c, (s*(W/2-.05), -.085, .455), r=.03); o = cushion((.125, .63, .11), c, (s*(W/2-.05), -.09, .625), (-3, 0, 0), puff=1.5, k=.5, hold=.5, r=.052, res=.02)
    seat_cushion(W-.21, .62, .14, c, (0, -.10, .44), dent=.012)
    for x in (-1, 1):
        sweep(smooth_path([(x*(W/2-.08), -D/2+.08, .24), (x*(W/2-.055), -D/2+.045, .17), (x*(W/2-.07), -D/2+.055, .08), (x*(W/2-.06), -D/2+.02, .015), (x*(W/2-.055), -D/2+.0, .012)], 8), w, lambda t: .030-.018*min(1, t*1.25)+.008*max(0, t-.8)*5, 16, name='cabriole')
        sweep(smooth_path([(x*(W/2-.1), D/2-.14, .25), (x*(W/2-.1), D/2-.10, .12), (x*(W/2-.1), D/2-.04, 0)]), w, lambda t: .023-.008*t, 4, name='leg')


@model('wood-frame-lounge-chair', 'Mid-century wood-frame lounge chair', 'armchair', 'lounge chair', 'mid-century', 'walnut')
def _():
    w = walnut(); c = mat('ochre-wool', 'felt', tint=(.68, .47, .20)); W, D = .70, .76
    for s in (-1, 1):
        x = s*(W/2-.02)
        sweep([(x, -.30+.0*t, t) if False else (x+s*.0, -.31+.05*t/.55, t) for t in np.linspace(0, .54, 7)], w, lambda t: .0115+.009*math.sin(math.pi*(.15+.75*t)), 18, name='front-leg')
        sweep([(x, .37-.17*t/.53, t) for t in np.linspace(0, .53, 7)], w, lambda t: .0115+.009*math.sin(math.pi*(.15+.75*t)), 18, name='back-leg')
        a = [(-.40, .030), (-.36, .036), (-.2, .034), (0, .026), (.2, .020), (.30, .014)]
        ol = [(x+r, y) for y, r in a]+[(x-r, y) for y, r in reversed(a)]; o = slab(ol, 0, .024, w, .008, 'arm'); put(o, (0, 0, .545), (-3, 0, 0))
        block((.022, .56, .05), w, (x-s*.012, -.0, .32), (-6, 0, 0), r=.006)
        sweep([(s*.27, .19+.34*t, .27+.60*t) for t in np.linspace(0, 1, 6)], w, lambda t: .013+.004*math.sin(math.pi*t), 14, name='back-post')
    for z, t in ((.37, .15), (.52, .40), (.66, .64), (.86, .985)): block((.56, .016, .055), w, (0, .19+.34*t+.0, z), (-29, 0, 0), r=.006)
    block((W-.06, .024, .055), w, (0, -.27, .345), r=.007); block((W-.06, .024, .05), w, (0, .225, .29), r=.007)
    cushion((.56, .58, .115), c, (0, -.015, .405), (-7, 0, 0), puff=3, k=.6, hold=.5, ease=.02, r=.02, res=.022, piping=c, dent=.012)
    cushion((.56, .58, .105), c, (0, .245, .70), (61, 0, 0), puff=3, k=.6, hold=.5, ease=.02, r=.02, res=.022, piping=c)


@model('leather-club-chair', 'Worn leather club chair', 'armchair', 'chair', 'club', 'leather', 'vintage')
def _():
    l = mat('worn-leather', 'leather', tint=(.44, .27, .16)); W, D = .88, .86; g = brass()
    pad((W-.16, D-.12, .20), l, (0, -.02, .20), r=.03, ease=.012); seat_cushion(W-.38, .62, .17, l, (0, -.10, .375), dent=.03, ease=.06, stitch=mat('thread', color=(.62, .48, .33), rough=.8))
    for s in (-1, 1): cushion((.20, D-.02, .50), l, (s*(W/2-.10), -.01, .335), puff=1.5, k=.4, hold=.5, ease=.02, r=.095, res=.026, dent=.012)
    cushion((W-.02, .22, .74), l, (0, D/2-.12, .455), (-7, 0, 0), puff=1.5, k=.4, hold=.5, ease=.02, r=.10, res=.03)
    back_cushion(W-.39, .42, .16, l, (0, .18, .63), 17, ease=.06, stitch=mat('thread'))
    for s in (-1, 1):
        for y in (-1, 1): lathe([(0, 0), (.022, 0), (.028, .01), (.034, .06), (.03, .11), (0, .11)], mat('dark-wood', 'mahogany'), (s*(W/2-.12), y*(D/2-.12), 0), n=24)


@model('boucle-swivel-chair', 'Bouclé barrel swivel chair', 'armchair', 'chair', 'swivel', 'boucle', 'modern')
def _():
    c = mat('cream-boucle', 'boucle', tint=(.86, .83, .77), tile=.30); n = 72; Q = np.radians(np.linspace(-42, 222, n)); G = []; ro = .40
    for i, a in enumerate(Q):
        t = i/(n-1); e = min(1, min(t, 1-t)*7)**.5; H = .47+.25*math.sin(math.pi*t)**1.2; th = .115*(.45+.55*e); row = []
        for b in np.linspace(0, 2*math.pi, 30, endpoint=False):
            cx, cz = math.cos(b), math.sin(b); r = ro-.06+th/2*math.copysign(abs(cx)**.75, cx)+.018*math.sin(b*.5); z = .10+(H-.10)*(.5+.5*math.copysign(abs(cz)**.35, cz)); row.append((r*math.cos(a)*1.02, r*math.sin(a)*-1*-1, z))
        G.append(row)
    G = np.array(G); G = np.concatenate([G[:1]*.0+G[:1].mean(1, keepdims=True), G[:1]*.55+G[:1].mean(1, keepdims=True)*.45, G, G[-1:]*.55+G[-1:].mean(1, keepdims=True)*.45, G[-1:]*.0+G[-1:].mean(1, keepdims=True)])
    G[[0, 1, -2, -1], :, 1] -= np.array([.028, .02, .02, .028])[:, None]; G += np.random.default_rng(1).normal(0, .0008, G.shape)
    surf(G, c, 'barrel', closed_v=True)
    rd = lambda s: (lambda p: (p.x*math.sqrt(max(0, 1-(p.y/s)**2/2)), p.y*math.sqrt(max(0, 1-(p.x/s)**2/2)), p.z))
    cushion((.66, .70, .19), c, (0, -.03, .195), puff=1, k=.4, hold=.6, r=.05, res=.03, shape=rd(.36)); cushion((.62, .68, .15), c, (0, -.05, .365), puff=4, k=.6, hold=.4, ease=.02, r=.04, res=.024, shape=rd(.345), dent=.012)
    throw(c, (0, .17, .56), .42, (68, 0, 0)); lathe([(0, 0), (.27, 0), (.275, .004), (.275, .02), (.268, .026), (.06, .03), (.06, .105), (0, .105)], black(), n=64)


@model('leather-recliner', 'Leather recliner with lever', 'armchair', 'recliner', 'leather')
def _():
    l = mat('charcoal-leather', 'leather', tint=(.17, .165, .165)); W, D = .92, .92
    pad((W-.34, D-.16, .22), l, (0, 0, .20), r=.03)
    for s in (-1, 1): cushion((.20, D-.04, .40), l, (s*(W/2-.10), 0, .29), puff=1, k=.4, hold=.6, ease=.012, r=.04, res=.03); cushion((.23, D-.10, .12), l, (s*(W/2-.105), -.02, .535), puff=3, k=.6, hold=.3, ease=.03, r=.05, res=.024, dent=.01)
    seat_cushion(W-.40, .66, .18, l, (0, -.13, .40), dent=.02, ease=.04)
    for z, h, t in ((.60, .27, .17), (.80, .25, .18), (1.0, .24, .19)): cushion((W-.36, h, t), l, (0, .20+(z-.6)*.30, z), (73, 0, 0), puff=5, k=.7, hold=.35, ease=.04, r=.045, res=.024)
    pad((W-.38, .10, .82), l, (0, .37, .66), (-16, 0, 0), r=.04)
    join('footrest', new(lambda: cushion((W-.40, .30, .10), l, (0, -D/2-.005, .235), (90, 0, 0), puff=3, k=.6, hold=.4, ease=.03, r=.03, res=.024)), (0, -D/2+.05, .38))
    def lever(): sweep(smooth_path([(W/2, -.10, .30), (W/2+.032, -.10, .30), (W/2+.042, -.15, .32), (W/2+.042, -.25, .345)]), steel(), .007, 10); block((.018, .09, .022), mat('walnut', 'walnut', tint=(.36, .235, .155)), (W/2+.042, -.27, .35), (-14, 0, 0), r=.007)
    join('lever', new(lever), (W/2, -.10, .30))
    for x in (-1, 1):
        for y in (-1, 1): lathe([(0, 0), (.025, 0), (.028, .01), (.028, .1), (0, .1)], black(), (x*(W/2-.1), y*(D/2-.12), 0))


@model('round-pouf', 'Knitted round pouf', 'footstool', 'pouf', 'ottoman', 'knit')
def _():
    m = mat('knit', 'yarn', tint=(.66, .61, .54)); r0, h, k = .27, .36, 48; ribs = k
    for i in range(ribs):
        a = 2*math.pi*i/ribs; P = []
        for t in np.linspace(.03, .97, 64):
            b = (t-.5)*math.pi; rr = r0*math.copysign(abs(math.cos(b))**.62, 1)*(1+.012*math.sin(t*math.pi*18+(i % 2)*math.pi)); q = a+.026*math.sin(t*math.pi*18+(i % 2)*math.pi); P.append((rr*math.cos(q), rr*math.sin(q), h/2+h/2*math.copysign(abs(math.sin(b))**.75, b)))
        sweep(P, m, lambda t: .0215*min(1, .30+2.2*math.sin(math.pi*t)), 6, name='cord')
    lathe([(0, .008), (.12, .006), (.2, .03), (.248, .1), (.258, .18), (.248, .26), (.2, .33), (.12, .354), (0, .354)], m, n=40); lathe([(0, 0), (.022, 0), (.025, .006), (.016, .012), (0, .013)], m, (0, 0, h-.008), n=20)


@model('buttoned-ottoman', 'Buttoned storage ottoman', 'footstool', 'ottoman', 'storage', 'bench')
def _():
    v = mat('blue-velvet', 'velvet', tint=(.16, .24, .33)); W, D = 1.10, .52
    pad((W, D, .28), v, (0, 0, .23), r=.018)
    def lid():
        nx, ny = 90, 44; x, y = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(-1, 1, ny), indexing='ij'); X, Y = x*(W/2+.004), y*(D/2+.004)
        e = np.clip(1-np.abs(x)**14, 0, 1)*np.clip(1-np.abs(y)**8, 0, 1); T = tuft(X+W/2, Y+D/2+.0, .22, .26, .028)*np.clip((1-np.abs(y))*8, 0, 1)*np.clip((1-np.abs(x))*16, 0, 1)
        surf(np.stack([X, Y, .405+.055*e**.5+T], 2), v, 'tufted-top'); pad((W+.008, D+.008, .055), v, (0, 0, .385), r=.012, piping=v)
        for i in range(1, 10):
            for j in range(1, 4):
                if (i+j) % 2 == 0: put(lathe([(0, 0), (.011, 0), (.009, .006), (0, .008)], v, n=12), (-W/2+i*.11, -D/2+j*.13, .4465))
    join('lid', new(lid), (0, D/2, .36))
    for x in (-1, 1):
        for y in (-1, 1): taper(walnut(), x*(W/2-.08), y*(D/2-.08), .10, .014, .022, 5)


@model('chaise-longue', 'Rolled-end chaise longue', 'chaise', 'daybed', 'sofa', 'velvet', 'classic')
def _():
    v = mat('plum-velvet', 'velvet', tint=(.30, .13, .19)); w = mat('mahogany', 'mahogany', gain=1.15); W, D = 1.72, .68
    pad((W-.10, D-.04, .15), v, (-.02, 0, .285), r=.03); cushion((W-.20, D-.02, .13), v, (-.05, 0, .415), puff=3, k=.55, hold=.45, ease=.02, r=.03, res=.03, piping=v, dent=.012)
    P = [(.56, .36), (.60, .46), (.66, .58), (.72, .70), (.79, .80), (.86, .835), (.915, .80), (.915, .735), (.87, .70), (.83, .66), (.79, .55), (.765, .42), (.76, .25)]
    c = [(p.x, p.y) for p in smooth_path([(a, b, 0) for a, b in P], 4)]; yy = np.linspace(-1, 1, 31); G = np.array([[(x+0, y*(D/2-.01), z) for y in yy] for x, z in c])
    ch = np.abs(np.sin(math.pi*(yy+1)*3.5))**.5*.016*np.clip((1-np.abs(yy))*12, 0, 1); G, _ = push(G, np.repeat(ch[None], len(c), 0), flip=True); surf(G, v, 'scroll')
    for s in (0, -1):
        lp = G[:, s]; k = mesh('scroll-side', lp, [list(range(len(lp)))], [(p[0], p[2]) for p in lp], v); sg = -1 if s == 0 else 1
        if k.normal()[1]*sg < 0: k.flip()
        sweep(lp, v, .006, 8, name='piping')
    L = D/2-.05; pr = [(0, -L+.012), (.012, -L+.010), (.050, -L-.004), (.082, -L+.004), (.092, -L+.016), (.097, -L+.06), (.099, 0), (.097, L-.06), (.092, L-.016), (.082, L-.004), (.050, L+.004), (.012, L-.010), (0, L-.012)]; b = lathe(pr, v, (.50, 0, .578), (90, 0, 0), 48, 'bolster')
    for s in (-1, 1): sweep([(.50+.0925*math.cos(t), s*(L-.013), .578+.0925*math.sin(t)) for t in np.linspace(0, 2*math.pi, 48, endpoint=False)], v, .0042, 8, closed=True, name='piping'); lathe([(0, 0), (.014, 0), (.0135, .005), (.007, .009), (0, .010)], v, (.50, s*(L-.013), .578), (-90*s, 0, 0), 20, 'button')
    for x in (-W/2+.12, W/2-.18):
        for y in (-1, 1): lathe([(0, 0), (.012, 0), (.014, .02), (.022, .10), (.028, .14), (.018, .15), (.030, .165), (.030, .22), (0, .22)], w, (x, y*(D/2-.09), 0), n=24)
