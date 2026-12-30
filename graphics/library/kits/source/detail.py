"""Tileable detail shared by the kits: near-neutral colour, normal and occlusion-roughness maps. Colour comes from the material."""
import functools
import io
import math

import numpy as np
from PIL import Image

N = 512
Y, X = np.mgrid[0:N, 0:N]/N


def noise(seed, fx, fy, falloff=2.):
    """Tileable noise, unit range. fx and fy are the lowest cycles per tile in each direction."""
    g = np.random.default_rng(seed)
    f = np.fft.fft2(g.normal(size=(N, N)))
    kx, ky = np.fft.fftfreq(N, 1/N)[None, :]/fx, np.fft.fftfreq(N, 1/N)[:, None]/fy
    k = np.hypot(kx, ky)
    f *= np.where(k > 0, 1/(1+k**2)**(falloff/2), 0)*np.where(k > .4, 1, k)
    h = np.fft.ifft2(f).real
    h -= h.mean()
    return np.clip(h/(3*h.std())*.5+.5, 0, 1)


def cells(seed, n, stretch=1):
    """Distance to the nearest and second nearest of jittered points, tileable."""
    g = np.random.default_rng(seed)
    p = ((np.stack(np.meshgrid(np.arange(n), np.arange(n)), -1)+g.random((n, n, 2)))/n).reshape(-1, 2)
    best = np.full((2, N, N), 9.)
    for x, y in p:
        dx, dy = np.abs(X-x), np.abs(Y-y)
        d = np.hypot(np.minimum(dx, 1-dx), np.minimum(dy, 1-dy)*stretch)*n
        best[1] = np.minimum(best[1], np.maximum(d, best[0]))
        best[0] = np.minimum(best[0], d)
    return best


