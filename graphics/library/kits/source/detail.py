"""Tileable greyscale detail and normal maps shared by the kits. Colour comes from the material."""
import functools
import io
import math

import numpy as np
from PIL import Image

N = 256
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
        w = noise(1, 1, 3)
        rings = .5+.5*np.sin(math.tau*(Y*9+2.2*w))
        g = noise(2, 2, 60, 1.2)
        h = .45*rings+.55*g
        return h, .62+.25*rings*.8+.2*(g-.5), 1.2
    if kind == 'bark':
        r = np.abs(noise(3, 2, 9)-.5)*2
        h = np.clip(r*1.5, 0, 1)*.8+.2*noise(4, 12, 20)
        return h, .5+.5*h, 5
    if kind == 'brushed':
        h = noise(5, 1.5, 70, .8)
        return h, .9+.1*h, .35
    if kind == 'worn':
        h = noise(6, 4, 4, 1.6)
        s = noise(7, 24, 24, 1)
        return .6*h+.4*s, np.clip(.72+.4*(h-.35)+.1*(s-.5), 0, 1), .8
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
    raise KeyError(kind)


@functools.lru_cache(None)
def pixels(kind):
    h, a, k = height(kind)
    dx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))/2*k*4
    dy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))/2*k*4
    n = np.dstack([-dx, dy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=2)[..., None]
    base = np.repeat(np.clip(a, 0, 1)[..., None], 3, 2)
    return np.uint8(np.round(base*255)), np.uint8(np.round((n*.5+.5)*255))


@functools.lru_cache(None)
def mean(kind):
    b = pixels(kind)[0][..., 0]/255
    return float((b**2.2).mean())


@functools.lru_cache(None)
def jpeg(kind, which):
    out = io.BytesIO()
    im = Image.fromarray(pixels(kind)[which == 'normal'])
    im.save(out, 'JPEG', quality=60 if which == 'base' else 50, optimize=True, subsampling=2 if which == 'base' else 0)
    return out.getvalue()


if __name__ == '__main__':
    kinds = 'wood bark brushed worn stone marble plaster brick shingle cloth leather fur scales'.split()
    for k in kinds:
        print(k, len(jpeg(k, 'base')), len(jpeg(k, 'normal')), round(mean(k), 2))
    import sys
    if len(sys.argv) > 1:
        Image.fromarray(np.vstack([np.hstack([pixels(k)[i] for k in kinds[:7]]) for i in (0, 1)] +
                        [np.hstack([pixels(k)[i] for k in kinds[7:]]+[pixels('wood')[0]]) for i in (0, 1)])).save(sys.argv[1])
