"""Surfaces shared by several kitchen models."""
from forge import *

MODELS = {}
def model(title, tags):
    def add(fn): MODELS[fn.__name__.replace('_', '-')] = (fn, title, tags); return fn
    return add

def turned(n, f=2600, wander=.25):
    """Fine rings left by spinning or polishing a round part."""
    x, y, z = n.xyz(n.lc); r = (x * x + y * y) ** .5
    return n.noise(f, 2, .6, at=n.vec(r + n.noise(9, 2) * .001 * wander, x * .012, z), w=1.0)

def scuffs(n, scale=90, width=.012):
    """Thin random scratches, 0..1."""
    a = n.noise(scale, 1, .5, at=n.stretch(n.lc, .06, 1, .5), w=2.0); b = n.noise(scale * 1.6, 1, .5, at=n.stretch(n.lc, 1, .05, .5), w=7.0)
    s = (1 - (a - .5).abs().step(0.0, width)) + (1 - (b - .5).abs().step(0.0, width * .8))
    return s.clamp() * n.noise(30, 3, .6, w=5.0).step(.45, .62)

def grime(n, dist=.006): return (1 - n.cavity(dist)).step(.25, .8)

def metal(name, light, dark, rough, streak=.12, spot=.08, height=.00001, ring=True, heat=0):
    def fn(n):
        g = turned(n) if ring else n.noise(1700, 3, .6, at=n.stretch(n.lc, .03, 1, 1))
        big = n.noise(22, 5, .65); sc = scuffs(n); d = grime(n, .004)
        c = n.mix(light, dark, big.step(.3, .8) * .25 + d * .5)
        if heat:
            t = n.attr('heat') * (big + .35); c = n.mix(c, n.ramp(t, (0, light), (.4, '#c9a15a'), (.62, '#8c5a4a'), (.8, '#5a5f86'), (1, '#6f7b80')), t.step(.1, .7) * heat)
        smear = n.noise(48, 5, .7, .8, w=11.0).step(.52, .75)
        return dict(color=c, rough=rough + (g - .5) * streak + smear * spot + sc * .1 + d * .12, metal=1.0, height=g * height - sc * .000012 if height else None)
    fn.__name__ = name; return material(fn)

metal('steel_brushed', '#cfccc7', '#b3afa9', .19, .14, .05, .000005, heat=.35)
metal('steel_polished', '#d2d0cc', '#b9b6b1', .10, .03, .09, 0)
metal('steel_flat', '#c8c5c0', '#a9a59f', .22, .14, .05, 0, ring=False)
metal('steel_mirror', '#d6d4d0', '#c2bfba', .09, .03, .08, 0, ring=False)
metal('aluminium', '#cfcfce', '#aeadab', .36, .10, .08, .000008)
metal('brass', '#d9b264', '#9c7434', .20, .08, .12, .000004)

@material
def copper(n):
    g = turned(n); big = n.noise(18, 5, .65); t = n.noise(34, 5, .65, .8, w=3.0); d = grime(n)
    c = n.mix('#e29a74', '#b8653f', big.step(.3, .75)); c = n.mix(c, '#7a3b26', t.step(.5, .85) * .55 + d * .6)
    return dict(color=c, rough=.17 + (g - .5) * .08 + t.step(.45, .8) * .16 + d * .15, metal=1.0, height=g * .000006 - scuffs(n) * .00001)

@material
def black_plastic(n):
    g = n.noise(2200, 2)
    return dict(color=n.mix('#141414', '#232222', n.noise(30, 4)), rough=.42 + (g - .5) * .16 + n.noise(45, 4).step(.5, .7) * .08, height=g * .00005)

@material
def silicone_black(n):
    return dict(color=n.mix('#161617', '#212122', n.noise(60, 4)), rough=.62 + n.noise(70, 4) * .1, height=n.noise(1500, 2) * .00002)

@material
def nonstick(n):
    g = turned(n, 1500); f = n.voro(2600); sc = scuffs(n, 60, .008)
    return dict(color=n.mix(n.mix('#17181a', '#26272a', n.noise(24, 4)), '#5b5c60', (1 - f.step(.06, .16)) * .35 + sc * .25), rough=.33 + (g - .5) * .1 + sc * .15, metal=0.0, height=g * .00003 - sc * .00002)

