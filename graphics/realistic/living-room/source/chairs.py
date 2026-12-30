"""Dining chairs, stools and benches."""
from kit import *
from seating import oak, walnut


def oval(a, b, k=.6, n=24): return [(a*math.copysign(abs(math.cos(t))**k, math.cos(t)), b*math.copysign(abs(math.sin(t))**k, math.sin(t))) for t in np.linspace(0, 2*math.pi, n, endpoint=False)]


def trap(back=.88): return lambda p: (p.x*(1-(1-back)*(p.y/.42+.5)), p.y, p.z)


@model('oak-dining-chair', 'Oak dining chair with leather seat', 'dining', 'chair', 'oak', 'leather', 'scandinavian')
def _():
    w = oak(); l = mat('tan-leather', 'leather', tint=(.52, .33, .20))
    for s in (-1, 1):
        sweep(smooth_path([(s*.215, -.205, 0), (s*.214, -.203, .22), (s*.212, -.20, .435)]), w, lambda t: .0125+.0065*t, 18, name='front-leg')
        sweep(smooth_path([(s*.19, .265, 0), (s*.193, .22, .24), (s*.196, .20, .44), (s*.200, .225, .62), (s*.205, .275, .775)]), w, lambda t: .012+.0075*math.sin(math.pi*min(1, .1+t*.95)), 18, name='back-leg')
        block((.020, .385, .048), w, (s*.203, 0, .40), (0, 0, s*2), r=.006); sweep([(s*.208, -.19, .20), (s*.193, .22, .22)], w, .008, 12)
    block((.40, .020, .048), w, (0, -.20, .40), r=.006); block((.375, .020, .048), w, (0, .198, .40), r=.006)
    sweep(smooth_path([(-.232, .238, .755), (-.12, .292, .765), (0, .308, .768), (.12, .292, .765), (.232, .238, .755)], 9), w, name='top-rail', sec=oval(.047, .0115))
    cushion((.445, .43, .042), l, (0, -.005, .442), puff=3, k=.7, hold=.7, ease=.01, r=.016, res=.018, shape=trap(.92), dent=.004)


@model('ladder-back-rush-chair', 'Ladder-back chair with woven rush seat', 'dining', 'chair', 'rush', 'farmhouse', 'rustic')
def _():
    w = mat('ash', 'ash', tint=(.50, .36, .23)); r = mat('rush', 'straw', tint=(.66, .53, .33))
    for s in (-1, 1):
        lathe([(0, 0), (.012, 0), (.015, .02), (.017, .10), (.0125, .12), (.018, .135), (.018, .30), (.0125, .315), (.018, .33), (.018, .455), (.013, .47), (.008, .476), (0, .477)], w, (s*.225, -.19, 0), n=20)
        o = lathe([(0, 0), (.012, 0), (.016, .02), (.018, .45), (.016, .90), (.010, .925), (.015, .945), (.013, .965), (.005, .982), (0, .984)], w, (s*.18, .19, 0), (-5, 0, 0), n=20)
        for z in (.15, .28): sweep([(s*.225, -.19, z), (s*.182, .19+math.tan(.087)*z, z)], w, lambda t: .007+.005*math.sin(math.pi*t), 12)
    for z in (.18, .31): sweep([(-.225, -.19, z), (.225, -.19, z)], w, lambda t: .007+.005*math.sin(math.pi*t), 12)
    sweep([(-.18, .213, .22), (.18, .213, .22)], w, .009, 12)
    for z, h in ((.56, .060), (.695, .066), (.83, .075)):
        y = .19+math.tan(.087)*z; N = 16; G = []
        for x in np.linspace(-1, 1, N): G.append([(x*.176, y+.030*(1-x*x)+dy, z+dz*(1 if dz < 0 else 1+.35*(1-x*x))) for dy, dz in ((-.005, -h/2), (-.006, 0), (-.005, h/2), (0, h/2+.004), (.005, h/2), (.006, 0), (.005, -h/2), (0, -h/2-.003))])
        surf(G, w, 'slat', closed_v=True, across=True)
    # rush: four wedges of cord meeting on the diagonals
    A, B, C, D = [np.array(p) for p in ((-.225, -.19, .43), (.225, -.19, .43), (.18, .205, .43), (-.18, .205, .43))]; M = np.array((0, 0, .437)); n = 27
    for p, q in ((A, B), (B, C), (C, D), (D, A)):
        for i in range(n):
            t = (i+.5)/n*.985; a, b = p+(M-p)*t, q+(M-q)*t; z = .012*(1-t)+R.uniform(-.0008, .0008); k = max(3, int(7*(1-t))+2)
            sweep([(*(a+(b-a)*u)[:2], .438+z*1-.003*math.sin(math.pi*u)*(1-t)) for u in np.linspace(0, 1, k)], r, .0044, 6, name='cord', cap=False)
    slab([(-.215, -.18), (.215, -.18), (.17, .195), (-.17, .195)], .418, .438, r, .008)
    for p, q in ((A, B), (B, C), (C, D), (D, A)): sweep([p, q], r, .0155, 12, name='edge')


