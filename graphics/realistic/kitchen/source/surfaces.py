"""Materials, all synthesised here with numpy: metals, plastics, enamel, glass, wood and stone."""
import io
import numpy as np
from PIL import Image

N = 1024


def noise(seed, fx, fy=None, beta=1.0, n=N):
    """Tileable noise: a band of random spectrum. fx, fy are cut-off cycles per tile."""
    fy = fy or fx
    r = np.random.default_rng(seed)
    s = np.fft.rfft2(r.standard_normal((n, n)))
    y = np.fft.fftfreq(n)[:, None]*n; x = np.fft.rfftfreq(n)[None]*n
    d = np.sqrt((x/fx)**2+(y/fy)**2)
    a = np.fft.irfft2(s*np.exp(-d**2)*np.where(d > 0, 1/(d+.05)**(beta-1), 0), s=(n, n))
    return (a-a.mean())/a.std()


def normal(h, k):
    gx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))*k; gy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))*k
    v = np.stack([-gx, gy, np.ones_like(h)], -1)
    return v/np.linalg.norm(v, axis=-1, keepdims=True)*.5+.5


def relief(h, k):
    """A normal map that fills the 8-bit range, and the strength that brings it back to slope k.
    Faint relief stored directly falls into a few steps and shows as speckle in reflections."""
    s = float(np.std(np.roll(h, -1, 1)-np.roll(h, 1, 1)))*k
    g = max(1, .16/max(s, 1e-6)); return normal(h, k*g), round(1/g, 5)


def smudge(seed):
    """Finger smears and wipe marks as a 0..1 map, mostly empty."""
    a = np.clip(noise(seed, 5)-.7, 0, None); b = np.clip(noise(seed+1, 40, 6)*.5+.5, 0, 1.5)
    return np.clip(a*b*.8, 0, 1)


def save(arr, name, size=1024):
    """Encode a 0..1 map; returns (name, bytes)."""
    im = Image.fromarray(np.clip(arr*255+.5, 0, 255).astype('uint8'))
    if im.width > size: im = im.resize((size, size), Image.LANCZOS)
    f = io.BytesIO(); im.save(f, 'JPEG', quality=88 if 'nor' in name else 82, subsampling=0 if 'nor' in name else 2)
    return name, f.getvalue()


_maps = {}


def maps(kind):
    """(roughness 0..1, normal rgb, tile mm) for a synthesised finish, v along the grain."""
    if kind in _maps: return _maps[kind]
    if kind == 'brushed':
        s = noise(1, 480, 1.6)*.85+noise(2, 200, 1)*.15
        r = .27+.022*s+.008*smudge(5); n = relief(s, .013); t = 300
    elif kind == 'polished':
        r = .07+.03*smudge(8)+.012*noise(9, 90); n = relief(noise(10, 6), .02); t = 300
    elif kind == 'satin':
        r = .33+.012*noise(12, 200)+.035*smudge(13); n = relief(noise(14, 200), .003); t = 180
    elif kind == 'gloss':
        r = .13+.03*smudge(15)+.012*noise(16, 60); n = relief(noise(17, 28), .035); t = 300
    elif kind == 'lacquer':
        r = .36+.012*noise(18, 5)+.02*smudge(19)+.02*noise(20, 200); n = relief(noise(21, 90), .022); t = 350
    elif kind == 'grain':
        h = np.clip(noise(22, 85, beta=.6), -1.2, 1.6); r = .52+.05*h+.06*smudge(23); n = relief(h, .11); t = 60
    elif kind == 'rubber':
        r = .78+.05*noise(24, 120); n = relief(noise(25, 160), .07); t = 60
    elif kind == 'iron':
        h = noise(26, 120)*.7+noise(27, 45)*.5; r = .66+.07*h; n = relief(h, .16); t = 90
    elif kind == 'glass':
        r = .035+.05*smudge(28)+.004*noise(29, 100); n = None; t = 320
    elif kind == 'mesh':
        y, x = np.mgrid[0:N, 0:N]/N*24*2*np.pi
        h = np.sin(x)*np.sin(y); r = .35-.1*h; n = relief(h, 2.2); t = 40
    elif kind == 'fireclay':
        r = .10+.025*smudge(30)+.015*noise(31, 30); n = relief(noise(32, 14), .035); t = 400
    elif kind == 'composite':
        h = noise(33, 260); r = .55+.05*h; n = relief(h, .06); t = 150
    _maps[kind] = (np.clip(r, .02, 1), n, t)
    return _maps[kind]


def srgb(h):
    c = np.array([int(h[i:i+2], 16) for i in (1, 3, 5)])/255
    return np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4)


