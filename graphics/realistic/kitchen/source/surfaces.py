"""Materials. Metals, plastics, enamel and glass are synthesised here; wood and
stone use Poly Haven CC0 photographs named in SOURCES."""
import os, tempfile
import bpy
import real
import numpy as np
from PIL import Image

TMP = tempfile.mkdtemp()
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


def smudge(seed):
    """Finger smears and wipe marks as a 0..1 map, mostly empty."""
    a = np.clip(noise(seed, 5)-.7, 0, None); b = np.clip(noise(seed+1, 40, 6)*.5+.5, 0, 1.5)
    return np.clip(a*b*.8, 0, 1)


def save(arr, name, size=1024):
    p = f'{TMP}/{name}.jpg'
    im = Image.fromarray(np.clip(arr*255+.5, 0, 255).astype('uint8'))
    if im.width > size: im = im.resize((size, size), Image.LANCZOS)
    im.save(p, quality=88 if 'nor' in name else 82, subsampling=0 if 'nor' in name else 2)
    im = bpy.data.images.load(p, check_existing=True)
    im.name = name
    return im


_maps = {}


def maps(kind):
    """(roughness 0..1, normal rgb, tile mm) for a synthesised finish, v along the grain."""
    if kind in _maps: return _maps[kind]
    if kind == 'brushed':
        s = noise(1, 480, 1.6)*.85+noise(2, 200, 1)*.15
        r = .27+.022*s+.06*smudge(5)+.02*noise(3, 4); n = normal(s, .013); t = 300
    elif kind == 'polished':
        r = .07+.06*smudge(8)+.012*noise(9, 90); n = normal(noise(10, 6), .02); t = 300
    elif kind == 'satin':
        r = .34+.03*noise(12, 200)+.10*smudge(13); n = normal(noise(14, 260), .02); t = 180
    elif kind == 'gloss':
        r = .13+.10*smudge(15)+.012*noise(16, 60); n = normal(noise(17, 28), .035); t = 300
    elif kind == 'lacquer':
        r = .36+.05*noise(18, 5)+.05*smudge(19)+.02*noise(20, 200); n = normal(noise(21, 90), .022); t = 350
    elif kind == 'grain':
        h = np.clip(noise(22, 85, beta=.6), -1.2, 1.6); r = .52+.05*h+.06*smudge(23); n = normal(h, .11); t = 60
    elif kind == 'rubber':
        r = .78+.05*noise(24, 120); n = normal(noise(25, 160), .07); t = 60
    elif kind == 'iron':
        h = noise(26, 120)*.7+noise(27, 45)*.5; r = .66+.07*h; n = normal(h, .16); t = 90
    elif kind == 'glass':
        r = .035+.10*smudge(28)+.004*noise(29, 100); n = None; t = 320
    elif kind == 'mesh':
        y, x = np.mgrid[0:N, 0:N]/N*24*2*np.pi
        h = np.sin(x)*np.sin(y); r = .35-.1*h; n = normal(h, 2.2); t = 40
    elif kind == 'fireclay':
        r = .10+.07*smudge(30)+.015*noise(31, 30); n = normal(noise(32, 14), .035); t = 400
    elif kind == 'composite':
        h = noise(33, 260); r = .55+.05*h; n = normal(h, .06); t = 150
    _maps[kind] = (np.clip(r, .02, 1), n, t)
    return _maps[kind]


def srgb(h):
    c = np.array([int(h[i:i+2], 16) for i in (1, 3, 5)])/255
    return np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4)


