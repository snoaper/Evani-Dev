"""Generated surfaces: wood, leather, cloth, stone, plaster, bark and paint, each a seamless square.

make(kind) -> dict of light (1 = average), height in metres, rough 0..1 and warmth. No photographs.
"""
from functools import lru_cache
import math

import numpy as np
from scipy.spatial import cKDTree

from core import jpeg

N = 1024


def noise(n=N, beta=2., seed=0, ax=1., ay=1., lo=.5, hi=1e9):
    """Seamless noise, unit spread. ax, ay above 1 stretch it along the other axis; lo..hi band-limits it."""
    g = np.random.default_rng(seed); f = np.fft.fftfreq(n)*n; fx, fy = np.meshgrid(f, f); q = np.hypot(fx*ax, fy*ay); q[0, 0] = 1
    k = q**(-beta/2)*(q >= lo)*np.exp(-(q/hi)**4); k[0, 0] = 0; a = np.fft.ifft2(np.fft.fft2(g.normal(size=(n, n)))*k).real; return a/a.std()


def ss(a, b, x): t = np.clip((x-a)/(b-a), 0, 1); return t*t*(3-2*t)
def grid(n=N): t = (np.arange(n)+.5)/n; return np.meshgrid(t, t)


def cells(k, seed, n=N, stretch=1.):
    """Distances to the nearest two of k scattered points, wrapped round the edges."""
    g = np.random.default_rng(seed); p = g.random((k, 2)); p = np.concatenate([p+(i, j) for i in (-1, 0, 1) for j in (-1, 0, 1)]); X, Y = grid(n)
    d, i = cKDTree(p*(1, stretch)).query(np.stack([X.ravel(), Y.ravel()*stretch], 1), k=2, workers=-1); return d[:, 0].reshape(n, n), d[:, 1].reshape(n, n), (i[:, 0] % k).reshape(n, n)


def wood(rings, wild, contrast, pores, fleck, seed, knots=0, planks=0):
    """Flat-sawn boards, grain running up the picture: growth rings, fibres, pores and ray fleck."""
    X, Y = grid(); w = noise(beta=5, seed=seed, ax=1, ay=3.5)*wild; s = noise(beta=3, seed=seed+1, ax=1, ay=9, lo=3)*.012
    a = 2*np.pi*X; H = .5+.35*np.sin(a+.8+.5*np.sin(2*np.pi*Y+seed))+.16*np.sin(2*a+2.1*seed)+w+s                 # height map whose contours are the rings
    if knots:
        g = np.random.default_rng(seed+9)
        for _ in range(knots): x, y = g.random(2); dx, dy = (X-x+.5) % 1-.5, (Y-y+.5) % 1-.5; H = H+.55*np.exp(-np.sqrt((dx/.028)**2+(dy/.055)**2))
    h = H*rings; r = h-np.floor(h); gap = .8+.2*noise(beta=2, seed=seed+2, ax=1, ay=8); late = ss(.35, .93, r)*(1-ss(.93, 1., r))*np.clip(gap, .2, 1.3)
    fib = noise(beta=.9, seed=seed+3, ax=1, ay=42, lo=12); fine = noise(beta=.2, seed=seed+4, ax=1, ay=26, lo=60); broad = noise(beta=3, seed=seed+5, ax=1, ay=7)
    po = ss(1.55, 2.5, noise(beta=.1, seed=seed+6, ax=1, ay=13, lo=70, hi=420)+.9*(1-late)-.35)*pores; fl = ss(1.9, 2.8, noise(beta=.8, seed=seed+7, ax=2.2, ay=5, lo=30))*fleck
    L = 1-contrast*late+fib*.026+fine*.016+broad*.04-po*.22+fl*.09; ht = -late*.00002-po*.00012+fib*.000012; warm = late*.6+po*.5
    if planks:
        i = np.floor(X*planks).astype(int) % planks; t = np.random.default_rng(seed+20); L = L*(1+t.normal(0, .07, planks))[i]; e = np.abs(X*planks-np.round(X*planks))/planks; c = 1-ss(0, .0016, e); L = L*(1-.6*c); ht = ht-c*.0006
    return L, ht, .50+.06*late+po*.18-fl*.05+.03*noise(beta=2.4, seed=seed+8), warm