def height(kind):
    """Height 0..1, albedo 0..1 and relief strength."""
    if kind == 'wood':
        w = noise(1, 1, 2, 2.4)
        r = (Y*7+1.5*w) % 1
        rings = np.clip(r/.82, 0, 1)**2.2*np.clip((1-r)/.18, 0, 1)  # slow early growth, sharp late growth
        g = noise(2, 1.5, 90, 1.1)
        p = np.clip((noise(31, 3, 130, .7)-.66)*6, 0, 1)
        h = np.clip(.5-.18*rings+.4*(g-.5)-.5*p, 0, 1)
        return h, np.clip(.86-.27*rings+.3*(g-.5)-.3*p+.16*(noise(32, 1, 3)-.5), .1, 1), .9
    if kind == 'bark':
        r = np.abs(noise(3, 2, 9)-.5)*2
        h = np.clip(r*1.5, 0, 1)*.8+.2*noise(4, 12, 20)
        return h, .5+.5*h, 5
    if kind == 'moss':
        a, b = cells(61, 13)
        c = cells(62, 34)[0]
        h = np.clip(.62*(1-np.clip(a, 0, 1)**1.5)+.38*(1-np.clip(c, 0, 1))+.25*(noise(63, 60, 60, .8)-.5), 0, 1)
        return h, np.clip(.34+.72*h+.12*(noise(64, 2, 2)-.5), .1, 1), 2.4
    if kind == 'brushed':
        h = noise(5, 1.5, 70, .8)
        return h, .92+.08*h, .1
    if kind == 'worn':
        h = noise(6, 4, 4, 1.6)
        s = noise(7, 24, 24, 1)
        return .6*h+.4*s, np.clip(.72+.4*(h-.35)+.1*(s-.5), 0, 1), .3
    if kind == 'stone':
        h = .6*noise(8, 4, 4, 1.7)+.4*noise(9, 20, 20, 1.3)
        return h, .68+.32*h+.12*(noise(10, 2, 2)-.5), 2.6
    if kind == 'marble':
        v = np.abs(np.sin(math.pi*(2*X+Y+1.6*noise(11, 2, 2))))**.35
        return np.full((N, N), .5), .72+.28*v, 0
    if kind == 'plaster':
        h = noise(12, 9, 9, 1.4)
        return h, .84+.16*h, .9
    if kind in ('brick', 'shingle'):
        rows, cols = (8, 4) if kind == 'brick' else (6, 6)
        r = np.floor(Y*rows)
        x = X*cols+.5*(r % 2)
        g = np.random.default_rng(13)
        tone = g.random((rows, cols))[r.astype(int), np.floor(x).astype(int) % cols]
        u, v = x % 1, Y*rows % 1
        if kind == 'brick':
            e = np.minimum(np.minimum(u, 1-u)*.25*8/cols*2, np.minimum(v, 1-v))
            h = np.clip((e-.05)/.07, 0, 1)
            n = noise(14, 16, 16, 1.3)
            return h*.85+.15*n, np.where(h > .5, .66+.28*tone+.1*(n-.5), .78), 3.2
        drop = 1-.22*(np.abs(u-.5)*2)**2.4
        h = np.where(v < drop, .25+.75*v/drop, 0)*np.clip(np.minimum(u, 1-u)/.05, .35, 1)
        return h, .5+.28*tone+.22*h, 3.4
    if kind == 'cloth':
        n = 16
        a, b = np.sin(math.pi*X*n)**2, np.sin(math.pi*Y*n)**2
        over = (np.floor(X*n)+np.floor(Y*n)) % 2
        h = np.where(over > 0, a*(.55+.45*b), b*(.55+.45*a))
        return h, .8+.2*h, 1.6
    if kind == 'knit':  # rows of interlocking V stitches
        n = 12
        u, v = X*n % 1-.5, Y*n
        k = (v+np.abs(u)*1.5) % 1
        h = np.sin(math.pi*k)**.7*np.clip(1-np.abs(np.abs(u)-.24)/.26, 0, 1)**.55
        h = np.clip(h+.16*(noise(80, 70, 50, .8)-.5), 0, 1)
        return h, np.clip(.60+.36*h+.08*(noise(81, 3, 3)-.5), 0, 1), 2.6
    if kind == 'twill':  # diagonal ribs of denim, worn pale on the crests
        n = 26
        k = (X*n+Y*n) % 1
        cross = .5+.5*np.sin(math.tau*(X-Y)*n*2)
        h = np.clip(np.sin(math.pi*k)**.8*(.72+.28*cross), 0, 1)
        slub = noise(82, 2, 60, 1.)
        return h, np.clip(.62+.30*h*slub*1.6+.16*(noise(83, 3, 3)-.5), 0, 1), 1.5
    if kind == 'nap':  # brushed velvet and felt
        h = noise(84, 45, 60, .8)
        return h, .86+.10*h+.12*(noise(85, 4, 4, 1.3)-.5), .7
    if kind == 'leather':
        d = cells(15, 22)
        h = np.clip((d[1]-d[0])*2.2, 0, 1)
        return h, .74+.2*h+.12*(noise(16, 3, 3)-.5), 1.5
    if kind == 'fur':
        h = noise(17, 5, 50, 1.1)
        return h, .62+.38*h, 2.2
    if kind == 'scales':
        rows = 14
        r = np.floor(Y*rows)
        u, v = (X*rows+.5*(r % 2)) % 1-.5, Y*rows % 1
        h = np.clip(1-np.hypot(u*1.7, v*.9), 0, 1)**.6
        return h, .6+.4*h, 2.4
    if kind == 'coat':  # sprayed paint: orange peel, dust and hairline scratches
        return .75*noise(18, 26, 26, 1.6)+.25*noise(19, 3, 3), .96+.04*noise(20, 3, 3, 1.4), .04
    if kind == 'grain':  # moulded plastic
        return noise(21, 60, 60, 1.2), .92+.08*noise(22, 4, 4, 1.4), .3
    if kind == 'smudge':  # polished metal that hands have touched
        return noise(23, 12, 12, 1.5), .95+.05*noise(24, 3, 3), .12
    if kind == 'rubber':
        return .5*noise(25, 40, 40, 1.1)+.5*noise(26, 6, 6), .8+.2*noise(26, 6, 6), .6
    if kind == 'pores':
        d = cells(27, 40)
        h = .7*np.clip((d[1]-d[0])*1.6, 0, 1)+.3*noise(28, 8, 8)
        return h, .94+.06*h, .16
    if kind == 'glaze':
        return noise(29, 5, 5, 2.4), .97+.03*noise(30, 8, 8, 1.2), .03
    raise KeyError(kind)