# name: (finish, colour, metallic, extra)
M = {
    'steel': ('brushed', '#cbcbca', 1), 'steel-dark': ('brushed', '#6a6a6c', 1), 'steel-bright': ('polished', '#cfcecb', 1),
    'chrome': ('polished', '#dcdddf', 1), 'nickel': ('satin', '#b9b3aa', 1), 'brass': ('satin', '#c79a55', 1), 'copper': ('polished', '#d08a68', 1),
    'black-steel': ('brushed', '#3a3a3c', 1), 'zinc': ('satin', '#a7abad', 1), 'aluminium': ('satin', '#c9cacb', 1), 'filter-mesh': ('mesh', '#b4b5b6', 1),
    'white-enamel': ('gloss', '#e9e9e6', 0), 'oven-enamel': ('gloss', '#23262b', 0), 'black-enamel': ('gloss', '#101012', 0), 'fireclay': ('fireclay', '#efeeea', 0),
    'cream-enamel': ('gloss', '#e6dcc0', 0), 'sage-enamel': ('gloss', '#93a794', 0), 'red-enamel': ('gloss', '#8e1c1a', 0), 'blue-enamel': ('gloss', '#7f9fae', 0),
    'white-plastic': ('grain', '#e4e4e1', 0), 'grey-plastic': ('grain', '#8b8d8f', 0), 'dark-plastic': ('grain', '#2a2b2d', 0), 'black-plastic': ('grain', '#131314', 0),
    'gloss-black': ('gloss', '#0b0b0c', 0), 'gloss-white': ('gloss', '#ececea', 0), 'liner': ('satin', '#e9ebeb', 0), 'black-gap': ('rubber', '#050505', 0),
    'rubber': ('rubber', '#1a1a1b', 0), 'grey-rubber': ('rubber', '#6f7072', 0), 'silicone': ('rubber', '#d9d9d6', 0), 'cast-iron': ('iron', '#1b1b1c', 0),
    'lacquer-white': ('lacquer', '#e6e4de', 0), 'lacquer-navy': ('lacquer', '#26344a', 0), 'lacquer-green': ('lacquer', '#47564a', 0), 'lacquer-grey': ('lacquer', '#8d9090', 0),
    'carcass': ('lacquer', '#e8e7e3', 0), 'granite-sink': ('composite', '#2c2d2f', 0), 'ceran': ('glass', '#070708', 0), 'black-glass': ('glass', '#08090a', 0),
    'foil-red': ('satin', '#7a1420', 1), 'foil-gold': ('satin', '#b8924a', 1), 'foil-black': ('satin', '#1c1c1e', 1),
    'bottle-green': ('glass', '#0f1c0e', 0), 'bottle-dark': ('glass', '#120b07', 0),
    'copper-pipe': ('satin', '#b8734f', 1),
}
# clear materials: colour, alpha, roughness
CLEAR = {'glass': ('#f4f8f7', .16), 'oven-glass': ('#0c0d0e', .62), 'tint-glass': ('#b4bdc0', .45), 'clear-plastic': ('#eef3f4', .22), 'jug-plastic': ('#dfe6e9', .3), 'water': ('#bcd2d8', .25), 'coffee': ('#1d0d06', .93)}
GLOW = {'lamp': ('#ffe2b8', 6.), 'led-white': ('#f3f6ff', 14.), 'led-blue': ('#5fb8ff', 4.), 'led-red': ('#ff3a22', 4.), 'led-green': ('#5cff8a', 3.), 'ember': ('#ff4a12', 5.)}
# Poly Haven photographs: file, tile mm, tint, roughness scale and offset, normal strength
PHOTO = {
    'oak': ('white_oak_veneer', 900, 1, (.7, .12), .5), 'walnut': ('walnut_veneer', 900, 1, (.7, .12), .5), 'oak-dark': ('oak_veneer_01', 900, 1, (.7, .1), .5),
    'marble': ('marble_01', 1400, 1, (.35, .06), .15), 'granite': ('granite_tile', 700, 1, (.3, .06), .1), 'butcher-block': ('kitchen_wood', 1000, 1, (.7, .1), .6), 'terrazzo': ('terrazzo_tiles', 1200, 1, (.35, .08), .1),
}