# name: (finish, colour, metallic, extra)
M = {
    'steel': ('brushed', '#cbcbca', 1), 'steel-dark': ('brushed', '#6a6a6c', 1), 'steel-bright': ('polished', '#cfcecb', 1),
    'chrome': ('polished', '#dcdddf', 1), 'nickel': ('satin', '#b9b3aa', 1), 'brass': ('satin', '#e2ca9c', 1), 'copper': ('polished', '#d08a68', 1),
    'black-steel': ('brushed', '#3a3a3c', 1), 'zinc': ('satin', '#a7abad', 1), 'aluminium': ('satin', '#c9cacb', 1), 'filter-mesh': ('mesh', '#b4b5b6', 1),
    'white-enamel': ('gloss', '#e9e9e6', 0), 'oven-enamel': ('gloss', '#23262b', 0), 'black-enamel': ('gloss', '#101012', 0), 'fireclay': ('fireclay', '#efeeea', 0),
    'cream-enamel': ('gloss', '#e6dcc0', 0), 'sage-enamel': ('gloss', '#93a794', 0), 'red-enamel': ('gloss', '#8e1c1a', 0), 'blue-enamel': ('gloss', '#7f9fae', 0),
    'white-plastic': ('grain', '#e4e4e1', 0), 'grey-plastic': ('grain', '#8b8d8f', 0), 'dark-plastic': ('grain', '#2a2b2d', 0), 'black-plastic': ('grain', '#131314', 0),
    'gloss-black': ('gloss', '#0b0b0c', 0), 'gloss-white': ('gloss', '#ececea', 0), 'liner': ('satin', '#e9ebeb', 0), 'black-gap': ('rubber', '#050505', 0),
    'rubber': ('rubber', '#1a1a1b', 0), 'grey-rubber': ('rubber', '#6f7072', 0), 'silicone': ('rubber', '#d9d9d6', 0), 'cast-iron': ('iron', '#1b1b1c', 0),
    'lacquer-white': ('lacquer', '#e6e4de', 0), 'lacquer-navy': ('lacquer', '#26344a', 0), 'lacquer-green': ('lacquer', '#47564a', 0), 'lacquer-grey': ('lacquer', '#8d9090', 0),
    'carcass': ('lacquer', '#e8e7e3', 0), 'granite-sink': ('composite', '#2c2d2f', 0), 'ceran': ('glass', '#070708', 0), 'black-glass': ('glass', '#08090a', 0),
    'coffee': ('glass', '#160904', 0), 'black-metal': ('lacquer', '#161617', 0), 'foil-red': ('satin', '#7a1420', 1), 'foil-gold': ('satin', '#b8924a', 1), 'foil-black': ('satin', '#1c1c1e', 1),
    'bottle-green': ('glass', '#0f1c0e', 0), 'bottle-dark': ('glass', '#120b07', 0),
    'mica': ('lacquer', '#c9bfa6', 0), 'copper-pipe': ('satin', '#b8734f', 1),
}
# clear materials: colour, alpha, roughness
CLEAR = {'glass': ('#f4f8f7', .16), 'oven-glass': ('#0c0d0e', .4), 'tint-glass': ('#0c1011', .2), 'clear-plastic': ('#eef3f4', .22), 'jug-plastic': ('#dfe6e9', .5), 'water': ('#bcd2d8', .25), }
GLOW = {'lamp': ('#ffe2b8', 6.), 'led-white': ('#f3f6ff', 14.), 'led-blue': ('#5fb8ff', 4.), 'led-red': ('#ff3a22', 4.), 'led-green': ('#5cff8a', 3.), 'ember': ('#ff4a12', 5.)}


def _warp(a, dx, dy):
    """Resample a periodic field at shifted places (dx, dy in pixels)."""
    y, x = np.mgrid[0:N, 0:N]; x = x+dx; y = y+dy; i, j = np.floor(y).astype(int), np.floor(x).astype(int); f, g = y-i, x-j
    p = lambda i, j: a[i % N, j % N]
    return (p(i, j)*(1-g)+p(i, j+1)*g)*(1-f)+(p(i+1, j)*(1-g)+p(i+1, j+1)*g)*f


def _mix(t, *stops):
    """Colour ramp through sRGB hex stops."""
    c = np.array([[int(h[i:i+2], 16)/255 for i in (1, 3, 5)] for h in stops]); q = np.linspace(0, 1, len(c))
    return np.stack([np.interp(np.clip(t, 0, 1), q, c[:, k]) for k in range(3)], -1)