@model('windsor-chair', 'Hoop-back Windsor chair', 'dining', 'chair', 'windsor', 'spindle', 'country')
def _():
    w = mat('elm', 'walnut', tint=(.42, .27, .16)); n = 40; m_ = 26; G = []
    shape = lambda a: (.225*math.copysign(abs(math.cos(a))**.72, math.cos(a))*(1-.09*math.sin(a)), .205*math.copysign(abs(math.sin(a))**.85, math.sin(a)))
    top = []
    for k in np.linspace(0, 1, 15): top.append([(shape(a)[0]*k, shape(a)[1]*k, .455-.020*math.exp(-(((abs(shape(a)[0]*k)-.095)/.075)**2+((shape(a)[1]*k+.0)/.13)**2))) for a in np.linspace(0, 2*math.pi, 64, endpoint=False)])
    for d, z in ((1.012, .447), (1.0, .432), (.95, .421), (.5, .418), (0, .418)): top.append([(shape(a)[0]*d, shape(a)[1]*d, z) for a in np.linspace(0, 2*math.pi, 64, endpoint=False)])
    surf(top, w, 'saddle-seat', closed_v=True, planar=True)
    leg = [(0, 0), (.0115, 0), (.013, .01), (.018, .13), (.012, .15), (.019, .165), (.020, .20), (.012, .222), (.015, .24), (.021, .33), (.014, .425), (0, .43)]
    F = {}
    for x in (-1, 1):
        for y in (-1, 1):
            tilt = 11; o = put(lathe(leg, w, n=20), (x*.215, y*.20, 0), (y*9, -x*9, 0)); F[x, y] = lambda z, x=x, y=y: (x*(.215-.158*z), y*(.20-.158*z), z)
        sweep([F[x, -1](.19), F[x, 1](.19)], w, lambda t: .008+.007*math.sin(math.pi*t)**2, 14)
    sweep([(-.185, 0, .19), (.185, 0, .19)], w, lambda t: .008+.007*math.sin(math.pi*t)**2, 14)
    hoop = [(.170*math.copysign(abs(math.cos(a))**.8, math.cos(a)), .112+.155*math.sin(a), .45+.50*math.sin(a)**.85) for a in np.linspace(0, math.pi, 41)]; sweep(hoop, w, .0105, 14, name='hoop')
    for i in range(9):
        u = (i-4)/4; x0, x1 = u*.138, u*.155; sa = max(.0, 1-(abs(x1)/.170)**(2/.8)); s = math.sqrt(sa); z1 = .45+.50*s**.85; y1 = .112+.155*s; yb = .168-.045*u*u
        sweep([(x0+(x1-x0)*t, yb+(y1-yb)*t, .45+(z1-.45)*t) for t in np.linspace(0, 1, 9)], w, lambda t: .0048+.0036*math.exp(-((t-.36)/.2)**2), 10, name='spindle')