def tile(name):
    if name in PHOTO: return PHOTO[name][1]
    return maps(M[name][0])[2] if name in M else 300


def _base(name):
    m = bpy.data.materials.new(name); m.use_nodes = True
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    m.use_backface_culling = True
    return m, nt, p


def _orm(nt, p, rough, metal, name):
    a = np.stack([np.ones_like(rough), rough, np.full_like(rough, metal)], -1)
    t = nt.nodes.new('ShaderNodeTexImage'); t.image = save(a, name+'_orm', 1024 if name.startswith(('brushed', 'iron', 'mesh')) else 512); t.image.colorspace_settings.name = 'Non-Color'
    s = nt.nodes.new('ShaderNodeSeparateColor'); nt.links.new(t.outputs[0], s.inputs[0])
    nt.links.new(s.outputs[1], p.inputs['Roughness'])
    if metal: nt.links.new(s.outputs[2], p.inputs['Metallic'])


def _nor(nt, p, im, k=1):
    t = nt.nodes.new('ShaderNodeTexImage'); t.image = im; im.colorspace_settings.name = 'Non-Color'
    n = nt.nodes.new('ShaderNodeNormalMap'); n.inputs[0].default_value = k
    nt.links.new(t.outputs[0], n.inputs[1]); nt.links.new(n.outputs[0], p.inputs['Normal'])


def make(name):
    m, nt, p = _base(name)
    if name in M:
        kind, col, metal = M[name]
        r, n, _ = maps(kind)
        p.inputs['Base Color'].default_value = (*srgb(col), 1)
        _orm(nt, p, r, metal, kind+('-m' if metal else ''))
        if n is not None: _nor(nt, p, save(n, kind+'_nor', 512))
    elif name in PHOTO:
        f, _, tint, (k, o), ns = PHOTO[name]
        t = nt.nodes.new('ShaderNodeTexImage')
        mp = real.haven_maps(f)
        im = Image.open(mp['color']).convert('RGB')
        t.image = save(np.asarray(im)/255*tint, name+'_col')
        nt.links.new(t.outputs[0], p.inputs['Base Color'])
        r = np.asarray(Image.open(mp['arm']).convert('RGB'))[..., 1]/255*k+o
        _orm(nt, p, r, 0, name)
        _nor(nt, p, save(np.asarray(Image.open(mp['normal']).convert('RGB'))/255, name+'_nor', 512), ns)
    elif name in CLEAR:
        col, a = CLEAR[name]
        p.inputs['Base Color'].default_value = (*srgb(col), 1)
        p.inputs['Roughness'].default_value = .03
        if a < .5: p.inputs['Transmission Weight'].default_value = 1; p.inputs['IOR'].default_value = 1.45
        else: p.inputs['Alpha'].default_value = a; m.surface_render_method = 'BLENDED'
    elif name in GLOW:
        col, k = GLOW[name]
        p.inputs['Base Color'].default_value = (*srgb(col), 1)
        p.inputs['Emission Color'].default_value = (*srgb(col), 1); p.inputs['Emission Strength'].default_value = k
        p.inputs['Roughness'].default_value = .4
    else: raise KeyError(name)
    return m


def decal(name, img, glow=0, rough=.35):
    m, nt, p = _base(name)
    path = f'{TMP}/{name}.png'; img.convert('RGBA').save(path, optimize=True)
    t = nt.nodes.new('ShaderNodeTexImage'); t.image = bpy.data.images.load(path)
    nt.links.new(t.outputs[0], p.inputs['Base Color']); p.inputs['Roughness'].default_value = rough
    if img.mode == 'RGBA' and img.getextrema()[3][0] < 255:
        nt.links.new(t.outputs[1], p.inputs['Alpha']); m.surface_render_method = 'BLENDED'
    if glow:
        nt.links.new(t.outputs[0], p.inputs['Emission Color']); p.inputs['Emission Strength'].default_value = glow
    return m