def leather(k, seed):
    d, e, i = cells(k, seed); s = 1/math.sqrt(k); v = (e-d)/s; crease = 1-ss(0, .42, v); d2, e2, _ = cells(k*5, seed+1); v2 = 1-ss(0, .5, (e2-d2)*math.sqrt(k*5)); b = noise(beta=3, seed=seed+2); wr = np.abs(noise(beta=2.4, seed=seed+4, lo=3, hi=40)); fold = np.exp(-(wr/.09)**2)*ss(.2, 1.4, noise(beta=3, seed=seed+5))
    t = np.random.default_rng(seed).normal(0, 1, k)[i]
    return 1-crease*.11-v2*.03+b*.055+t*.018-fold*.10+noise(beta=1, seed=seed+3)*.015, -crease*.00016-v2*.00003-fold*.0002+t*.00001, .47+crease*.17-b*.035+fold*.05, crease*.5


def weave(threads, seed, twill=0, slub=.5, mix=.05, stripes=None, zig=0):
    """Over-and-under yarns with uneven thickness. twill shifts each row; zig reverses it for herringbone."""
    X, Y = grid(); t = threads; g = np.random.default_rng(seed); wob = noise(beta=3, seed=seed, lo=4)*.0011; x, y = (X+wob)*t, (Y+wob.T)*t; i, j = np.floor(x).astype(int) % t, np.floor(y).astype(int) % t; u, v = x-np.floor(x)-.5, y-np.floor(y)-.5
    if twill: q = i if not zig else np.where((i//zig) % 2, -i, i); over = ((q+j) % (2*twill)) < twill
    else: over = (i+j) % 2 == 0
    tw, tf = 1+g.normal(0, .10, t)*slub, 1+g.normal(0, .10, t)*slub; sw = 1+.16*slub*noise(beta=1.6, seed=seed+1, ax=1, ay=9, lo=9); sf = 1+.16*slub*noise(beta=1.6, seed=seed+2, ax=9, ay=1, lo=9)
    a = np.sqrt(np.clip(1-(u/(.5*tw[i]*sw))**2, 0, 1)); b = np.sqrt(np.clip(1-(v/(.5*tf[j]*sf))**2, 0, 1)); ca, cb = np.cos(np.pi*v)*.5+.5, np.cos(np.pi*u)*.5+.5
    h = np.where(over, np.maximum(a*(.55+.45*ca), b*.42), np.maximum(b*(.55+.45*cb), a*.42)); warp = np.where(over, a >= .01, b < .01); hair = noise(beta=.3, seed=seed+3, lo=90)
    yarn = np.where(warp, g.normal(0, 1, t)[i], g.normal(0, 1, t)[j]); mel = np.where(warp, noise(beta=1, seed=seed+4, ax=1, ay=12, lo=20), noise(beta=1, seed=seed+5, ax=12, ay=1, lo=20))
    L = .72+.42*h+yarn*mix*.32+mel*mix+hair*.03
    if stripes is not None:
        k = np.asarray(stripes, float); c = np.where(warp[..., None], k[(i*len(k)//t)], k[(j*len(k)//t)]); L = L[..., None]*c
    return L, h*.00022+hair*.000008, .84-.05*h+.02*hair, (1-h)*.15


def velvet(seed): a, b = noise(beta=2.6, seed=seed, lo=2), noise(beta=.2, seed=seed+1, lo=120); return 1+a*.026+b*.035, b*.00003, .80+.03*a, a*0


def curls(seed, k=30):
    """Looped pile: ridges of band-limited noise read as little rings and worms."""
    a = 1-np.clip(np.abs(noise(beta=0, seed=seed, lo=k*.55, hi=k*1.5))/.9, 0, 1); b = 1-np.clip(np.abs(noise(beta=0, seed=seed+1, lo=k*.8, hi=k*2.1))/.9, 0, 1); lump = noise(beta=2, seed=seed+2, lo=5, hi=30); h = np.maximum(a, b*.85)*.8+lump*.12; fib = noise(beta=.2, seed=seed+3, lo=130)
    return .90+.15*h+fib*.04, h*.0014+fib*.00003, .92-.03*h, (1-h)*.12


def check(seed): 
    B, W, G, O = (.22, .22, .23), (1.55, 1.5, 1.4), (.85, .83, .78), (1.05, .72, .28); r = [W]*5+[B]*2+[W]*2+[B]*2+[W]*5+[G]*7+[O]+[G]*7+[W]*3+[B]*5; return weave(96, seed, 2, .5, .05, r)


def fibres(seed, k=9): a = noise(beta=1, seed=seed, ax=1, ay=k, lo=14); b = noise(beta=.6, seed=seed+1, ax=1, ay=k*1.6, lo=50); t = noise(beta=2.4, seed=seed+2, lo=2); return 1+a*.10+b*.07+t*.07, a*.00012+b*.00006, .78-a*.03, np.clip(-a, 0, 2)*.25


def yarn(seed):
    """Thick wool cord: plies twisting round it, with stray fibres."""
    X, Y = grid(); w = noise(beta=3, seed=seed, lo=3)*.035; p = np.abs(np.sin(np.pi*(X*10+Y*10+w))); f = noise(beta=.8, seed=seed+1, ax=1, ay=6, lo=25); g = noise(beta=.3, seed=seed+2, lo=120); b = noise(beta=2.4, seed=seed+3)
    return .72+.36*p**.6+f*.07+g*.03+b*.03, p**.6*.0022+f*.00016, .93-.03*p, (1-p)*.3


def plaster(seed, pits=.5, grain=1.):
    a, b, c = noise(beta=2.8, seed=seed), noise(beta=1.5, seed=seed+1, lo=20), noise(beta=.4, seed=seed+2, lo=120); p = ss(1.7, 2.6, noise(beta=.8, seed=seed+3, lo=50, hi=260))*pits; return 1+a*.05+b*.04*grain+c*.03*grain-p*.28, (b*.00010+c*.00005)*grain-p*.0005, .82+a*.03+p*.08, p*.2


def stone(seed):
    d, e, i = cells(5200, seed); t = np.random.default_rng(seed).normal(0, 1, 5200)[i]; g = 1-ss(.25, .8, d*math.sqrt(5200)); a = noise(beta=2.6, seed=seed+1); p = ss(2, 2.8, noise(beta=.8, seed=seed+2, lo=40)); return 1+a*.05+t*g*.11+noise(beta=.6, seed=seed+3, lo=60)*.03-p*.3, -p*.0004+noise(beta=1, seed=seed+4, lo=40)*.00004, .56+a*.04+p*.2, t*0


def bark(seed):
    a = np.abs(noise(beta=1.5, seed=seed, ax=1, ay=8, lo=9, hi=120)); r = ss(0, .55, a); q = ss(.05, .5, np.abs(noise(beta=1.8, seed=seed+3, ax=3, ay=1.4, lo=10, hi=70))); f = noise(beta=1.1, seed=seed+1, ax=1, ay=4, lo=30); b = noise(beta=2.6, seed=seed+2); h = r*(.6+.4*q)
    return .50+.55*h+f*.10+b*.09, h*.006+f*.0006, .93-.05*h, (1-h)*.35


def paint(seed): a = noise(beta=1.1, seed=seed, ax=1, ay=30, lo=10); b = noise(beta=2.8, seed=seed+1); return 1+a*.010+b*.005, a*.000016+noise(beta=1.5, seed=seed+2, lo=15, hi=90)*.00001, .42+a*.02+b*.015, a*0


def iron(seed): a, b = noise(beta=2.6, seed=seed), noise(beta=.9, seed=seed+1, lo=50, hi=300); return 1+a*.07+b*.07, b*.00011, .62+a*.05-b*.03, a*0


# kind: (function, metres per repeat, usual colour in sRGB, height gain, normal map size)
KINDS = {
    'oak': (lambda: wood(13, .20, .17, .9, .5, 3), 1.0, (.70, .54, .36), 1, 1024), 'ash': (lambda: wood(11, .22, .22, .7, 0, 14), .9, (.66, .54, .40), 1, 512),
    'walnut': (lambda: wood(15, .30, .26, .5, .1, 25), 1.0, (.36, .235, .155), 1, 1024), 'mahogany': (lambda: wood(10, .14, .13, .7, .2, 36), .9, (.27, .125, .075), 1, 512),
    'maple': (lambda: wood(9, .18, .07, .1, .5, 47), .9, (.80, .68, .50), 1, 512), 'pine': (lambda: wood(9, .16, .26, 0, 0, 58, 3), .9, (.74, .55, .34), 1, 512),
    'planks': (lambda: wood(16, .24, .24, .9, .2, 69, 4), 1.1, (.47, .34, .23), 1.4, 1024), 'burr': (lambda: wood(20, .55, .28, .4, .1, 71, 3), 1.2, (.45, .30, .19), 1, 1024),
    'leather': (lambda: leather(5200, 4), .19, (.44, .27, .16), 1, 1024), 'linen': (lambda: weave(192, 5, 0, 1., .06), .24, (.70, .66, .59), 1, 1024),
    'basket': (lambda: weave(120, 6, 0, .9, .08), .21, (.6, .5, .4), 1.3, 1024), 'herringbone': (lambda: weave(168, 7, 2, .5, .09, zig=12), .24, (.3, .3, .3), 1, 1024),
    'felt': (lambda: weave(180, 8, 2, .7, .05), .20, (.6, .5, .4), .6, 1024), 'velvet': (lambda: velvet(9), .42, (.3, .3, .3), 1, 512), 'boucle': (lambda: curls(10), .22, (.86, .83, .77), 1, 1024),
    'yarn': (lambda: yarn(24), .16, (.66, .61, .54), 1, 512), 'check': (lambda: check(11), .20, (.62, .60, .55), 1, 1024), 'straw': (lambda: fibres(12), .12, (.66, .53, .33), 1, 512), 'plaster': (lambda: plaster(13), .7, (.6, .6, .6), 1, 512),
    'brick': (lambda: plaster(16, 1., 1.5), .5, (.5, .27, .2), 1.3, 512), 'stone': (lambda: stone(17), 1.2, (.3, .3, .3), 1, 512), 'bark': (lambda: bark(18), .45, (.36, .29, .22), .8, 512),
    'paint': (lambda: paint(19), .8, (.8, .8, .8), 1, 512), 'iron': (lambda: iron(20), .4, (.1, .1, .1), 1, 512), 'glaze': (lambda: (1+noise(beta=2.8, seed=21)*.03, noise(beta=3, seed=22, lo=2)*.0001, .22+noise(beta=2.6, seed=23)*.02, np.zeros((N, N))), .5, (.8, .8, .8), 1, 512)}


@lru_cache(None)
def make(kind): return KINDS[kind][0]()


def shrink(a, n):
    k = len(a)//n; return a.reshape(n, k, n, k, *a.shape[2:]).mean((1, 3)) if k > 1 else a


def normal(h, metres, gain=1.):
    s = metres/len(h); dx, dy = (np.roll(h, -1, 1)-np.roll(h, 1, 1))/(2*s)*gain, (np.roll(h, -1, 0)-np.roll(h, 1, 0))/(2*s)*gain
    n = np.stack([-dx, dy, np.ones_like(h)], 2); return n/np.linalg.norm(n, axis=2, keepdims=True)*.5+.5


def maps(kind, tint=None, gain=1., rough=1., size=1024):
    """JPEG bytes for the three glTF maps, coloured to tint (sRGB)."""
    L, h, r, w = make(kind); _, metres, base, hg, ns = KINDS[kind]; t = np.array(tint or base)*gain; L = np.clip(L, .05, 3); L = L if L.ndim == 3 else L[..., None]
    c = t*L*np.array((1, .965, .92))**np.clip(w, 0, 2)[..., None]; g = shrink(h, ns); hh = (h-h.mean())/max(h.std(), 1e-9); ao = shrink(np.clip(1-(0 if kind in ('paint', 'velvet', 'glaze') else .04 if kind == 'boucle' else .10)*np.clip(-hh, 0, 3), 0, 1), 512); ro = shrink(np.clip(r*rough, .04, 1), 512)
    return {'color': jpeg(shrink(c, size), 80), 'normal': jpeg(normal(shrink(g, size) if size < ns else g, metres, hg), 78, 0), 'arm': jpeg(np.stack([ao, ro, np.zeros_like(ro)], 2), 72)}