@model('upholstered-dining-chair', 'Upholstered dining chair with nailhead trim', 'dining', 'chair', 'linen', 'classic')
def _():
    c = mat('stone-linen', 'linen', tint=(.66, .62, .56)); w = mat('weathered-oak', 'ash', gain=.9); b = mat('aged-brass', color=(.52, .42, .27), rough=.4, metal=1)
    pad((.49, .47, .095), c, (0, -.02, .405), r=.018, shape=trap(.9)); cushion((.485, .465, .06), c, (0, -.02, .468), puff=3, k=.6, hold=.6, ease=.012, r=.024, res=.02, shape=trap(.9), dent=.006)
    cushion((.46, .60, .075), c, (0, .235, .76), (80, 0, 0), puff=2, k=.55, hold=.7, ease=.01, r=.022, res=.02, piping=c, shape=lambda p: (p.x*(1+.06*p.y/.3), p.y+(.028*(1-(p.x/.23)**2) if p.y > .2 else 0), p.z-.015*math.cos(p.x*5)))
    for i in range(33): lathe([(0, 0), (.0052, 0), (.0038, .003), (0, .0042)], b, (-.232+i*.0145, -.2585, .372), (90, 0, 0), 8, 'nail')
    for s in (-1, 1):
        for i in range(28): lathe([(0, 0), (.0052, 0), (.0038, .003), (0, .0042)], b, (s*(.2475-.0245*(i/27)), -.235+i*.0155, .372), (0, s*90, 0), 8, 'nail')
        o = block((.038, .038, .37), w, (s*.205, -.215, .185), r=.004); o.v[o.v[:, 2] < 0, :2] *= .68
        sweep([(s*.19, .20, .37), (s*.19, .215, .2), (s*.19, .265, 0)], w, lambda t: .023-.006*t, 4, name='back-leg')


@model('metal-cafe-chair', 'Pressed metal café chair', 'dining', 'chair', 'metal', 'industrial', 'cafe')
def _():
    m = mat('grey-lacquer', color=(.30, .33, .34), rough=.38, metal=.55); s_ = steel(); rub = mat('rubber', color=(.09, .09, .09), rough=.8)
    X = np.linspace(-1, 1, 33); Y = np.linspace(-1, 1, 33); x, y = np.meshgrid(X, Y, indexing='ij'); f = 1-.10*(y*.5+.5); q = np.maximum(np.abs(x), np.abs(y))
    ro = np.where(np.abs(x)*np.abs(y) > .8, .972, 1); z = .45-.010*np.exp(-(x**2+y**2)/.35)+.004*np.exp(-((q-.80)/.05)**2)-.045*np.clip((q-.93)/.07, 0, 1)**1.5
    surf(np.stack([x*.19*f*ro, y*.185*ro, z], 2), m, 'seat'); surf(np.stack([x*.187*f*ro, y*.182*ro, z-.0025], 2), m, 'seat-under', flip=True)
    for i in range(3): lathe([(0, 0), (.0075, 0), (0, .0006)], dark(), ((i-1)*.045, .02, .4425), n=16)
    for a in (-1, 1):
        for b in (-1, 1):
            G = []; 
            for t in np.linspace(0, 1, 9):
                wd = .036-.010*t; cx, cy, cz = a*(.165+.055*t), b*(.16+(.06 if b < 0 else .085)*t), .435-.425*t
                G.append([(cx-a*wd*k, cy+b*.000, cz) for k in np.linspace(1, .15, 4)]+[(cx-a*wd*.03, cy-b*wd*.03, cz)]+[(cx, cy-b*wd*k, cz) for k in np.linspace(.15, 1, 4)])
            G = np.array(G); surf(G, m, 'leg', flip=a*b > 0); G2 = G.copy(); G2[..., 0] -= a*.003; G2[..., 1] -= b*.003; surf(G2, m, 'leg-in', flip=a*b < 0)
            for e in (0, -1): sweep(G[:, e], m, .0032, 6)
            block((.030, .030, .014), rub, (a*.211, b*(.21 if b < 0 else .235), .007), r=.004)
        sweep(smooth_path([(a*.172, .17, .40), (a*.178, .195, .55), (a*.176, .235, .72), (a*.150, .262, .80), (a*.09, .272, .838), (0, .274, .845)], 8), m, .0105, 14, name='back-tube')
    for t in (.36,): sweep([(-.18, -.175, .28), (.18, .19, .28)], m, .005, 8); sweep([(.18, -.175, .283), (-.18, .19, .283)], m, .005, 8)
    G = np.array([[(u*(.055+.018*t), .185+.02*t+.066*t*t, .445+.395*t) for u in np.linspace(-1, 1, 9)] for t in np.linspace(0, 1, 16)]); D = -.004*np.exp(-(np.linspace(-1, 1, 9)/.35)**2); G[..., 1] += D
    surf(G, m, 'splat', flip=True); G2 = G.copy(); G2[..., 1] += .002; surf(G2, m, 'splat-back')
    for e in (0, -1): sweep(G[:, e], m, .003, 6)