def wood(name, light, mid, dark, ring=170, rough=.5, pore=.5, sheen=.0):
    """Wood whose grain runs along local x."""
    def fn(n):
        use = n.attr('used'); dust = n.attr('dust')
        p = n.lc; q = n.shift(p, n.vec(0, n.var * .4, n.var * .23)); x, y, z = n.xyz(q)
        wob = n.noise(9, 3, .5, at=n.stretch(q, .35, 1, 1)) * .030 + n.noise(60, 2, .5, at=n.stretch(q, .1, 1, 1)) * .0016
        r = ((y + .035) * (y + .035) + (z - .05) * (z - .05)) ** .5 + wob
        band = (r * ring * 6.283).sin() * .5 + .5; band = band ** 1.7
        fib = n.noise(1500, 4, .65, at=n.stretch(q, .025, 1, 1)); big = n.noise(14, 3, at=n.stretch(q, .3, 1, 1))
        po = n.noise(2300, 1, at=n.stretch(q, .018, 1, 1), w=5.0).step(.64, .72)
        t = band * .5 + (fib - .5) * .7 + (big - .5) * .7 + .28
        c = n.ramp(t, (.08, light), (.5, mid), (.95, dark)); c = n.tint(c, 1 - po * .35 * pore)
        d = grime(n, .005); c = n.tint(c, 1 - d * .4)
        st = (use + (big - .5) * .9 + (n.noise(70, 4, .7) - .5) * .7).step(.35, 1.0); c = n.mix(c, n.tint(c, .42), st * .8)
        fl = (dust + (n.noise(600, 4, .75) - .5) * 1.5 + (n.noise(24, 4) - .5) * 1.4).step(.45, .9); c = n.mix(c, '#efe8da', fl * .75)
        return dict(color=c, rough=rough + fl * .3 + (fib - .5) * .2 + po * .1 - sheen * band * .05, height=fib * .00010 - po * .00012 * pore + band * .00003)
    fn.__name__ = name; return material(fn)

wood('beech', '#d9b383', '#c4935f', '#a5723f', 160, .56, .7)
wood('olive_wood', '#cfa46a', '#a37240', '#5d3a1d', 210, .42, .3)
wood('walnut', '#8a5f40', '#65412a', '#3c2417', 140, .42, .9)
wood('maple', '#e2c497', '#d2ab76', '#b9895a', 110, .48, .25)
wood('dark_handle', '#3a2a22', '#2a1d18', '#170f0c', 200, .4, .6)

def glaze(name, base, tint2, rough=.12, speck=None, rim=None, crackle=0, wave=.00025):
    """Glazed ceramic: slightly uneven gloss, thin at the edges, optional iron specks."""
    def fn(n):
        big = n.noise(16, 4); c = n.mix(base, tint2, big.step(.3, .72)); h = n.noise(38, 2) * wave
        if speck:
            v = n.voro(260); k = (1 - v.step(.05, .17)) * n.voro(260, out='Color').step(.68, .72); v2 = n.voro(620); k2 = (1 - v2.step(.08, .2)) * n.voro(620, out='Color').step(.8, .84)
            c = n.mix(c, speck, k * .85 + k2 * .6)
        if rim: c = n.mix(c, rim, (n.edge(.0022) + n.attr('rim')).clamp() * n.noise(120, 4).step(.2, .55))
        return dict(color=c, rough=rough + n.noise(70, 4).step(.5, .75) * .07 + scuffs(n, 110, .010) * .14, height=h + n.noise(900, 2) * .000008)
    fn.__name__ = name; return material(fn)

glaze('porcelain', '#eceae4', '#e6e3dc', .10)
glaze('stoneware_white', '#ddd5c6', '#cfc4b1', .26, '#5b4331', '#8a6444')
glaze('stoneware_blue', '#39566b', '#22394c', .20, '#16202a', '#8c6b49')
glaze('raw_clay', '#a98c6e', '#9a7b5e', .85, '#6b4d38', wave=.0004)

glass('clear_glass', '#f2f7f5', .42, .01)
glass('glass_edge', '#a9c4b8', .80, .01)   # rims and thick bases, where real glass looks darker and greener
glass('green_glass', '#5f7a3a', .8, .03)

def rivet(at, normal, r=.004, mat='steel_polished', node='body', h=.35):
    p = lathe([(r, -r * .4), (r, 0), (r * .92, r * h * .45), (r * .7, r * h * .8), (r * .35, r * h), (0, r * h)], mat, 24, node=node)
    d = Vector(normal).normalized(); R = np.array(Vector((0, 0, 1)).rotation_difference(d).to_matrix()); p.v = p.v @ R.T + np.array(at); return p

def ring(pts, step=.006, seg=5): return subdivide(fillet(pts, seg), step)

def strap(path, w, th, mat, n=48, widths=None, r=None, up=(0, 0, 1), **k):
    """A flat or oval bar following a path."""
    return sweep(path, rrect(w, th, r or th * .45, 4), mat, n, widths, up, **k)
