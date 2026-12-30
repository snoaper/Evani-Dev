"""Small-step cloth solver: stretch, shear and bend links, sewn-in fill limits, air pressure, friction and self-contact."""
import math

import numba as nb
import numpy as np
from scipy.spatial import cKDTree

H = .0125


def field(lo, hi, solids):
    """Signed distance grid of the solids. Each solid is (points, normals) sampled over its skin."""
    n = np.ceil((hi-lo)/H).astype(int)+1
    g = np.full(n, .08, np.float32)
    for p, q in solids:
        a = np.maximum(np.floor((p.min(0)-.05-lo)/H), 0).astype(int)
        b = np.minimum(np.ceil((p.max(0)+.05-lo)/H)+1, n).astype(int)
        if np.any(b <= a):
            continue
        ax = [lo[i]+H*np.arange(a[i], b[i]) for i in range(3)]
        c = np.stack(np.meshgrid(*ax, indexing='ij'), -1).reshape(-1, 3)
        d, i = cKDTree(p).query(c, k=4, distance_upper_bound=.07, workers=1)
        ok = d[:, 0] < .07
        i, d, c = i[ok], d[ok], c[ok]
        i = np.where(np.isfinite(d), i, i[:, :1])
        v = c[:, None]-p[i]
        w = 1/(np.sum(v*v, 2)+1e-5)
        s = np.sum(np.sum(v*q[i], 2)*w, 1)/w.sum(1)
        out = np.where(s > 0, np.maximum(s, np.minimum(d[:, 0], s*2)), s)
        full = np.full(ok.shape, .08, np.float32)
        full[ok] = out
        blk = g[a[0]:b[0], a[1]:b[1], a[2]:b[2]]
        np.minimum(blk, full.reshape(blk.shape), out=blk)
    return g


@nb.njit(cache=True, fastmath=True)
def _sample(g, x, y, z):
    i, j, k = int(x), int(y), int(z)
    if x < 0 or y < 0 or z < 0 or i >= g.shape[0]-1 or j >= g.shape[1]-1 or k >= g.shape[2]-1:
        return .08
    a, b, c = x-i, y-j, z-k
    return ((g[i, j, k]*(1-a)+g[i+1, j, k]*a)*(1-b)+(g[i, j+1, k]*(1-a)+g[i+1, j+1, k]*a)*b)*(1-c) \
        + ((g[i, j, k+1]*(1-a)+g[i+1, j, k+1]*a)*(1-b)+(g[i, j+1, k+1]*(1-a)+g[i+1, j+1, k+1]*a)*b)*c