@model('bentwood-chair', 'Bentwood bistro chair', 'dining', 'chair', 'bentwood', 'bistro', 'vintage')
def _():
    w = mat('dark-beech', 'walnut', tint=(.24, .125, .07)); ro = .205
    ring = [(ro*math.cos(a), ro*math.sin(a), .455) for a in np.linspace(0, 2*math.pi, 56, endpoint=False)]; sweep(ring, w, name='seat-ring', closed=True, sec=oval(.017, .019, .7, 16))
    P = []
    for k in np.linspace(0, 1, 12): P.append([(ro*.95*k*math.cos(a), ro*.95*k*math.sin(a), .462-.012*(1-k*k)+.0012*math.sin(a*8)*k*(k < .8)) for a in np.linspace(0, 2*math.pi, 48, endpoint=False)])
    surf(P, w, 'seat', closed_v=True, flip=False, planar=True); surf(np.array(P)-np.array((0, 0, .006)), w, 'seat-under', closed_v=True, flip=True)
    for a in (-1, 1):
        sweep(smooth_path([(a*.140, -.145, .45), (a*.155, -.165, .25), (a*.178, -.195, 0)]), w, lambda t: .0165-.005*t, 16, name='front-leg')
    B = [(-.185, .27, 0), (-.172, .215, .25), (-.165, .175, .455), (-.180, .195, .62), (-.182, .235, .76), (-.135, .268, .865), (0, .283, .905)]; sweep(smooth_path(B+[(-x, y, z) for x, y, z in reversed(B[:-1])], 8), w, lambda t: .0125+.0035*math.sin(math.pi*t)*(1-.25*math.sin(math.pi*t)), 16, name='back-bow')
    I = [(-.075, .188, .455), (-.092, .200, .58), (-.095, .232, .70), (-.06, .256, .785), (0, .265, .81)]; sweep(smooth_path(I+[(-x, y, z) for x, y, z in reversed(I[:-1])], 8), w, .0092, 14, name='inner-bow')
    sweep([(.158*math.cos(a), .158*math.sin(a)+.008, .255) for a in np.linspace(0, 2*math.pi, 48, endpoint=False)], w, .0085, 12, closed=True, name='stretcher')
    for a in (-1, 1): lathe([(0, 0), (.004, 0), (.003, .002), (0, .003)], brass(), (a*.147, -.172, .445), (90, 0, 0), 10)