def wood(seed, stops, leaves=4, ring=6.5, pore=.6, tile=620, butt=0, contrast=.30, tone=.10):
    """Sawn timber, grain along v. Each leaf is a flat cut through a log: rings seen as long arches in the
    middle and straight lines at the sides, with open pores crowded into the early wood of every ring."""
    r = np.random.default_rng(seed); y, x = np.mgrid[0:N, 0:N]/N
    k = np.minimum((x*leaves).astype(int), leaves-1); fx = x*leaves-k
    rows = max(butt, 1); stag = r.random(leaves) if butt else np.zeros(leaves)
    yy = (y+stag[k]) % 1; row = np.minimum((yy*rows).astype(int), rows-1); id = k*rows+row; m = leaves*rows
    w = tile/leaves
    mid = (r.uniform(.25, .75, m) if not butt else r.uniform(-1.6, 2.6, m))[id]
    near = r.uniform(4, 16, m)[id]; deep = r.uniform(34, 80, m)[id]; ph = r.random(m)[id]; flip = r.choice((-1, 1), m)[id]
    u = (fx-mid)*w+noise(seed+1, 3, 1.2)*5+noise(seed+2, 9, 2)*1.4
    d = near+(deep-near)*(.5+.5*np.cos(2*np.pi*(flip*y+ph)))**1.25+noise(seed+3, 4, 3)*4.5+noise(seed+11, 8, 9)*1.0
    q = np.sqrt(u*u*.55+d*d)/ring+noise(seed+4, 3, 1.5)*.25
    q = q+.38*np.sin(q*1.7+ph*9)+.5*np.sin(q*.63+ph*5); f = q-np.floor(q); dark = .55+.45*np.sin(np.floor(q)*2.4+ph*6)
    early = np.exp(-(f/.20)**2)+np.exp(-((1-f)/.06)**2)                 # sharp ring edge, soft fade
    fib = noise(seed+6, 340, 4)*.55+noise(seed+7, 120, 2)*.45
    p = np.clip(noise(seed+8, 430, 13, beta=.8)-1.35+.85*early, 0, 1.1)*pore
    fleck = np.clip(noise(seed+9, 60, 26)-2.1, 0, .6)
    t = .66-contrast*early*.62*dark+.05*fib+.05*noise(seed+10, 4, 1.2)+(r.random(m)[id]-.5)*tone*2+.10*fleck
    h = -p*1.3+.10*fib
    if leaves > 1:
        e = np.minimum(fx, 1-fx)*N/leaves; seam = np.clip(1-e/(1.4 if butt else .9), 0, 1)*(.45 if butt else .16)
        if butt: g = yy*rows-row; e2 = np.minimum(g, 1-g)*N/rows; seam = np.maximum(seam, np.clip(1-e2/1.4, 0, 1)*.45)
        t = t-seam; h = h-seam*1.2
    c = _mix(t, *stops)*(1-.50*np.clip(p, 0, 1))[..., None]
    return c, h, np.clip(.38+.05*early+.14*p+.015*fib, .2, .9)


def marble(seed=70):
    """White marble: soft grey drifts and broken diagonal veins of uneven width."""
    y, x = np.mgrid[0:N, 0:N]
    lean = lambda a: a[y, (x+y) % N]
    fine = noise(seed+9, 60, beta=1.7)
    def veins(s, fx, fy, amp, sharp):
        a = _warp(lean(noise(s, fx, fy)), (noise(s+1, 3)*40+noise(s+2, 14, beta=1.5)*9+fine*2.5), noise(s+3, 3)*40+noise(s+4, 14, beta=1.5)*9)
        w = np.exp(noise(s+5, 5)*.6); return np.exp(-np.abs(a)*sharp*w)*np.clip(amp*(.35+noise(s+6, 4)*.75), 0, 1)
    broad = veins(seed, 2.6, 1.2, .55, 5); main = veins(seed, 2.6, 1.2, .75, 30); second = veins(seed+20, 6, 2.6, .5, 26); hair = veins(seed+40, 13, 6, .45, 24)
    t = .05+.05*noise(seed+8, 6, beta=1.6)+.030*fine+broad*.42+main*.55+second*.42+hair*.30
    return _mix(np.clip(t, 0, 1), '#f1f0ed', '#d5d5d5', '#a4a7ab', '#74777c'), np.zeros((N, N)), np.full((N, N), .12)+.03*np.clip(t, 0, 1)


def granite(seed=90, stops=('#0c0c0d', '#1b1b1d', '#3a3a3c', '#8b8782', '#c9c4bb')):
    a = noise(seed, 150, beta=.7); b = noise(seed+1, 90, beta=.7); c = noise(seed+2, 40)
    t = .22+.10*a+.05*c+np.clip(b-1.25, 0, 1)*.9
    return _mix(t, *stops), np.zeros((N, N)), np.full((N, N), .10)+.02*(a > 1)