@nb.njit(cache=True, fastmath=True)
def solve(x, w, E, rest, comp, T, tmax, F, press, g, lo, h, gap, mu, steps, dt, drag, grav, rs, x0, contact):
    n = len(x)
    v = np.zeros((n, 3))
    p = np.empty((n, 3))
    nrm = np.empty((n, 3))
    size = 1
    while size < 2*n:
        size *= 2
    head = np.empty(size, np.int64)
    nxt = np.empty(n, np.int64)
    key = np.empty((n, 3), np.int64)
    for s in range(steps):
        ramp = min(1., s/60)
        if press > 0:
            nrm[:] = 0
            for t in range(len(F)):
                a, b, c = F[t]
                ux, uy, uz = x[b, 0]-x[a, 0], x[b, 1]-x[a, 1], x[b, 2]-x[a, 2]
                vx, vy, vz = x[c, 0]-x[a, 0], x[c, 1]-x[a, 1], x[c, 2]-x[a, 2]
                nx, ny, nz = uy*vz-uz*vy, uz*vx-ux*vz, ux*vy-uy*vx
                for q in (a, b, c):
                    nrm[q, 0] += nx
                    nrm[q, 1] += ny
                    nrm[q, 2] += nz
        for i in range(n):
            if press > 0:
                l = math.sqrt(nrm[i, 0]**2+nrm[i, 1]**2+nrm[i, 2]**2)+1e-12
                f = press*ramp*dt/l
                v[i, 0] += nrm[i, 0]*f
                v[i, 1] += nrm[i, 1]*f
                v[i, 2] += nrm[i, 2]*f
            v[i, 2] -= grav*dt
            l = math.sqrt(v[i, 0]**2+v[i, 1]**2+v[i, 2]**2)
            k = drag*min(1., .5*h/dt/(l+1e-9))*w[i]
            for a in range(3):
                v[i, a] *= k
                p[i, a] = x[i, a]
                x[i, a] += v[i, a]*dt
        fwd = s % 2 == 0
        m = len(E)
        for e0 in range(m):
            e = e0 if fwd else m-1-e0
            i, j = E[e]
            dx, dy, dz = x[j, 0]-x[i, 0], x[j, 1]-x[i, 1], x[j, 2]-x[i, 2]
            l = math.sqrt(dx*dx+dy*dy+dz*dz)+1e-12
            ws = w[i]+w[j]
            if ws == 0:
                continue
            k = (l-rest[e])/l/(ws+comp[e])
            x[i, 0] += dx*k*w[i]
            x[i, 1] += dy*k*w[i]
            x[i, 2] += dz*k*w[i]
            x[j, 0] -= dx*k*w[j]
            x[j, 1] -= dy*k*w[j]
            x[j, 2] -= dz*k*w[j]
        for e in range(len(T)):
            i, j = T[e]
            dx, dy, dz = x[j, 0]-x[i, 0], x[j, 1]-x[i, 1], x[j, 2]-x[i, 2]
            l = math.sqrt(dx*dx+dy*dy+dz*dz)+1e-12
            if l > tmax[e]:
                k = (l-tmax[e])/l*.5
                x[i, 0] += dx*k
                x[i, 1] += dy*k
                x[i, 2] += dz*k
                x[j, 0] -= dx*k
                x[j, 1] -= dy*k
                x[j, 2] -= dz*k
        if rs > 0 and s % 3 == 0:
            head[:] = -1
            for i in range(n):
                a, b, c = int(math.floor(x[i, 0]/rs)), int(math.floor(x[i, 1]/rs)), int(math.floor(x[i, 2]/rs))
                key[i, 0], key[i, 1], key[i, 2] = a, b, c
                q = (a*73856093 ^ b*19349663 ^ c*83492791) & (size-1)
                nxt[i] = head[q]
                head[q] = i
            for i in range(n):
                for a in range(-1, 2):
                    for b in range(-1, 2):
                        for c in range(-1, 2):
                            ka, kb, kc = key[i, 0]+a, key[i, 1]+b, key[i, 2]+c
                            j = head[(ka*73856093 ^ kb*19349663 ^ kc*83492791) & (size-1)]
                            while j >= 0:
                                if j > i and key[j, 0] == ka and key[j, 1] == kb and key[j, 2] == kc:
                                    dx, dy, dz = x[j, 0]-x[i, 0], x[j, 1]-x[i, 1], x[j, 2]-x[i, 2]
                                    d2 = dx*dx+dy*dy+dz*dz
                                    if d2 < rs*rs:
                                        r0 = math.sqrt((x0[i, 0]-x0[j, 0])**2+(x0[i, 1]-x0[j, 1])**2+(x0[i, 2]-x0[j, 2])**2)
                                        lim = min(rs, r0*.9)
                                        l = math.sqrt(d2)+1e-9
                                        if l < lim:
                                            k = (lim-l)/l*.5
                                            for q in range(3):
                                                d = (x[j, q]-x[i, q])*k
                                                x[i, q] -= d
                                                x[j, q] += d
                                            for q in range(3):
                                                d = ((x[j, q]-p[j, q])-(x[i, q]-p[i, q]))*.15
                                                x[i, q] += d
                                                x[j, q] -= d
                                j = nxt[j]
        for i in range(n):
            if w[i] == 0:
                continue
            a, b, c = (x[i, 0]-lo[0])/h, (x[i, 1]-lo[1])/h, (x[i, 2]-lo[2])/h
            d = _sample(g, a, b, c)-gap
            hit = 0.
            nx = ny = nz = 0.
            if d < 0:
                e = .5
                nx = _sample(g, a+e, b, c)-_sample(g, a-e, b, c)
                ny = _sample(g, a, b+e, c)-_sample(g, a, b-e, c)
                nz = _sample(g, a, b, c+e)-_sample(g, a, b, c-e)
                l = math.sqrt(nx*nx+ny*ny+nz*nz)+1e-9
                nx, ny, nz = nx/l, ny/l, nz/l
                hit = min(-d, .5*h)
                x[i, 0] += nx*hit
                x[i, 1] += ny*hit
                x[i, 2] += nz*hit
            if x[i, 2] < gap:
                nx, ny, nz, hit = 0., 0., 1., max(hit, gap-x[i, 2])
                x[i, 2] = gap
            if hit > 0:
                dx, dy, dz = x[i, 0]-p[i, 0], x[i, 1]-p[i, 1], x[i, 2]-p[i, 2]
                q = dx*nx+dy*ny+dz*nz
                dx, dy, dz = dx-q*nx, dy-q*ny, dz-q*nz
                l = math.sqrt(dx*dx+dy*dy+dz*dz)+1e-12
                k = min(1., (mu*hit+.00002)/l)
                x[i, 0] -= dx*k
                x[i, 1] -= dy*k
                x[i, 2] -= dz*k
        for i in range(n):
            for a in range(3):
                v[i, a] = (x[i, a]-p[i, a])/dt
    return x


def links(uv, quads, bend, seams=()):
    """Edges, both diagonals and two-step bend links of a quad mesh, with flat lengths from `uv` (per quad corner, metres)."""
    q = quads
    e = np.concatenate([q[:, [0, 1]], q[:, [1, 2]], q[:, [2, 3]], q[:, [3, 0]]])
    L = np.concatenate([np.linalg.norm(uv[:, a]-uv[:, b], axis=1) for a, b in ((0, 1), (1, 2), (2, 3), (3, 0))])
    d = np.concatenate([q[:, [0, 2]], q[:, [1, 3]]])
    D = np.concatenate([np.linalg.norm(uv[:, 0]-uv[:, 2], axis=1), np.linalg.norm(uv[:, 1]-uv[:, 3], axis=1)])
    key = np.sort(e, 1)
    _, first = np.unique(key, axis=0, return_index=True)
    return e[first], L[first], d, D