@model('leather-bar-stool', 'Bar stool with leather seat', 'stool', 'bar', 'counter', 'leather', 'walnut')
def _():
    w = walnut(); l = mat('black-leather', 'leather', tint=(.13, .125, .12)); b = brass()
    for x in (-1, 1):
        for y in (-1, 1): sweep([(x*.215, y*.195, 0), (x*.165, y*.15, .66)], w, lambda t: .0125+.007*t, 18, name='leg')
        sweep([(x*.196, -.177, .25), (x*.196, .177, .25)], b, .008, 12)
        sweep(smooth_path([(x*.168, .155, .62), (x*.185, .19, .76), (x*.180, .215, .86)]), w, lambda t: .014-.004*t, 16)
    for y in (-1, 1): sweep([(-.196, y*.177, .25), (.196, y*.177, .25)], b, .008, 12)
    slab(rrect(.40, .37, .06), .645, .670, w, .006); cushion((.41, .38, .065), l, (0, 0, .70), puff=4, k=.6, hold=.6, ease=.015, r=.022, res=.018, piping=l, dent=.006, shape=lambda p: (p.x*(1-.05*(p.y/.19)**2), p.y*(1-.05*(p.x/.2)**2), p.z))
    sweep(smooth_path([(-.205, .165, .87), (-.12, .235, .87), (0, .255, .87), (.12, .235, .87), (.205, .165, .87)], 12), l, lambda t: max(.55, min(1, 1-(1-min(t, 1-t)/.05)**2*.45)) if min(t, 1-t) < .05 else 1, name='back-pad', sec=oval(.055, .017, .7))


@model('oak-dining-bench', 'Oak dining bench', 'dining', 'bench', 'seat', 'oak')
def _():
    w = oak(); 
    for i in range(3): block((1.60, .115, .034), w, (0, (i-1)*.1175, .438), r=.004, seg=3)
    for s in (-1, 1):
        for y in (-1, 1): block((.052, .058, .43), w, (s*.62, y*.125, .211), (y*6, 0, 0), r=.005)
        block((.048, .30, .06), w, (s*.62, 0, .390), r=.005); block((.03, .24, .045), w, (s*.62, 0, .13), r=.005)
    block((1.36, .026, .055), w, (0, 0, .13), r=.005)
    for s in (-1, 1): block((.05, .012, .075), mat('walnut', 'walnut', tint=(.36, .235, .155)), (s*.655, 0, .13), r=.002, grain=2)


@model('cantilever-dining-chair', 'Cantilever steel and leather chair', 'dining', 'chair', 'cantilever', 'chrome', 'modern')
def _():
    c = mat('chrome', color=(.88, .88, .89), rough=.09, metal=1); l = mat('cognac-saddle', 'leather', tint=(.55, .32, .18)); r = .012
    H = [(0, .235, .012), (-.18, .235, .012), (-.235, .20, .012), (-.235, 0, .012), (-.235, -.19, .012), (-.235, -.235, .05), (-.235, -.24, .23), (-.235, -.235, .395), (-.235, -.19, .44), (-.235, 0, .435), (-.235, .14, .43), (-.235, .195, .47), (-.235, .225, .62), (-.235, .265, .84)]
    sweep(smooth_path([(-x, y, z) for x, y, z in reversed(H[1:])]+H, 7), c, r, 16, name='frame')
    for s in (-1, 1): lathe([(0, 0), (r, 0), (r*.9, .004), (0, .005)], dark(), (s*.235, .265, .84), n=12)
    def sling(A, name, sag):
        pts = smooth_path(A, 8); T = []; 
        for i, p in enumerate(pts):
            k = math.sin(math.pi*i/(len(pts)-1)); T.append([(u*.235, p.y-(sag*(1-u*u) if name == 'back' else 0)*-1, p.z-(sag*(1-u*u) if name == 'seat' else 0)) for u in np.linspace(-1, 1, 21)])
        T = np.array(T); off = np.array((0, 0, .0018)) if name == 'seat' else np.array((0, -.0018, 0)); surf(T+off, l, name, flip=True); surf(T-off, l, name)
        for s in (-1, 1): sweep([(s*.235, p.y, p.z) for p in pts], l, r+.0018, 14, name='wrap')
        for j in (0, -1): sweep(T[j], l, .0026, 6)
    sling([(0, -.18, .44), (0, -.05, .437), (0, .05, .434), (0, .135, .431)], 'seat', .012); sling([(0, .2265, .625), (0, .240, .70), (0, .252, .765), (0, .2635, .83)], 'back', .022)


