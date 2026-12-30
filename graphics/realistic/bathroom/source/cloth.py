"""Seamless cloth pictures drawn thread by thread: terry loops, waffle, plain weave and rib. Grey, tinted by the material."""
import numpy as np
from math import pi

N = 768


def soft(r, n, cells):
    """Smooth periodic noise, about -1 to 1."""
    f = np.fft.fft2(r.normal(size=(n, n)))
    k = np.hypot(*np.meshgrid(np.fft.fftfreq(n)*n, np.fft.fftfreq(n)*n))
    a = np.fft.ifft2(f*np.exp(-(k/cells)**2)).real
    return a/(2.2*a.std())


def slope(h, px):
    """Normal picture of a height field in metres, v up."""
    gx, gy = (np.roll(h, -1, 1)-np.roll(h, 1, 1))/(2*px), (np.roll(h, -1, 0)-np.roll(h, 1, 0))/(2*px)
    n = np.stack([-gx, -gy, np.ones_like(h)], 2)
    return n/np.linalg.norm(n, axis=2, keepdims=True)*.5+.5


def terry(seed=3, size=.042, pitch=.00118, long=.00088, wide=.00029):
    """Every loop is a short bent yarn that stands up, leans and lies over its neighbours."""
    r = np.random.default_rng(seed)
    n, k = N, N/size
    H, C = np.full((n, n), -.35), np.full((n, n), .70)
    m = int(round(size/pitch))
    w = int((long+wide)*k)+3
    gy, gx = np.mgrid[-w:w+1, -w:w+1]/k
    for q in r.permutation(m*m*5):
        i, j = q % m, q//m % m
        x, y = ((i+.5*(j % 2)+r.normal(0, .3))*size/m, (j+r.normal(0, .3)+.5*(q//(m*m)))*size/m)
        a, ln, bend = r.uniform(0, 2*pi), long*r.uniform(.7, 1.15), r.uniform(-.5, .5)
        u, v = gx*np.cos(a)+gy*np.sin(a), -gx*np.sin(a)+gy*np.cos(a)
        t = np.clip(u/ln, -1, 1)
        d = np.hypot(u-t*ln, v-bend*ln*(t*t-.4))/(wide*r.uniform(.85, 1.2))
        body = np.sqrt(np.clip(1-d*d, 0, 1))
        h = np.where(d < 1, (1-t*t)*r.uniform(.55, 1)+.3*body-.12*r.random(), -9)
        ply = .5+.5*np.sin((t*ln+.8*v)*2*pi/.00042+r.uniform(0, 6))
        c = (.72+.28*np.clip(h, 0, 1))*(.80+.20*body)*(.90+.10*ply)*r.uniform(.93, 1.05)
        px, py = int(x*k), int(y*k)
        yy, xx = (np.arange(py-w, py+w+1) % n)[:, None], (np.arange(px-w, px+w+1) % n)[None]
        up = h > H[yy, xx]
        H[yy, xx], C[yy, xx] = np.where(up, h, H[yy, xx]), np.where(up, c, C[yy, xx])
    return np.clip(C*1.1, 0, 1), slope(H*.00055, size/n), size


def weave(seed=5, size=.032, pitch=.00075, slub=.35):
    r = np.random.default_rng(seed)
    n, m = N, int(round(size/pitch/2))*2
    y, x = np.mgrid[0:n, 0:n]/n*m
    x, y = x+.22*soft(r, n, 9), y+.22*soft(r, n, 9)
    ix, iy = np.floor(x).astype(int) % m, np.floor(y).astype(int) % m
    fx, fy = x-np.floor(x), y-np.floor(y)
    long = np.array([np.interp(np.arange(n), np.linspace(0, n, 13), np.r_[(z := r.normal(size=12)), z[0]]) for _ in range(2*m)])
    X, Y = np.broadcast_to(np.arange(n), (n, n)), np.broadcast_to(np.arange(n)[:, None], (n, n))
    wa, we = .43+.06*slub*2*long[ix, Y], .43+.06*slub*2*long[m+iy, X]
    warp, weft = np.sqrt(np.clip(1-((fx-.5)/wa)**2, 0, 1)), np.sqrt(np.clip(1-((fy-.5)/we)**2, 0, 1))
    over = (ix+iy) % 2
    ha, he = warp*(.35+.65*np.sin(pi*fy))*over+warp*.25*(1-over), weft*(.35+.65*np.sin(pi*fx))*(1-over)+weft*.25*over
    top = ha > he
    h = np.where(top, ha, he)
    ply = np.where(top, np.sin(2*pi*(fy*1+fx*1.5)), np.sin(2*pi*(fx*1+fy*1.5)))
    tone = np.where(top, 1+.05*long[ix, Y], 1+.05*long[m+iy, X])
    return np.clip((.45+.55*h)*(.96+.04*ply)*tone, 0, 1), slope(h*.00016, size/n), size


def waffle(seed=6, size=.0432, cell=.0072):
    c, nm, _ = weave(seed, size, .0009)
    n, m = N, round(size/cell)
    y, x = np.mgrid[0:n, 0:n]/n*m
    wall = np.maximum(abs(np.cos(pi*x)), abs(np.cos(pi*y)))**1.6
    r = np.random.default_rng(seed)
    wall = np.clip(wall+.05*soft(r, n, 60), 0, 1)
    return np.clip((.62+.38*wall)*(.35+.65*c)*1.12, 0, 1), np.clip((slope(wall*.0016, size/n)-.5)+(nm-.5)*[.8, .8, 0]+.5, 0, 1), size


def rib(seed=7, size=.034, pitch=.0017):
    """The flat woven border of a towel: ribs across, fine threads along."""
    r = np.random.default_rng(seed)
    n, m = N, round(size/pitch)
    y, x = np.mgrid[0:n, 0:n]/n
    y = y+.0006*soft(r, n, 14)
    q = abs(np.sin(pi*y*m))**.7
    t = .5+.5*np.sin(2*pi*(x*96+.5*np.floor(y*m)))
    return np.clip(.62+.30*q+.08*t*q+.03*soft(r, n, 40), 0, 1), slope(q*.0003+t*q*.00005, size/n), size


KINDS = {'terry_cloth': terry, 'waffle_pique_cotton': waffle, 'rough_linen': weave, 'cotton_jersey': lambda: weave(9, .024, .00055, .15), 'rib': rib}
