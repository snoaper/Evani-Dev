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
         'cloth': .015, 'scales': .03, 'pores': .02}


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


if __name__ == '__main__':
    kinds = 'wood bark brushed worn stone marble plaster brick shingle cloth leather fur scales coat grain smudge rubber pores glaze'.split()
    for k in kinds:
        print(k, *[len(jpeg(k, w)) for w in ('base', 'normal', 'orm')], np.round(mean(k), 2), round(mean_rough(k), 2))
    print('chips', len(chips()))
    import sys
    if len(sys.argv) > 1:
        Image.fromarray(np.vstack([np.hstack([pixels(k)[i][::2, ::2] for k in kinds]) for i in range(3)])).save(sys.argv[1])