def scratches(seed, n, lo, hi):
    """Fine straight scuffs, tileable, 0..1."""
    from PIL import ImageDraw
    g = np.random.default_rng(seed)
    im = Image.new('L', (N, N))
    d = ImageDraw.Draw(im)
    for _ in range(n):
        x, y, a, r = *g.uniform(0, N, 2), g.uniform(0, math.tau), g.uniform(lo, hi)*N
        v = int(g.integers(60, 255))
        for ox in (-N, 0, N):
            for oy in (-N, 0, N):
                d.line((x+ox, y+oy, x+ox+r*math.cos(a), y+oy+r*math.sin(a)), fill=v)
    return np.asarray(im)/255


def rough(kind, h, a):
    """Relative roughness 0..1: worn high spots shine, dirt in the hollows does not."""
    patch = noise(40, 3, 3, 1.5)
    if kind in ('brushed', 'worn', 'smudge', 'coat', 'glaze', 'grain'):
        s = scratches(41, 260 if kind == 'worn' else 90, .03, .22)
        depth = {'smudge': .55, 'coat': .12, 'worn': .5, 'brushed': .4, 'glaze': .15, 'grain': .3}[kind]
        return np.clip(.72+depth*(patch-.5)+.22*s-.15*(h-.5), .2, 1)
    k = {'wood': .3, 'leather': .4, 'pores': .3, 'marble': .15, 'scales': .45, 'rubber': .2}.get(kind, .15)
    return np.clip(.84-k*(h-.5)+.2*(patch-.5), .2, 1)


# how far the hue drifts between warm and cool, so large surfaces are not one flat colour
DRIFT = {'wood': .05, 'bark': .05, 'stone': .035, 'worn': .035, 'brick': .05, 'shingle': .04, 'plaster': .02, 'leather': .035, 'fur': .04,
         'cloth': .015, 'knit': .02, 'twill': .03, 'nap': .02, 'scales': .03, 'pores': .02}