def terrazzo(seed=110):
    r = np.random.default_rng(seed); g = 34; pts = (np.stack(np.mgrid[0:g, 0:g], -1)+r.random((g, g, 2)))/g
    y, x = np.mgrid[0:N, 0:N]/N; i, j = (y*g).astype(int), (x*g).astype(int)
    d1 = np.full((N, N), 9.); d2 = d1.copy(); who = np.zeros((N, N), int)
    for di in range(-2, 3):
        for dj in range(-2, 3):
            q = pts[(i+di) % g, (j+dj) % g]; dy = np.abs(q[..., 0]-y); dx = np.abs(q[..., 1]-x); d = np.hypot(np.minimum(dy, 1-dy), np.minimum(dx, 1-dx))
            n = d < d1; d2 = np.where(n, d1, np.minimum(d2, d)); who = np.where(n, ((i+di) % g)*g+(j+dj) % g, who); d1 = np.where(n, d, d1)
    size = r.random(g*g)[who]; chip = (d2-d1)*g > .10+.5*size
    pal = np.array([_mix(np.array(0.), h) if 0 else [int(h[k:k+2], 16)/255 for k in (1, 3, 5)] for h in ('#b9a48c', '#8c8780', '#5b5a58', '#d8cfc0', '#a8785c', '#efece6')])
    base = np.array([.83, .82, .79])+noise(seed+1, 120)[..., None]*.012
    c = np.where(chip[..., None], pal[r.integers(0, 6, g*g)[who]]+noise(seed+2, 60)[..., None]*.02, base)
    return c, np.zeros((N, N)), np.full((N, N), .16)


OAK = ('#8a6238', '#b48b5c', '#c9a577', '#dcbf96'); WALNUT = ('#23140c', '#472c1c', '#6b4730', '#8d6649')
# name: (builder, tile mm, relief)
GROWN = {
    'oak': (lambda: wood(40, OAK), 620, .06), 'oak-dark': (lambda: wood(47, ('#3c2514', '#6b4526', '#8f6239', '#a87a4c')), 620, .06),
    'walnut': (lambda: wood(54, WALNUT, 4, 8, .35, contrast=.34, tone=.12), 620, .05), 'butcher-block': (lambda: wood(61, OAK, 14, 4.5, .5, butt=2, contrast=.30, tone=.17), 620, .07),
    'marble': (marble, 1150, 0), 'granite': (granite, 520, 0), 'terrazzo': (terrazzo, 700, 0),
}


def tile(name):
    if name in GROWN: return GROWN[name][1]
    return maps(M[name][0])[2] if name in M else 300


def _orm(rough, metal, name):
    a = np.stack([np.ones_like(rough), rough, np.full_like(rough, metal)], -1)
    return save(a, name+'_orm', 1024 if name.startswith(('brushed', 'iron', 'mesh')) else 512)


def make(name):
    """The glTF description of a named material."""
    if name in M:
        kind, col, metal = M[name]
        r, n, _ = maps(kind)
        s = dict(color=srgb(col), metal=metal, orm=_orm(r, metal, kind+('-m' if metal else '')))
        if n is not None: s['nor'] = save(n[0], kind+'_nor', 512); s['bump'] = n[1]
        return s
    if name in GROWN:
        c, h, r = GROWN[name][0]()
        s = dict(color=(1, 1, 1), col=save(c, name+'_col'), orm=_orm(r+.05*smudge(5), 0, name))
        if GROWN[name][2]: n, s['bump'] = relief(h, GROWN[name][2]*6); s['nor'] = save(n, name+'_nor', 1024)
        return s
    if name in CLEAR:
        col, a = CLEAR[name]
        return dict(color=srgb(col), rough=.03, clear=True, ghost=True) if name != 'tint-glass' and a < .25 else dict(color=srgb(col), rough=.03, alpha=a, blend=True, ghost=True)
    col, k = GLOW[name]
    return dict(color=srgb(col), rough=.4, emit=srgb(col), glow=k, ghost=True)


def decal(name, img, glow=0, rough=.35):
    f = io.BytesIO(); img.convert('RGBA').save(f, 'PNG', optimize=True)
    s = dict(color=(1, 1, 1), rough=rough, col=(name, f.getvalue()), ghost=True)
    if img.mode == 'RGBA' and img.getextrema()[3][0] < 255: s['blend'] = True
    if glow: s['glow'] = glow
    return s