@model('spindle-rocking-chair', 'Spindle-back rocking chair', 'rocking chair', 'chair', 'nursery', 'porch', 'wood')
def _():
    w = mat('honey-oak', 'oak', gain=.95); W = .27
    for s in (-1, 1):
        rk = [(s*W, y, .02+.26*(1-math.cos((y-.0)/.95))) for y in np.linspace(-.40, .52, 24)]; sweep(rk, w, name='rocker', sec=oval(.022, .014, .5, 16))
        z = lambda y: .035+.26*(1-math.cos(y/.95))
        sweep([(s*W, -.215, z(-.215)), (s*.255, -.20, .62)], w, lambda t: .013+.007*abs(math.sin(t*math.pi*2.5))**.6, 16, name='front-post')
        sweep(smooth_path([(s*W, .20, z(.2)), (s*.245, .20, .42), (s*.25, .27, .75), (s*.255, .385, 1.10)]), w, lambda t: .015+.005*math.sin(math.pi*t), 16, name='back-post')
        ar = [(-.27, .030), (-.24, .038), (-.1, .030), (.1, .023), (.235, .018)]; slab([(s*.262+a, y) for y, a in ar]+[(s*.262-a, y) for y, a in reversed(ar)], .62, .643, w, .008, 'arm')
        for y in (-.10, 0, .10): sweep([(s*.245, y, .42), (s*.26, y, .625)], w, lambda t: .006+.004*math.sin(math.pi*t), 10)
        for z_ in (.17, .27): sweep([(s*.265, -.21, z_), (s*.262, .20, z_)], w, lambda t: .007+.005*math.sin(math.pi*t), 12)
    for z_ in (.20, .30): sweep([(-.265, -.21, z_), (.265, -.21, z_)], w, lambda t: .008+.006*math.sin(math.pi*t), 12)
    sweep([(-.262, .20, .22), (.262, .20, .22)], w, .010, 12)
    G = [[(x, y, .425+.012*(1-(x/.26)**2)*-1+.012*math.cos((y+.05)*6)-.008) for x in np.linspace(-.265, .265, 15)] for y in np.linspace(-.25, .225, 15)]; G = np.array(G); surf(G, w, 'seat', flip=True); surf(G-np.array((0, 0, .024)), w, 'seat-under')
    for j in (0, -1): sweep(G[j]-np.array((0, 0, .012)), w, .0125, 10)
    for j in (0, -1): sweep(G[:, j]-np.array((0, 0, .012)), w, .0125, 10)
    pt = lambda t: (.20+.07*t+.115*t*t, .42+.68*t)
    for i in range(8):
        x = (i-3.5)*.060; sweep([(x*(1+.05*t), pt(t)[0]+.012*math.sin(math.pi*t), pt(t)[1]) for t in np.linspace(0, .93, 11)], w, lambda t: .0055+.0045*math.exp(-((t-.4)/.22)**2), 10, name='spindle')
    top = [(x, .345+.03*(1-(x/.27)**2), 1.045+.018*(1-(x/.27)**2)) for x in np.linspace(-.275, .275, 19)]; sweep(top, w, name='crest', sec=oval(.062, .011, .5))
    cushion((.46, .43, .05), mat('check-cushion', 'check'), (0, -.02, .455), puff=4, k=.8, hold=.2, ease=.02, r=.018, res=.02, dent=.01)