@functools.lru_cache(None)
def pixels(kind):
    h, a, k = height(kind)
    k *= N/256
    dx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))/2*k*4
    dy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))/2*k*4
    n = np.dstack([-dx, dy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=2)[..., None]
    w = (noise(42, 2, 2, 1.6)-.5)*2*DRIFT.get(kind, 0)
    base = np.clip(a, 0, 1)[..., None]*np.dstack([1+w, np.ones_like(w), 1-w*.8])
    base = np.clip(base/max(1, np.quantile(base, .999)), 0, 1)
    from scipy.ndimage import gaussian_filter
    ao = np.clip(1-np.clip(gaussian_filter(h, 6, mode='wrap')-h, 0, 1)*min(k, 4)*.5, .35, 1)
    orm = np.dstack([ao, rough(kind, h, a), np.ones_like(h)])
    return tuple(np.uint8(np.round(x*255)) for x in (base, n*.5+.5, orm))


@functools.lru_cache(None)
def mean(kind):
    return ((pixels(kind)[0]/255)**2.2).mean((0, 1))


@functools.lru_cache(None)
def mean_rough(kind):
    return float(pixels(kind)[2][..., 1].mean()/255)


@functools.lru_cache(None)
def jpeg(kind, which):
    out = io.BytesIO()
    i = ('base', 'normal', 'orm').index(which)
    Image.fromarray(pixels(kind)[i]).save(out, 'JPEG', quality=(80, 64, 66)[i], optimize=True, subsampling=0 if i == 1 else 2)
    return out.getvalue()


@functools.lru_cache(None)
def chips():
    """Alpha noise for edge wear: a vertex alpha pushes it over the cutoff. PNG, few levels so it packs small."""
    a = .55*noise(50, 5, 5, 1.2)+.45*noise(51, 22, 22, 1.1)
    a = np.argsort(np.argsort(a, axis=None)).reshape(a.shape)/a.size  # every level equally common
    v = np.uint8(np.round(a*15)*17)
    out = io.BytesIO()
    Image.fromarray(np.dstack([np.full_like(v, 255), v]), 'LA').resize((256, 256)).save(out, 'PNG', optimize=True)
    return out.getvalue()


def _png(L, A, levels=20):
    """Grey plus alpha picture with few levels, so it packs small; the material and vertices colour it."""
    out = io.BytesIO()
    L = np.uint8(np.round(np.clip(L, 0, 1)*levels)*(255/levels))
    A = np.uint8(np.round(np.clip(A, 0, 1)*5)*51)
    Image.fromarray(np.dstack([L, A]), 'LA').save(out, 'PNG', optimize=True)
    return out.getvalue()


def _paint(draw):
    """Run draw(canvas, polygon) at four times the size and shrink the result: returns grey and alpha."""
    from PIL import ImageDraw
    n = N*4
    L, A = Image.new('L', (n, n), 150), Image.new('L', (n, n), 0)
    dl, da = ImageDraw.Draw(L), ImageDraw.Draw(A)

    def poly(P, v, solid=True):
        q = [(float(x)*n, float(1-y)*n) for x, y in P]
        dl.polygon(q, fill=int(255*min(max(v, 0), 1)))
        if solid:
            da.polygon(q, fill=255)
    draw(poly)
    a = np.asarray(A.resize((N, N), Image.BOX))/255
    lum = np.asarray(Image.fromarray(np.uint8(np.asarray(L)*(np.asarray(A) > 0))).resize((N, N), Image.BOX))/255
    from scipy.ndimage import distance_transform_edt
    lum = lum/np.maximum(a, .05)
    i = distance_transform_edt(a < .6, return_distances=False, return_indices=True)
    return lum[tuple(i)], a  # colour runs on past the outline, so no dark fringe shows


def _stem(P, w0, w1):
    P = np.asarray(P, float)
    d = np.gradient(P, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    s = np.c_[-d[:, 1], d[:, 0]]*np.linspace(w0, w1, len(P))[:, None]
    return np.vstack([P+s, (P-s)[::-1]])


@functools.lru_cache(None)
def card(kind):
    """Cut-out pictures: a leafy twig, a conifer spray and a tongue of fire. The root is at the bottom centre."""
    g = np.random.default_rng(71)
    if kind == 'fire':
        n1, n2 = noise(72, 3, 2, 1.7), noise(73, 7, 4, 1.4)
        h = 1-Y
        mid = .5+.07*np.sin(h*7+.6)*h+.10*(n1-.5)*h
        w = .30*np.clip(h/.13, 0, 1)**.55*np.clip(1-h, 0, 1)**.75+.004
        lick = .035*np.sin(h*17+X*9)*h
        # side tongues peel away from the body
        t = np.maximum(1-np.abs(X-mid+lick)/w, 0)
        for x0, top, wd, lean in ((.36, .60, .10, -.03), (.65, .70, .10, .03), (.43, .82, .09, -.03), (.58, .48, .11, .05)):
            k = np.clip(h/top, 0, 1)
            on = h < top
            m = .5+(x0-.5)*np.clip(k*2.2, 0, 1)+lean*k*k+.05*np.sin(k*8+x0*9)*k
            t = np.maximum(t, .92*on*np.maximum(1-np.abs(X-m)/(wd*np.clip(k/.18, 0, 1)**.5*np.clip(1-k, 0, 1)**.8+.003), 0))
        heat = np.clip(t*(1.25-.55*h)+.42*(n2-.5)*np.clip(t*3, 0, 1)*(.4+h), 0, 1)
        stops = [0, .12, .30, .52, .78, 1]
        rgb = np.dstack([np.interp(heat, stops, c) for c in ((.55, .82, 1, 1, 1, 1), (.03, .13, .36, .64, .87, .97), (0, 0, .02, .08, .36, .72))])
        a = np.clip((heat-.05)/.22, 0, 1)*np.clip(h/.05, 0, 1)
        out = io.BytesIO()
        Image.fromarray(np.dstack([np.uint8(np.round(rgb*31)*(255/31)), np.uint8(np.round(a*15)*17)])).resize((256, 512), Image.LANCZOS).save(out, 'PNG', optimize=True)
        return out.getvalue()
    if kind in ('feather', 'barred'):
        def draw(poly):
            def edge(t):
                return .44*np.sin(math.pi*np.clip(t, 0, 1)**.62)**.55*(1-.12*t)
            for s in (-1, 1):
                for i in range(150):
                    t0 = .06+.90*i/150
                    e = min(t0+.10+.05*(1-t0), .995)
                    w = edge(e)*g.uniform(.95, 1.0)
                    if g.random() < .035:
                        w *= g.uniform(.6, .85)
                    t = np.linspace(0, 1, 6)
                    P = np.c_[.5+s*w*t, t0+(e-t0)*t**1.35]
                    v = g.uniform(.80, .97)
                    if kind == 'barred' and (e*4.6+.12*math.sin(i)) % 1 < .36:
                        v *= .45
                    poly(_stem(P, .0052, .0036), v)
            for i in range(26):  # down at the root
                a = g.uniform(-1.3, 1.3)
                q = np.array([.5, g.uniform(.03, .16)])
                poly(_stem(np.array([q, q+[.10*math.sin(a), .07*math.cos(a)], q+[.17*math.sin(a), .10*math.cos(a)]]), .003, .001), g.uniform(.85, 1))
            poly(_stem(np.c_[np.full(9, .5), np.linspace(0, .97, 9)], .0085, .002), .62)
        return _png(*_paint(draw))
    if kind in ('furs', 'strands'):
        def draw(poly):
            t = np.linspace(0, 1, 14)
            if kind == 'furs':  # one clump of short hair, gathered at the root
                for i in range(64):
                    x = g.normal(0, .5)
                    x = max(-1, min(1, x))
                    L = (1-.45*x*x)*g.uniform(.62, .98)
                    lean = x*.30+g.normal(0, .07)
                    P = np.c_[.5+x*.20+lean*L*t**1.6+g.normal(0, .02)*np.sin(t*3), t*L]
                    poly(_stem(P, g.uniform(.008, .015), .0012), g.uniform(.80, 1))
            else:  # a lock that hangs in bundles and frays at its end
                for i in range(120):
                    b = g.integers(0, 9)
                    x = (b+.5)/9+g.normal(0, .035)
                    L = g.uniform(.72, 1)*(1-.30*abs(2*x-1)**2)
                    pull = ((b+.5)/9-x)*.8
                    P = np.c_[.5+(x-.5)*.94+pull*t**1.5+.008*np.sin(t*7+b), t*L]
                    poly(_stem(P, g.uniform(.006, .013), .0022), g.uniform(.62, 1))
        return _png(*_paint(draw))
    if kind == 'needles':
        def draw(poly):
            def twig(p, a, L, w):
                t = np.linspace(0, 1, 12)
                P = np.c_[p[0]+L*t*np.sin(a+.12*t), p[1]+L*t*np.cos(a+.12*t)]
                poly(_stem(P, w, w*.4), .42)
                for i in range(int(L*150)):
                    k = (i+.5)/int(L*150)
                    q = np.array([np.interp(k, t, P[:, 0]), np.interp(k, t, P[:, 1])])
                    for s in (-1, 1):
                        b = a+s*(.95-.45*k)+g.normal(0, .10)
                        l = .085*(1-.45*k)*g.uniform(.8, 1.15)
                        e = q+l*np.array([math.sin(b), math.cos(b)])
                        n = np.array([math.cos(b), -math.sin(b)])*.0036
                        v = g.uniform(.55, .95)
                        poly([q-n, (q+e)/2-n, e, (q+e)/2+n, q+n], v)
            for y, l in ((.10, .30), (.22, .34), (.35, .33), (.48, .28), (.61, .22), (.73, .15)):
                for s in (-1, 1):
                    twig((.5, y+.03*(s > 0)), s*g.uniform(.85, 1.0), l*g.uniform(.92, 1.06), .004)
            twig((.5, .0), 0, .90, .009)
        return _png(*_paint(draw))

    def draw(poly):
        def leaf(p, a, L, W, v):
            t = np.linspace(0, 1, 16)
            w = W*np.sin(math.pi*t**.80)**.85*(1+.07*np.sin(t*34))
            c, s = math.cos(a), math.sin(a)
            bend = g.normal(0, .10)*L

            def at(u, x):
                x = x+bend*u*u
                return np.c_[p[0]+u*L*s+x*c, p[1]+u*L*c-x*s]
            poly(at(t, w*1.10+.0025)[:].tolist()+at(t, -w*1.10-.0025)[::-1].tolist(), v*.52)
            poly(at(t, w).tolist()+at(t, 0*w)[::-1].tolist(), v*.86)
            poly(at(t, 0*w).tolist()+at(t, -w)[::-1].tolist(), v)
            for k in np.linspace(.16, .82, 6):
                for q in (-1, 1):
                    e = np.interp(k+.13, t, w)*.86
                    A, B = at(np.array([k]), 0)[0], at(np.array([k+.13]), q*e)[0]
                    m = np.array([-(B-A)[1], (B-A)[0]])
                    m = m/np.linalg.norm(m)*.0011
                    poly([A-m, B, A+m], v*.70, False)
            poly(_stem(at(t[:15], 0*t[:15]), .0024, .0008), min(v*1.18, 1), False)
        t = np.linspace(0, 1, 14)
        main = np.c_[.5+.045*np.sin(t*4), t*.80]
        poly(_stem(main, .0085, .003), .40)
        tips = []
        for y, s, l in ((.10, 1, .46), (.17, -1, .47), (.32, 1, .41), (.41, -1, .40), (.56, 1, .27), (.64, -1, .25)):
            p = np.array([np.interp(y/.8, t, main[:, 0]), y])
            a = s*g.uniform(.88, 1.15)
            P = p+np.c_[np.sin(a-s*.30*t), np.cos(a-s*.30*t)]*(t*l)[:, None]
            poly(_stem(P, .0050, .0018), .42)
            for k in (.38, .66, .9):
                q = [np.interp(k, t, P[:, i]) for i in (0, 1)]
                for e in (-1, 1):
                    tips.append((q, a-s*.2+e*g.uniform(.65, 1.05)))
            tips.append((P[-1], a-s*.3))
        for k in np.linspace(.30, .96, 8):
            q = [np.interp(k, t, main[:, i]) for i in (0, 1)]
            tips += [(q, e*g.uniform(.5, .95)) for e in (-1, 1)]
        tips.append((main[-1], .05))
        for i in g.permutation(len(tips)):
            p, a = tips[i]
            L = g.uniform(.13, .175)
            leaf(p, a+g.normal(0, .12), L, L*g.uniform(.24, .30), g.uniform(.62, .98))
    return _png(*_paint(draw))


if __name__ == '__main__':
    kinds = 'wood bark brushed worn stone marble plaster brick shingle cloth leather fur scales coat grain smudge rubber pores glaze'.split()
    for k in kinds:
        print(k, *[len(jpeg(k, w)) for w in ('base', 'normal', 'orm')], np.round(mean(k), 2), round(mean_rough(k), 2))
    print('chips', len(chips()))
    import sys
    if len(sys.argv) > 1:
        Image.fromarray(np.vstack([np.hstack([pixels(k)[i][::2, ::2] for k in kinds]) for i in range(3)])).save(sys.argv[1])
