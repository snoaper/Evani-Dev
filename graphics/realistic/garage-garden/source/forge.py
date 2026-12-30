"""Shapes, materials, baking and export for the realistic garage, garden and street set.

Everything is code: shapes come from the functions below and every surface is generated
from noise, with no photographs, scans or modelled files. Blender's Python package is the
geometry kernel and baker; what ships is a plain GLB. Models are built part by part in
metres (Z up, front -Y), joined, unwrapped into one atlas and baked to PBR maps.
"""
import json, math, os, random, struct, sys, zlib
import bpy, bmesh, numpy as np
from mathutils import Matrix, Vector, Euler, noise as mnoise

RES = int(os.environ.get('REAL_RES', 2048))
SPP = int(os.environ.get('REAL_SPP', 3))
pi = math.pi
rad = math.radians


# ---------------------------------------------------------------- materials
class G:
    """Tiny expression helper over one shader node tree."""
    def __init__(s, nt):
        s.nt = nt; s.c = {}
    def n(s, t, **kw):
        n = s.nt.nodes.new(t)
        for k, v in kw.items(): setattr(n, k, v)
        return n
    def ln(s, a, sock):
        if hasattr(a, 'is_output'): s.nt.links.new(a, sock)
        elif isinstance(a, (tuple, list)) and sock.type == 'RGBA': sock.default_value = (*a[:3], 1)
        elif sock.type == 'RGBA' and isinstance(a, (int, float)): sock.default_value = (a, a, a, 1)
        else: sock.default_value = a
    def m(s, op, a, b=0., c=None, clamp=False):
        n = s.n('ShaderNodeMath', operation=op, use_clamp=clamp)
        s.ln(a, n.inputs[0]); s.ln(b, n.inputs[1])
        if c is not None: s.ln(c, n.inputs[2])
        return n.outputs[0]
    def add(s, a, b): return s.m('ADD', a, b)
    def sub(s, a, b): return s.m('SUBTRACT', a, b)
    def mul(s, a, *bs):
        for b in bs: a = s.m('MULTIPLY', a, b)
        return a
    def inv(s, a): return s.m('SUBTRACT', 1., a)
    def step(s, x, lo, hi, a=0., b=1.):
        n = s.n('ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
        for i, v in enumerate((x, lo, hi, a, b)): s.ln(v, n.inputs[i])
        return n.outputs[0]
    def mix(s, f, a, b, mode='MIX'):
        n = s.n('ShaderNodeMix', data_type='RGBA', blend_type=mode, clamp_factor=True)
        s.ln(f, n.inputs[0]); s.ln(a, n.inputs[6]); s.ln(b, n.inputs[7])
        return n.outputs[2]
    def fmix(s, f, a, b):
        n = s.n('ShaderNodeMix', data_type='FLOAT'); s.ln(f, n.inputs[0]); s.ln(a, n.inputs[2]); s.ln(b, n.inputs[3])
        return n.outputs[0]
    def pv(s, i):
        if 'pv' not in s.c:
            a = s.n('ShaderNodeAttribute', attribute_name='pv'); q = s.n('ShaderNodeSeparateColor')
            s.nt.links.new(a.outputs['Color'], q.inputs[0]); s.c['pv'] = q
        return s.c['pv'].outputs[i]
    def pos(s):
        """World position, shifted per part so neighbours never share a pattern."""
        if 'pos' not in s.c:
            g = s.n('ShaderNodeNewGeometry'); v = s.n('ShaderNodeVectorMath', operation='ADD')
            c = s.n('ShaderNodeCombineXYZ'); r = s.mul(s.pv(0), 37.)
            for i in range(3): s.nt.links.new(r, c.inputs[i])
            s.nt.links.new(g.outputs['Position'], v.inputs[0]); s.nt.links.new(c.outputs[0], v.inputs[1])
            s.c['pos'] = v.outputs[0]; s.c['geo'] = g
        return s.c['pos']
    def z(s):
        s.pos(); q = s.n('ShaderNodeSeparateXYZ'); s.nt.links.new(s.c['geo'].outputs['Position'], q.inputs[0]); return q.outputs[2]
    def up(s):
        s.pos(); q = s.n('ShaderNodeSeparateXYZ'); s.nt.links.new(s.c['geo'].outputs['Normal'], q.inputs[0]); return q.outputs[2]
    def noise(s, scale, detail=4., rough=.55, vec=None, stretch=None, dist=0.):
        n = s.n('ShaderNodeTexNoise'); v = vec or s.pos()
        if stretch: v = s.xf(v, stretch)
        s.ln(v, n.inputs['Vector']); n.inputs['Scale'].default_value = scale
        n.inputs['Detail'].default_value = detail; n.inputs['Roughness'].default_value = rough
        n.inputs['Distortion'].default_value = dist
        return n.outputs[0]
    def voro(s, scale, feature='F1', out=0, vec=None):
        n = s.n('ShaderNodeTexVoronoi', feature=feature); s.ln(vec or s.pos(), n.inputs['Vector'])
        n.inputs['Scale'].default_value = scale; return n.outputs[out]
    def xf(s, v, scale=(1, 1, 1), rot=0., loc=None):
        n = s.n('ShaderNodeMapping'); s.ln(v, n.inputs[0]); n.inputs['Scale'].default_value = scale
        n.inputs['Rotation'].default_value = (0, 0, rot)
        if loc: n.inputs['Location'].default_value = loc
        return n.outputs[0]
    def uv(s):
        if 'uv' not in s.c: s.c['uv'] = s.n('ShaderNodeUVMap', uv_map='mat').outputs[0]
        return s.c['uv']
    def bw(s, c):
        n = s.n('ShaderNodeRGBToBW'); s.ln(c, n.inputs[0]); return n.outputs[0]
    def ao(s, d):
        k = ('ao', d)
        if k not in s.c:
            n = s.n('ShaderNodeAmbientOcclusion', samples=3); n.inputs['Distance'].default_value = d; s.c[k] = n.outputs['AO']
        return s.c[k]
    def edge(s, r):
        """1 on convex edges within r metres."""
        k = ('edge', r)
        if k not in s.c:
            s.pos(); b = s.n('ShaderNodeBevel', samples=4); b.inputs[0].default_value = r
            d = s.n('ShaderNodeVectorMath', operation='DOT_PRODUCT')
            s.ln(b.outputs[0], d.inputs[0]); s.ln(s.c['geo'].outputs['Normal'], d.inputs[1])
            e = s.step(d.outputs['Value'], .998, .88)
            s.c[k] = s.mul(e, s.step(s.ao(r * 4), .45, .75))
        return s.c[k]
    def hsv(s, c, h=.5, sat=1., v=1.):
        n = s.n('ShaderNodeHueSaturation'); s.ln(h, n.inputs[0]); s.ln(sat, n.inputs[1]); s.ln(v, n.inputs[2]); s.ln(c, n.inputs[4]); return n.outputs[0]
    def grunge(s, size=.6):
        """Stains, rubbed patches and specks as a mask, 0 to 1."""
        k = ('gr', size)
        if k not in s.c:
            a = s.noise(4. / size, 9., .68, dist=.6); b = s.noise(1.6 / size, 4., .6); c = s.step(s.noise(60. / size, 3., .7), .66, .74)
            s.c[k] = s.sub(s.step(s.add(s.mul(a, .7), s.mul(b, .3)), .34, .66), s.mul(c, .25))
        return s.c[k]
    def scratch(s, scale=60., amt=.5):
        a = s.noise(scale, 2., .5, s.xf(s.uv(), (1, .03, 1), .5)); b = s.noise(scale, 2., .5, s.xf(s.uv(), (.03, 1, 1), .23))
        return s.m('MAXIMUM', s.step(a, .70 - .06 * amt, .74), s.step(b, .70 - .06 * amt, .74))


def hexc(h):
    h = h.lstrip('#'); v = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in v)


def over(g, a, b, f):
    return (g.mix(f, a[0], b[0]), g.fmix(f, a[1], b[1]), g.fmix(f, a[2], b[2]), g.fmix(f, a[3], b[3]))


# every layer returns colour, roughness, metal, height in millimetres
def L_steel(g, c='#b9b7b2', r=.32, brush=.5, age=.7, **k):
    n = g.noise(500., 2., .5, g.uv(), (.02, 1, 1)); st = g.grunge(.5)
    col = g.mix(st, tuple(x * .72 for x in hexc(c)), hexc(c))
    ro = g.add(g.fmix(st, r + .09, r - .03), g.mul(g.sub(n, .5), .20 * brush))
    fine = g.noise(75., 7., .75); smudge = g.mul(g.step(g.noise(22., 6., .68, dist=.8), .46, .66), g.step(fine, .25, .7)); sc = g.scratch(90.)
    pit = g.mul(g.step(g.noise(330., 3., .7), .68, .75), g.step(g.noise(17., 5.), .48, .66), age); tan = g.mul(g.step(g.noise(11., 6., .7), .54, .78), .30 * age)
    col = g.mix(tan, g.hsv(col, .5, 1., g.fmix(fine, 1 - .10 * age, 1 + .08 * age)), hexc('#7f7262')); col = g.mix(g.mul(pit, .65), col, hexc('#3b2c22')); col = g.mix(g.mul(sc, .12), col, hexc('#eceae6'))
    ro = g.add(g.add(ro, g.mul(sc, .07)), g.add(g.mul(smudge, .06 + .10 * age), g.add(g.mul(pit, .3), g.mul(tan, .3))))
    return col, ro, g.fmix(pit, 1., .5), g.sub(g.mul(n, .012 * brush), g.mul(pit, .06))

def L_rust(g, v=1., **k):
    n = g.noise(90., 7., .72); a = g.noise(14., 8., .7, dist=.8); b = g.noise(260., 4., .7); sp = g.step(g.voro(130.), .30, .12)
    col = g.mix(g.step(a, .32, .62), hexc('#3b1c10'), hexc('#7a3a17')); col = g.mix(g.step(n, .50, .72), col, hexc('#a9581f'))
    col = g.mix(g.mul(g.step(b, .55, .75), .5), col, hexc('#c98242')); col = g.mix(g.mul(sp, g.step(a, .5, .6), .6), col, hexc('#24110b'))
    if v != 1.: col = g.hsv(col, .508, .82, v)
    return col, g.fmix(n, .95, .8), 0., g.add(g.mul(n, .35), g.mul(b, .12))

def L_dark(g, c='#2c2b2a', r=.45, **k):
    """Blackened, oiled or cast steel."""
    n = g.noise(700., 3., .6); st = g.grunge(.4)
    return g.mix(st, tuple(x * .6 for x in hexc(c)), tuple(x * 1.3 for x in hexc(c))), g.add(g.fmix(st, r + .12, r), g.mul(g.sub(n, .5), .15)), .85, g.mul(n, .03)

def L_cast(g, c='#3a3836', r=.6, metal=.7, **k):
    n = g.noise(420., 4., .65); v = g.add(g.mul(g.noise(35., 6., .7), .6), g.mul(g.noise(140., 5., .7), .4))
    return g.mix(v, tuple(x * .7 for x in hexc(c)), tuple(x * 1.35 for x in hexc(c))), g.fmix(v, r + .1, r - .05), metal, g.mul(n, .16)

def L_galv(g, c='#a3a8aa', r=.44, spangle=.5, **k):
    """Hot-dip zinc: small soft crystals dulled to a chalky grey, with white bloom and dark water marks."""
    def cr(sc, sm):
        v = g.n('ShaderNodeTexVoronoi', feature='SMOOTH_F1'); w = g.n('ShaderNodeVectorMath', operation='ADD'); q = g.n('ShaderNodeTexNoise'); g.ln(g.pos(), q.inputs['Vector']); q.inputs['Scale'].default_value = sc * 1.6
        o = g.n('ShaderNodeVectorMath', operation='SCALE'); g.ln(q.outputs['Color'], o.inputs[0]); o.inputs['Scale'].default_value = .6 / sc; g.ln(g.pos(), w.inputs[0]); g.ln(o.outputs[0], w.inputs[1]); g.ln(w.outputs[0], v.inputs['Vector']); v.inputs['Scale'].default_value = sc; v.inputs['Smoothness'].default_value = sm; return g.bw(v.outputs['Color'])
    b = g.add(g.mul(cr(105., .22), .6), g.mul(cr(230., .15), .4)); w = g.noise(9., 7., .7); f = g.noise(60., 7., .75); h = hexc(c)
    t = g.add(.5, g.mul(g.sub(b, .5), spangle)); col = g.mix(t, tuple(x * .66 for x in h), tuple(min(1, x * 1.18) for x in h)); col = g.hsv(col, .5, 1., g.fmix(f, .84, 1.14))
    bloom = g.mul(g.step(w, .50, .72), g.step(f, .34, .62)); col = g.mix(g.mul(bloom, .5), col, hexc('#bfc1bd')); dk = g.step(g.noise(13., 6., .7), .58, .74); col = g.mix(g.mul(dk, .32), col, hexc('#5f6463'))
    ro = g.add(g.add(g.fmix(t, r + .1, r - .07), g.mul(bloom, .24)), g.add(g.mul(g.sub(f, .5), .2), g.mul(g.scratch(60.), .05)))
    return col, ro, g.fmix(bloom, .92, .55), g.add(g.mul(w, .03), g.mul(f, .02))

def L_paint(g, c='#a02018', r=.32, peel=1., fade=.25, sun=.2, boards=0., **k):
    a = g.noise(7., 5., .6); n = g.noise(330., 1.5, .4); st = g.grunge(.7); h = hexc(c)
    col = g.mix(g.mul(g.step(a, .4, .75), fade), h, tuple(x * .7 + .12 for x in h))
    fine = g.noise(38., 7., .72); sun = g.mul(g.step(g.up(), -.1, 1.), g.fmix(a, .5, 1.), fade * sun)
    col = g.hsv(col, .5, g.fmix(fine, .93, 1.05), g.mul(g.fmix(st, .84, 1.05), g.fmix(fine, .88, 1.10)))
    col = g.mix(sun, col, tuple(x * .72 + .17 for x in h)); sc = g.mul(g.scratch(55.), g.step(fine, .42, .6))
    col = g.mix(g.mul(sc, .28), col, tuple(x * .55 + .24 for x in h))
    ro = g.add(g.add(g.fmix(st, r + .15, r - .02), g.mul(sc, .18)), g.add(g.mul(sun, .5), g.mul(g.sub(fine, .5), .16)))
    ht = g.add(g.mul(n, .035 * peel), g.add(g.mul(fine, .05 * peel), g.mul(sc, -.02)))
    if boards:   # brushed onto timber: brush marks, grain showing through, hairline cracks along the grain
        br_ = g.noise(260., 3., .6, g.uv(), (.03, 1, 1)); gr_ = g.noise(75., 4., .6, g.uv(), (.035, 1, 1), .3); ck = g.mul(g.step(g.noise(48., 5., .62, g.uv(), (.03, 1.4, 1), .3), .60, .655), g.step(fine, .38, .55))
        col = g.hsv(col, .5, 1., g.fmix(gr_, .90, 1.08)); col = g.mix(g.mul(ck, .8 * boards), col, tuple(x * .22 + .01 for x in h)); ht = g.add(ht, g.mul(g.add(g.mul(br_, .10), g.add(g.mul(gr_, .22), g.mul(ck, -.45))), boards))
    return col, ro, 0., ht

def L_plastic(g, c='#1d1d1f', r=.48, grain=1., fade=.15, **k):
    n = g.noise(900., 2., .5); a = g.noise(6., 4.); st = g.grunge(.5); h = hexc(c)
    col = g.mix(g.mul(a, fade), h, tuple(x * .8 + .09 for x in h))
    fine = g.noise(30., 7., .72); sc = g.mul(g.scratch(75., .7), g.step(g.noise(9., 3.), .45, .62)); scf = g.mul(g.step(g.noise(120., 4., .75, g.uv(), (1., .22, 1)), .58, .72), g.step(fine, .52, .66))
    col = g.hsv(col, .5, 1., g.mul(g.fmix(fine, .86, 1.12), g.fmix(st, .92, 1.03)))
    col = g.mix(g.add(g.mul(sc, .22), g.mul(scf, .16)), col, tuple(x * .6 + .22 for x in h))
    return col, g.add(g.fmix(st, r + .12, r - .03), g.add(g.mul(sc, .12), g.add(g.mul(scf, .14), g.mul(g.sub(fine, .5), .14)))), 0., g.add(g.mul(n, .05 * grain), g.mul(fine, .04))

def L_rubber(g, c='#1b1a19', r=.78, **k):
    n = g.noise(500., 3., .6); a = g.noise(14., 5., .65); h = hexc(c)
    f = g.noise(65., 7., .75); sc = g.mul(g.scratch(80.), g.step(f, .45, .6)); col = g.mix(g.step(a, .4, .75, 0., .6), h, tuple(x * 1.15 + .045 for x in h)); col = g.mix(g.add(g.mul(g.step(f, .5, .75), .22), g.mul(sc, .15)), col, tuple(x * .9 + .10 for x in h))
    return col, g.add(g.fmix(a, r - .1, r + .1), g.mul(g.sub(f, .5), .2)), 0., g.add(g.mul(n, .06), g.mul(f, .05))

# light and dark tone, ring spacing in metres, ring contrast, pore strength, knots
WOOD = {
    'ash_veneer': ('#d6c2a0', '#94703f', .0052, .95, 1., 0.), 'red_oak_veneer': ('#c9a27c', '#9c7049', .008, .6, .9, 0.),
    'teak_veneer': ('#b98a58', '#7d5330', .010, .7, .5, .1), 'oak_veneer_03': ('#e2c49a', '#c0935c', .013, .8, .15, .8),
    'plywood': ('#cba878', '#ab8353', .022, .5, .25, .3), 'larch': ('#c08f5f', '#8a5930', .011, .85, .15, .7),
}
def L_wood(g, t='ash_veneer', tint='#ffffff', sat=1., v=1., r=.55, vary=.25, grey=0., varnish=0., bump=1., size=None, **k):
    lt, dk, sp, ct, po, kn = WOOD[t]; lt, dk = hexc(lt), hexc(dk)
    q = g.n('ShaderNodeSeparateXYZ'); g.ln(g.uv(), q.inputs[0]); x, y = q.outputs[0], q.outputs[1]
    # flat-sawn figure: a slow warp of the growth rings, widening into cathedrals
    wp = g.noise(1.3, 3., .5, g.uv(), (.55, 2.6, 1)); w2 = g.noise(9., 4., .55, g.uv(), (.12, 1., 1)); ph = g.add(g.mul(y, 1. / sp), g.add(g.mul(wp, .10 / sp), g.mul(w2, 1.1)))
    knot = 0.
    if kn:
        vk = g.n('ShaderNodeTexVoronoi'); g.ln(g.xf(g.uv(), (1.1, 4.2, 1)), vk.inputs['Vector']); vk.inputs['Scale'].default_value = 1.5; d = vk.outputs['Distance']; on = g.step(g.bw(vk.outputs['Color']), .62, .66)
        ph = g.add(ph, g.mul(g.step(d, .30, .0), on, 5. * kn)); knot = g.mul(g.step(d, .062, .035), on, min(1., kn * 1.3))
    fr = g.m('FRACT', ph); ring = g.mul(g.step(fr, .15, .88), g.step(fr, 1., .90))      # late wood darkens, then breaks sharply
    fb = g.noise(420., 3., .6, g.uv(), (.022, 1, 1)); mid = g.noise(70., 4., .6, g.uv(), (.03, 1, 1)); blo = g.noise(5., 4., .6, g.uv(), (.35, 1.4, 1))
    pore = g.mul(g.step(g.noise(900., 1.5, .5, g.uv(), (.03, 1, 1)), .60, .68), g.fmix(ring, 1., .35), po)
    f = g.m('ADD', g.mul(ring, ct * .62), g.mul(g.sub(mid, .35), .75), clamp=True); col = g.mix(f, lt, dk); col = g.mix(g.mul(pore, .6), col, tuple(c * .4 for c in dk))
    col = g.mix(knot, col, g.mix(g.noise(200., 3.), hexc('#2f190d'), hexc('#5f3519'))); col = g.mix(1., col, hexc(tint), 'MULTIPLY')
    rnd = g.pv(0); col = g.hsv(col, g.fmix(rnd, .492, .508), sat, g.mul(g.fmix(rnd, v * (1 - vary), v * (1 + vary)), g.fmix(blo, .78, 1.2), g.fmix(fb, .9, 1.1)))
    ht = g.sub(g.add(g.mul(ring, .10 * bump), g.mul(fb, .07 * bump)), g.mul(pore, .12 * bump))
    if grey:   # sun-bleached: silver fibres, dark checks along the grain
        gb = g.noise(55., 6., .7, g.uv(), (.05, 1.6, 1)); ck = g.step(g.noise(34., 5., .6, g.uv(), (.035, 1.5, 1), .4), .635, .70)
        f = g.mul(g.step(g.noise(3., 5., .65, g.uv(), (.4, 1.6, 1)), .3, .7, .5, 1.), grey)
        sil = g.mix(g.step(gb, .3, .7), hexc('#6f6a62'), hexc('#b9b4aa')); sil = g.mix(g.mul(ring, .35), sil, hexc('#57504a'))
        col = g.mix(f, col, g.mix(.3, sil, g.hsv(col, .5, .5, 1.))); col = g.mix(g.mul(ck, .8), col, hexc('#2a221b'))
        ht = g.add(ht, g.add(g.mul(gb, .5 * grey * bump), g.add(g.mul(ring, .25 * grey * bump), g.mul(ck, -1.1 * bump))))
    e = g.pv(1); er_ = g.m('FRACT', g.mul(g.add(y, g.mul(x, .35)), 1. / (sp * .45))); end = g.mix(g.step(er_, .2, .9), hexc('#7d6248'), hexc('#4a3524')); col = g.mix(g.mul(e, .7), col, end)
    ro = g.add(r, g.add(g.mul(g.sub(fb, .5), .2), g.mul(pore, .15)))
    hand = g.mul(g.step(g.noise(16., 7., .72, dist=.5), .44, .70), g.fmix(mid, .55, 1.)); col = g.mix(g.mul(hand, .30), col, tuple(c * .33 for c in dk)); nick = g.step(g.noise(75., 3., .6, g.uv(), (.25, 1., 1)), .70, .74); col = g.mix(g.mul(nick, .5), col, tuple(c * .30 for c in dk)); ht = g.sub(ht, g.mul(nick, .30 * bump))
    if varnish: ro = g.fmix(varnish, ro, g.fmix(g.grunge(.5), .40, .24)); ht = g.mul(ht, 1 - .6 * varnish)
    return col, ro, 0., ht

def L_board(g, c='#c79a60', **k):
    """Oriented strand board: long flakes pressed over each other every which way."""
    out = None; ht = 0.; h = hexc(c)
    for i, (rot, sc) in enumerate(((.25, 17.), (1.45, 19.), (-.7, 21.), (.95, 18.), (-.15, 23.), (2.3, 20.))):
        uvr = g.xf(g.uv(), (1, 1, 1), rot, (i * 3.17, i * 1.71, 0)); w = g.xf(uvr, (.42, 2.1, 1)); v = g.n('ShaderNodeTexVoronoi', voronoi_dimensions='2D', distance='CHEBYCHEV'); g.ln(w, v.inputs['Vector']); v.inputs['Scale'].default_value = sc
        q = g.n('ShaderNodeSeparateColor'); g.ln(v.outputs['Color'], q.inputs[0]); b, pick = q.outputs[0], q.outputs[1]; d = v.outputs['Distance']; rag = g.add(d, g.mul(g.sub(g.noise(120., 4., .7), .5), .10))
        f = g.noise(300., 4., .65, uvr, (.03, 1, 1)); cc = g.mix(b, tuple(x * .50 for x in h), tuple(min(1, x * 1.42) for x in h)); cc = g.hsv(cc, g.fmix(q.outputs[2], .487, .513), g.fmix(pick, .75, 1.05), g.fmix(f, .72, 1.2))
        cc = g.mix(g.mul(g.step(rag, .36, .50), .65), cc, tuple(x * .22 for x in h))      # shadow line round each flake
        if out is None: out, ht = cc, g.mul(b, .5)
        else: m_ = g.mul(g.step(pick, .52, .54), g.step(rag, .47, .44)); out = g.mix(m_, out, cc); ht = g.fmix(m_, ht, g.add(g.mul(b, .5), .16 * i))
    return out, g.fmix(ht, .75, .55), 0., g.mul(ht, .55)

def L_concrete(g, c='#a9a59b', v=1., bump=1., r=.88, pits=1., **k):
    h = hexc(c); b = g.noise(3.2, 8., .68, dist=.5); m = g.noise(26., 6., .7); n = g.noise(260., 5., .7)
    p = g.mul(g.step(g.voro(55.), .17, .06), g.step(g.noise(11.), .48, .62), pits); q = g.mul(g.step(g.voro(190.), .22, .08), g.step(g.noise(30.), .5, .62), .7 * pits)
    col = g.mix(g.step(b, .3, .7), tuple(x * .70 for x in h), tuple(min(1, x * 1.10) for x in h)); col = g.hsv(col, .5, 1., g.mul(g.fmix(m, .82, 1.12), g.fmix(n, .84, 1.12), g.fmix(p, 1., .45), g.fmix(q, 1., .6), v))
    cr = g.step(g.voro(2.6, 'DISTANCE_TO_EDGE', vec=g.xf(g.pos(), (1, 1, 1))), .006, .001) if False else 0.
    return col, r, 0., g.sub(g.sub(g.add(g.mul(n, .35 * bump), g.mul(m, .5 * bump)), g.mul(p, 1.2)), g.mul(q, .5))

def L_bark(g, c='#5d4a3a', **k):
    v = g.n('ShaderNodeTexVoronoi', feature='DISTANCE_TO_EDGE'); g.ln(g.xf(g.uv(), (.35, 1., 1)), v.inputs['Vector']); v.inputs['Scale'].default_value = 60.
    n = g.noise(90., 7., .7, g.uv(), (.3, 1, 1)); e = g.step(g.add(v.outputs[0], g.mul(g.sub(n, .5), .25)), 0., .22); h = hexc(c)
    return g.mix(e, tuple(x * .25 for x in h), g.mix(n, tuple(x * .7 for x in h), tuple(x * 1.7 for x in h))), .92, 0., g.add(g.mul(e, 3.), g.mul(n, 1.2))

def L_char(g, **k):
    v = g.n('ShaderNodeTexVoronoi', feature='DISTANCE_TO_EDGE', distance='CHEBYCHEV') if False else g.n('ShaderNodeTexVoronoi', feature='DISTANCE_TO_EDGE'); g.ln(g.xf(g.uv(), (.7, 1., 1)), v.inputs['Vector']); v.inputs['Scale'].default_value = 75.
    e = g.step(v.outputs[0], 0., .10); n = g.noise(30., 6., .7); a = g.step(n, .56, .72)
    return g.mix(g.mul(a, .8), g.mix(e, hexc('#050505'), hexc('#1c1a19')), hexc('#8f8a84')), g.fmix(e, .95, .62), 0., g.mul(e, 1.6)

def L_larch(g, **k):
    return L_wood(g, 'larch', tint='#d6b08a', grey=.5)

def L_terracotta(g, c='#b5633f', **k):
    n = g.noise(300., 5., .7); b = g.noise(9., 6., .7); h = hexc(c)
    col = g.mix(b, tuple(x * .72 for x in h), tuple(min(1, x * 1.2 + .02) for x in h)); s = g.step(g.noise(4.5, 6., .7), .52, .72)
    col = g.mix(g.mul(s, .55), col, hexc('#d8cdbd'))
    return col, .88, 0., g.mul(n, .15)

def L_fabric(g, c='#8a8478', weave=.0011, r=.9, **k):
    q = g.n('ShaderNodeSeparateXYZ'); g.ln(g.uv(), q.inputs[0]); w = 2 * pi / weave / 2
    a = g.m('SINE', g.mul(q.outputs[0], w)); b = g.m('SINE', g.mul(q.outputs[1], w))
    t = g.add(g.mul(a, b, .5), .5); n = g.noise(12., 5.); h = hexc(c)
    f = g.noise(70., 7., .75); col = g.hsv(g.mix(t, tuple(x * .72 for x in h), tuple(min(1, x * 1.10) for x in h)), .5, 1., g.mul(g.fmix(n, .82, 1.12), g.fmix(f, .84, 1.14)))
    fd = g.mul(g.step(g.up(), 0., 1.), .22); col = g.mix(fd, col, tuple(x * .8 + .14 for x in h))
    return col, r, 0., g.add(g.mul(t, .18), g.mul(n, 1.2))

def L_flat(g, c='#ffffff', r=.5, metal=0., **k):
    n = g.noise(200., 3.); return g.hsv(hexc(c), .5, 1., g.fmix(n, .93, 1.05)), r, metal, 0.

LAYERS = {k[2:]: v for k, v in list(globals().items()) if k.startswith('L_')}


def material(spec):
    """spec: dict(kind=..., wear=, under=, rust=, dirt=, ground=, dust=, edge=, **layer args)"""
    key = 'M' + format(zlib.crc32(json.dumps(spec, sort_keys=True).encode()), '08x')
    if key in bpy.data.materials: return bpy.data.materials[key]
    m = bpy.data.materials.new(key); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); g = G(nt)
    s = dict(spec); kind = s.pop('kind')
    wear, under, rust, dirt, ground, dust, er = (s.pop(k, d) for k, d in (('wear', 0.), ('under', 'steel'), ('rust', 0.), ('dirt', .5), ('ground', 0.), ('dust', .15), ('er', .007)))
    mudc = s.pop('mudc', ('#2e2118', '#6d543c')); polish = s.pop('polish', 0.); scuff = s.pop('scuff', None); mud = s.pop('mud', 0.); oil = s.pop('oil', 0.); wave = s.pop('wave', 1. if kind == 'galv' else .5)
    rain = s.pop('rain', min(1., .35 + .5 * ground) if ground else 0.); bleed = s.pop('bleed', rust * .6 if ground or rain else 0.)
    dirtc = hexc(s.pop('dirtc', '#4a3d30'))
    if kind == 'paint': s.setdefault('sun', 1. if ground or rain else .2)
    a = LAYERS[kind](g, **s)
    if wear:
        brk = g.noise(34., 5., .58); big = g.noise(6., 4.)
        mask = g.step(g.add(g.mul(g.edge(er), .62), g.add(g.mul(brk, .55), g.mul(big, .30))), 1.00 - .40 * wear, 1.07 - .40 * wear)
        spots = g.mul(g.step(g.noise(28., 7., .72), .78 - .14 * wear, .795 - .14 * wear), g.step(big, .5, .6))
        mask = g.m('MAXIMUM', mask, spots)
        b = LAYERS[under](g)
        if under == 'steel' and rust: b = over(g, b, L_rust(g), g.step(g.noise(20., 5.), .6 - .4 * rust, .75 - .4 * rust))
        b = (b[0], b[1], b[2], g.add(b[3], -.25))
        if kind == 'paint':
            halo = g.step(g.add(g.mul(g.edge(er), .62), g.add(g.mul(brk, .55), g.mul(big, .30))), .95 - .40 * wear, 1.02 - .40 * wear)
            a = (g.mix(g.mul(halo, .45), a[0], g.mix(.5, a[0], hexc('#3a2a20'))), g.add(a[1], g.mul(halo, .10)), a[2], a[3])
        a = over(g, a, b, mask)
    elif rust:
        f = g.step(g.add(g.noise(16., 7., .7), g.mul(g.inv(g.ao(.02)), .35)), .78 - .4 * rust, .9 - .4 * rust)
        a = over(g, a, L_rust(g), f)
    col, ro, me, h = a
    grime = g.noise(18., 6., .7)
    if kind in ('paint', 'galv', 'plastic') and wave:   # sheet and castings are never flat: slow swells break up the highlights
        h = g.add(h, g.add(g.mul(g.noise(5.5, 2., .4), 1.5 * wave), g.mul(g.noise(21., 2., .5), .22 * wave)))
    if kind in ('wood', 'plastic') and not wear:   # handled corners go pale and dull
        e_ = g.mul(g.edge(er * .55), g.step(grime, .35, .6), .38); col = g.mix(e_, col, g.mix(.62, col, hexc('#b8aa96' if kind == 'wood' else '#8d8c88'))); ro = g.add(ro, g.mul(e_, .3))
    if polish:   # high flat faces rubbed bright by feet and tyres
        f = g.mul(g.step(g.ao(.014), .80, .96), g.step(g.up(), .85, .97), g.step(g.add(g.noise(60., 6., .7), g.mul(g.noise(4., 3.), .6)), .62, .92), polish)
        col, ro, me, h = over(g, (col, ro, me, h), (g.mix(g.noise(220., 5., .7), hexc('#6c675f'), hexc('#a29c92')), g.fmix(g.noise(90., 5., .7), .26, .5), 1., h), f)
    if scuff:   # black rubber dragged along the sides
        vz = g.xf(g.pos(), (.055, .055, 1)); f = g.mul(g.step(g.noise(42., 5., .68, vz), .52, .62), g.step(g.noise(4.5, 4., .6, g.xf(g.pos(), (.45, .45, 1.6))), .45, .58), g.step(g.m('ABSOLUTE', g.up()), .9, .5), g.step(g.z(), scuff[0], scuff[0] * .55), scuff[1]); col = g.mix(f, col, hexc('#1c1b1a')); ro = g.fmix(f, ro, .6)
    if oil:   # soaked-in oil, dropped paint and cup rings on working surfaces
        o1 = g.mul(g.step(g.noise(6.5, 5., .55, dist=.8), .60, .69), g.fmix(g.noise(40., 5., .7), .55, 1.)); col = g.mix(g.mul(o1, .72 * oil), col, hexc('#2b1c12')); ro = g.add(ro, g.mul(o1, -.16 * oil))
        vr = g.n('ShaderNodeTexVoronoi'); g.ln(g.pos(), vr.inputs['Vector']); vr.inputs['Scale'].default_value = 9.; d_ = g.add(vr.outputs['Distance'], g.mul(g.sub(g.noise(45., 3.), .5), .05)); pick = g.bw(vr.outputs['Color'])
        dr = g.mul(g.step(d_, .085, .07), g.step(pick, .60, .62)); col = g.mix(g.mul(dr, .85 * oil), col, g.mix(g.step(pick, .70, .72), hexc('#d8d5cb'), hexc('#3d6076'))); h = g.add(h, g.mul(dr, .12))
    if dirt:
        f = g.mul(g.step(g.add(g.inv(g.ao(.03)), g.mul(g.sub(grime, .5), .5)), .18, .75), dirt)
        d = (dirtc, .9, 0., h); col, ro, me, h = over(g, (col, ro, me, h), d, f)
    if rain:   # rain has washed dirt down the upright faces in runs
        v = g.xf(g.pos(), (1, 1, .035)); side = g.step(g.m('ABSOLUTE', g.up()), .75, .3)
        run = g.mul(g.step(g.noise(48., 4., .62, v), .50, .70), g.step(g.noise(5., 4.), .36, .62), side)
        thin = g.mul(g.step(g.noise(150., 2., .5, v), .60, .70), g.step(g.noise(7., 4.), .42, .60), side)
        col, ro, me, h = over(g, (col, ro, me, h), (dirtc, .85, 0., h), g.mul(g.m('MAXIMUM', run, thin), .42 * rain))
        if bleed: col = g.mix(g.mul(g.step(g.noise(30., 4., .6, g.xf(g.pos(), (1, 1, .06), 0., (7, 3, 0))), .60, .74), g.step(g.noise(6., 4.), .46, .62), side, .75 * min(1., bleed)), col, hexc('#7b4220'))
    if ground:
        f = g.mul(g.step(g.add(g.z(), g.mul(g.sub(grime, .5), .35)), .28, -.02), g.step(grime, .25, .7), ground)
        col, ro, me, h = over(g, (col, ro, me, h), (hexc('#6e5f4c'), .95, 0., h), f)
    if mud:   # dried soil left in patches
        mn = g.noise(130., 6., .75); f = g.mul(g.step(g.add(g.noise(15., 6., .65, dist=.5), g.mul(g.sub(mn, .5), .25)), .60 - .22 * mud, .68 - .22 * mud), 1.)
        col, ro, me, h = over(g, (col, ro, me, h), (g.mix(mn, *(hexc(q) for q in mudc)), .96, 0., g.add(h, g.add(.35, g.mul(mn, .7)))), f)
    if dust:
        fd_ = g.noise(150., 7., .78); spk = g.step(g.noise(520., 2., .6), .64, .72); nook = g.step(g.inv(g.ao(.05)), .12, .6)   # fine grit, thicker in corners, not clouds
        f = g.mul(g.step(g.up(), .3, 1.), g.m('MINIMUM', 1.4, g.add(g.mul(g.step(grime, .3, .7, .35, .85), g.step(fd_, .30, .66, .25, 1.15)), g.add(g.mul(spk, .55), g.mul(nook, .8)))), dust)
        col, ro, me, h = over(g, (col, ro, me, h), (hexc('#a0978a'), .92, 0., h), f)
    out = g.n('ShaderNodeOutputMaterial', name='OUT')
    e1 = g.n('ShaderNodeEmission', name='COL'); g.ln(col, e1.inputs[0])
    cb = g.n('ShaderNodeCombineColor'); g.ln(g.step(g.ao(.25), 0., 1.) if False else g.ao(.25), cb.inputs[0]); g.ln(g.m('ADD', ro, 0., clamp=True), cb.inputs[1]); g.ln(me, cb.inputs[2])
    e2 = g.n('ShaderNodeEmission', name='ORM'); g.ln(cb.outputs[0], e2.inputs[0])
    bp = g.n('ShaderNodeBump'); bp.inputs['Strength'].default_value = 1.; bp.inputs['Distance'].default_value = .001; g.ln(h, bp.inputs['Height'])
    df = g.n('ShaderNodeBsdfDiffuse', name='NOR'); g.ln(bp.outputs[0], df.inputs['Normal'])
    g.n('ShaderNodeTexImage', name='TARGET')
    return m


# ---------------------------------------------------------------- shapes
def smooth_path(pts, n=8, closed=False):
    """Catmull-Rom through the points."""
    P = [Vector(p) for p in pts]
    if len(P) < 3: return P
    out = []; N = len(P)
    for i in range(N if closed else N - 1):
        if closed: a, b, c, d = P[i - 1], P[i], P[(i + 1) % N], P[(i + 2) % N]
        else: a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, N - 1)]
        for j in range(n):
            t = j / n
            out.append(.5 * ((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (-a + 3 * b - 3 * c + d) * t ** 3))
    if not closed: out.append(P[-1])
    return out

def fillet(pts, r, n=6, closed=False):
    """Round the corners of a polyline with arcs of roughly radius r (number or list)."""
    P = [Vector(p) for p in pts]; N = len(P); out = []
    for i, p in enumerate(P):
        ri = r[i] if isinstance(r, (list, tuple)) else r
        if (not closed and i in (0, N - 1)) or not ri: out.append(p); continue
        a = P[i - 1] - p; b = P[(i + 1) % N] - p; la, lb = a.length, b.length
        a.normalize(); b.normalize(); ang = a.angle(b)
        if ang > pi - .02: out.append(p); continue
        d = min(ri / math.tan(ang / 2), la * .49, lb * .49); A = p + a * d; B = p + b * d
        for j in range(n + 1):
            t = j / n; out.append(A.lerp(p, t).lerp(p.lerp(B, t), t))
    return out

def rrect(w, h, r, n=5):
    x, y = w / 2, h / 2
    return [tuple(p)[:2] for p in fillet([(-x, -y, 0), (x, -y, 0), (x, y, 0), (-x, y, 0)], r, n, True)]

def superell(w, h, e=4., n=32):
    o = []
    for i in range(n):
        t = 2 * pi * i / n; c, s = math.cos(t), math.sin(t)
        o.append((w / 2 * math.copysign(abs(c) ** (2 / e), c), h / 2 * math.copysign(abs(s) ** (2 / e), s)))
    return o

AX = {'z': Matrix(), 'x': Matrix.Rotation(pi / 2, 4, 'Y'), 'y': Matrix.Rotation(-pi / 2, 4, 'X')}

def TR(at=(0, 0, 0), rot=(0, 0, 0), axis='z', scale=1.):
    s = scale if isinstance(scale, (tuple, list)) else (scale,) * 3
    return Matrix.Translation(at) @ Euler([rad(a) for a in rot]).to_matrix().to_4x4() @ AX[axis] @ Matrix.Diagonal((*s, 1))


class Model:
    def __init__(s, name, seed=None):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        s.name = name; s.parts = []; s.r = random.Random(seed or zlib.crc32(name.encode())); s.node = 0
        s.nodes = [(name, (0, 0, 0))]; s.xf = Matrix(); s.stack = []; s.mats = {}
    # groups of parts: movable node and/or a transform
    def part_node(s, name, pivot):
        s.nodes.append((name, pivot)); s.node = len(s.nodes) - 1
    def root(s): s.node = 0
    def push(s, *a, **k): s.stack.append(s.xf); s.xf = s.xf @ TR(*a, **k)
    def pop(s): s.xf = s.stack.pop()
    def rnd(s, a, b): return s.r.uniform(a, b)

    def add(s, bm, mat, T=Matrix(), bevel=0., seg=2, angle=32, grain=None, uvdone=False, sub=0, smooth=True, cut=None, solid=0., deform=None):
        me = bpy.data.meshes.new('p'); bmesh.ops.recalc_face_normals(bm, faces=bm.faces) if not solid else None
        bm.to_mesh(me); bm.free(); ob = bpy.data.objects.new('p', me); bpy.context.collection.objects.link(ob)
        mods = []
        if solid:
            [me.materials.append(None) for _ in range(3)]; q = ob.modifiers.new('s', 'SOLIDIFY'); q.thickness = solid; q.offset = 0; q.use_even_offset = True; q.material_offset = 1; q.material_offset_rim = 2; mods.append(q)
        for c in cut or []:
            q = ob.modifiers.new('b', 'BOOLEAN'); q.object = c; q.operation = 'DIFFERENCE'; q.solver = 'EXACT'; mods.append(q)
        if bevel:
            q = ob.modifiers.new('v', 'BEVEL'); q.width = bevel; q.segments = seg; q.limit_method = 'ANGLE'; q.angle_limit = rad(angle); q.use_clamp_overlap = True; q.harden_normals = False; mods.append(q)
        if sub: q = ob.modifiers.new('u', 'SUBSURF'); q.levels = q.render_levels = sub; mods.append(q)
        if mods:
            dg = bpy.context.evaluated_depsgraph_get(); nm = bpy.data.meshes.new_from_object(ob.evaluated_get(dg)); ob.modifiers.clear(); ob.data = nm; me = nm
        if solid and uvdone:   # inside, outside and rim each get their own place in the atlas
            U = me.uv_layers['mat'].uv; b_ = np.empty(len(me.loops) * 2, 'f'); U.foreach_get('vector', b_); b_ = b_.reshape(-1, 2); h_ = np.ptp(b_[:, 1]) * 1.1 + .02
            for p in me.polygons:
                if p.material_index: l = list(p.loop_indices); b_[l, 1] += h_ * p.material_index
            U.foreach_set('vector', b_.ravel())
        for p in me.polygons: p.material_index = 0
        if deform:
            for v in me.vertices: v.co = deform(v.co.copy())
        for c in cut or []: bpy.data.objects.remove(c)
        # part-space material coordinates, u along the longest side
        co = np.empty(len(me.vertices) * 3); me.vertices.foreach_get('co', co); co = co.reshape(-1, 3); ext = np.ptp(co, axis=0)
        g = 'xyz'.index(grain) if grain else int(np.argmax(ext)); o = (s.r.uniform(0, 9), s.r.uniform(0, 9)); rv = s.r.random()
        lay = me.uv_layers.get('mat') or me.uv_layers.new(name='mat'); pv = me.color_attributes.new('pv', 'FLOAT_COLOR', 'CORNER')
        ax = [i for i in range(3) if i != g]; uvd = lay.uv
        for p in me.polygons:
            n = p.normal; e = abs(n[g]) > .75
            if not uvdone:
                if e: iu, iv = ax
                else: iu, iv = g, (ax[0] if abs(n[ax[1]]) > abs(n[ax[0]]) else ax[1])
                for li in p.loop_indices:
                    c = co[me.loops[li].vertex_index]; uvd[li].vector = (c[iu] + o[0], c[iv] + o[1])
            for li in p.loop_indices: pv.data[li].color = (rv, float(e and not uvdone), 0, 1)
            p.use_smooth = smooth
        me.transform(s.xf @ T)
        if (s.xf @ T).determinant() < 0: me.flip_normals()
        a = me.attributes.new('nid', 'INT', 'FACE'); a.data.foreach_set('value', [s.node] * len(me.polygons))
        me.materials.clear(); me.materials.append(s._mat(mat)); ob['uvd'] = int(uvdone); s.parts.append(ob)
        return ob
    def _mat(s, m):
        if 'glass' in m:
            k = 'glass' + json.dumps(m, sort_keys=True); q = bpy.data.materials.get(k[:60])
            if not q:
                q = bpy.data.materials.new(k[:60]); q.use_nodes = True; b = q.node_tree.nodes['Principled BSDF']
                b.inputs['Base Color'].default_value = (*hexc(m['glass']), 1); b.inputs['Alpha'].default_value = m.get('a', .22)
                b.inputs['Roughness'].default_value = m.get('r', .06); b.inputs['Metallic'].default_value = 0
                if m.get('e'): b.inputs['Emission Color'].default_value = (*hexc(m['glass']), 1); b.inputs['Emission Strength'].default_value = m['e']
                q['keep'] = 1
            return q
        return material(m)

    def box(s, size, at=(0, 0, 0), mat=None, rot=(0, 0, 0), b=.002, seg=2, cuts=0, taper=None, tool=False, **k):
        bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1.)
        for v in bm.verts:
            if taper and v.co.z > 0: v.co.x *= taper[0]; v.co.y *= taper[1]
            v.co = Vector(v.co[i] * size[i] for i in range(3))
        if cuts:
            a = max(range(3), key=lambda i: size[i]); es = [e for e in bm.edges if abs((e.verts[0].co - e.verts[1].co)[a]) > size[a] * .8]
            bmesh.ops.subdivide_edges(bm, edges=es, cuts=cuts, use_grid_fill=True)
        if tool: return s._tool(bm, TR(at, rot))
        return s.add(bm, mat, TR(at, rot), min(b, min(size) * .45), seg, **k)
    def _tool(s, bm, T):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); me = bpy.data.meshes.new('t'); bm.to_mesh(me); bm.free(); me.transform(T)
        ob = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(ob); ob.hide_render = True; return ob

    def loft(s, rings, mat, at=(0, 0, 0), rot=(0, 0, 0), axis='z', caps=(True, True), closed=False, loop=True, b=0., tool=False, scale=1., uvscale=None, **k):
        """Skin a list of equally long 3D point rings; uv in metres along and around."""
        bm = bmesh.new(); L = bm.loops.layers.uv.new('mat'); R = [[bm.verts.new(p) for p in r] for r in rings]; n = len(rings[0]); m = len(rings)
        ou, ov = s.r.uniform(0, 9), s.r.uniform(0, 9); mid = max(range(m), key=lambda i: sum((Vector(rings[i][j]) - Vector(rings[i][j - 1])).length for j in range(n)))
        vs = [0.]
        for j in range(n): vs.append(vs[-1] + (Vector(rings[mid][(j + 1) % n]) - Vector(rings[mid][j])).length)
        us = [0.]
        for i in range(m): us.append(us[-1] + max((Vector(rings[(i + 1) % m][j]) - Vector(rings[i][j])).length for j in range(0, n, max(1, n // 6))))
        for i in range(m if closed else m - 1):
            for j in range(n if loop else n - 1):
                q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]; vv = [R[a % m][c % n] for a, c in q]; uu = [(us[a] + ou, vs[c] + ov) for a, c in q]
                keep = [x for x in range(4) if vv[x] not in vv[:x]]
                if len(keep) < 3: continue
                try: f = bm.faces.new([vv[x] for x in keep])
                except ValueError: continue
                for l, x in zip(f.loops, keep): l[L].uv = uu[x]
        if loop and not closed:
            for c, r in zip(caps, (0, -1)):
                if c:
                    f = bm.faces.new(R[r]); c0 = sum((v.co for v in R[r]), Vector()) / n; nn = (R[r][1].co - c0).cross(R[r][n // 3 + 1].co - c0)
                    q = nn.to_track_quat('Z', 'Y').inverted() if nn.length else Matrix().to_quaternion()
                    for l in f.loops: w = q @ (l.vert.co - c0); l[L].uv = (w.x + ou, w.y + ov)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
        if tool: return s._tool(bm, TR(at, rot, axis, scale))
        return s.add(bm, mat, TR(at, rot, axis, scale), b, uvdone=True, **k)

    def lathe(s, prof, mat, at=(0, 0, 0), rot=(0, 0, 0), axis='z', n=48, b=0., **k):
        """prof: (radius, height) pairs; closed at the axis if the radius reaches 0."""
        cap = (prof[0][0] > 1e-6, prof[-1][0] > 1e-6)
        rings = [[(max(r, 1e-7) * math.cos(2 * pi * j / n), max(r, 1e-7) * math.sin(2 * pi * j / n), z) for j in range(n)] for r, z in prof]
        k.setdefault('caps', cap); return s.loft(rings, mat, at, rot, axis, b=b, **k)
    def ring(s, prof, mat, at=(0, 0, 0), rot=(0, 0, 0), axis='z', n=48, b=0., **k):
        """Lathe of a closed profile that never touches the axis (tyres, rims, collars)."""
        rings = [[(r * math.cos(2 * pi * j / n), r * math.sin(2 * pi * j / n), z) for r, z in prof] for j in range(n)]
        return s.loft(rings, mat, at, rot, axis, closed=True, b=b, **k)
    def cyl(s, r, h, at=(0, 0, 0), mat=None, axis='z', rot=(0, 0, 0), r2=None, b=.001, n=32, **k):
        r2 = r if r2 is None else r2
        return s.lathe([(r, -h / 2), (r2, h / 2)], mat, at, rot, axis, n, b=min(b, h * .4, max(r, r2) * .4), **k)
    def pipe(s, ro, ri, h, at=(0, 0, 0), mat=None, axis='z', rot=(0, 0, 0), b=.0006, n=32, **k):
        return s.ring([(ri, -h / 2), (ro, -h / 2), (ro, h / 2), (ri, h / 2)], mat, at, rot, axis, n, b=b, **k)
    def torus(s, R, r, at, mat, axis='z', rot=(0, 0, 0), n=48, m=12, **k):
        return s.ring([(R + r * math.cos(2 * pi * i / m), r * math.sin(2 * pi * i / m)) for i in range(m)], mat, at, rot, axis, n, **k)
    def ball(s, r, at, mat, squash=1., n=24, axis='z', rot=(0, 0, 0), **k):
        return s.lathe([(r * math.sin(pi * i / (n // 2)), -r * squash * math.cos(pi * i / (n // 2))) for i in range(n // 2 + 1)], mat, at, rot, axis, n, **k)
    def tube(s, pts, r, mat, n=16, closed=False, sect=None, up=None, twist=0., caps=(True, True), b=0., tool=False, at=(0, 0, 0), rot=(0, 0, 0), **k):
        """Sweep a circle (or section [(x,y)], x sideways and y along `up`) along points; r may vary by point."""
        P = [Vector(p) for p in pts]; N = len(P); T = []
        for i in range(N):
            a = P[i - 1] if (i or closed) else P[0]; c = P[(i + 1) % N] if (i < N - 1 or closed) else P[-1]; T.append((c - a).normalized())
        u = Vector(up) if up else (Vector((0, 0, 1)) if abs(T[0].z) < .9 else Vector((0, 1, 0))); u = (u - T[0] * u.dot(T[0])).normalized(); rings = []
        for i in range(N):
            if i: u = T[i - 1].rotation_difference(T[i]) @ u
            if up and abs(Vector(up).normalized().dot(T[i])) < .97: u = Vector(up)
            u = (u - T[i] * u.dot(T[i])).normalized(); w = T[i].cross(u); ri = r[i] if isinstance(r, (list, tuple)) else r; an = twist * i / N; c, q = math.cos(an), math.sin(an)
            S = [(x * ri * c - y * ri * q, x * ri * q + y * ri * c) for x, y in (sect or [(math.cos(2 * pi * j / n), math.sin(2 * pi * j / n)) for j in range(n)])]
            rings.append([P[i] + w * x + u * y for x, y in S])
        return s.loft(rings, mat, at, rot, caps=caps, closed=closed, b=b, tool=tool, **k)
    def extr(s, poly, d, mat, at=(0, 0, 0), rot=(0, 0, 0), axis='z', holes=(), b=.001, seg=2, tool=False, **k):
        """Extrude a 2D outline by d, centred; holes are outlines cut through."""
        bm = bmesh.new(); lo = [bm.verts.new((p[0], p[1], -d / 2)) for p in poly]; f = bm.faces.new(lo)
        r = bmesh.ops.extrude_face_region(bm, geom=[f]); bmesh.ops.translate(bm, verts=[v for v in r['geom'] if isinstance(v, bmesh.types.BMVert)], vec=(0, 0, d))
        T = TR(at, rot, axis)
        if tool: return s._tool(bm, T)
        cut = list(k.pop('cut', None) or [])
        for h in holes: cut.append(s.extr(h, d * 3, None, tool=True))
        return s.add(bm, mat, T, b, seg, cut=cut, **k)
    def circ(s, r, x=0, y=0, n=24): return [(x + r * math.cos(2 * pi * i / n), y + r * math.sin(2 * pi * i / n)) for i in range(n)]
    def sheet(s, f, nu, nv, mat, th=.002, wrap=False, **k):
        """Surface f(u,v) for u,v in 0..1 with thickness."""
        bm = bmesh.new(); L = bm.loops.layers.uv.new('mat'); V = [[bm.verts.new(f(i / nu, j / nv)) for j in range(nv + (0 if wrap else 1))] for i in range(nu + 1)]
        W = lambda a: a % nv if wrap else a
        lu = sum((V[i + 1][nv // 2].co - V[i][nv // 2].co).length for i in range(nu)); lv = sum((V[nu // 2][W(j + 1)].co - V[nu // 2][j].co).length for j in range(nv)); o = s.r.uniform(0, 9)
        for i in range(nu):
            for j in range(nv):
                q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                try: fc = bm.faces.new([V[a][W(c)] for a, c in q])
                except ValueError: continue
                for l, (a, c) in zip(fc.loops, q): l[L].uv = (a / nu * lu + o, c / nv * lv + o)
        return s.add(bm, mat, uvdone=True, solid=th, **k)
    def text(s, t, size, at, mat, rot=(0, 0, 0), d=.0006, bold=True, sx=1., w=0.):
        c = bpy.data.curves.new('t', 'FONT'); c.body = t; c.size = size; c.extrude = d / 2; c.align_x = 'CENTER'; c.align_y = 'CENTER'; c.resolution_u = 10 if size > .1 else 5 if size > .02 else 3; c.offset = size * w
        o = bpy.data.objects.new('t', c); bpy.context.collection.objects.link(o); dg = bpy.context.evaluated_depsgraph_get(); me = bpy.data.meshes.new_from_object(o.evaluated_get(dg)); bpy.data.objects.remove(o)
        bm = bmesh.new(); bm.from_mesh(me); [bm.loops.layers.uv.remove(x) for x in list(bm.loops.layers.uv)]
        if bold: bmesh.ops.scale(bm, verts=bm.verts, vec=(1.06 * sx, 1, 1))
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
        return s.add(bm, mat, TR(at, rot), smooth=False)
    # fasteners; the head looks along `axis` after `rot`
    def hexbolt(s, r, at, mat, axis='z', rot=(0, 0, 0), h=None, washer=True, spin=None):
        h = h or r * 1.1; a0 = s.rnd(0, 1) if spin is None else spin; T = TR(at, rot, axis); s.stack.append(s.xf); s.xf = s.xf @ T
        if washer: s.cyl(r * 1.75, r * .28, (0, 0, r * .1), mat, n=24, b=r * .06)
        s.lathe([(r * 1.0, r * .2), (r * 1.0, h * .82), (r * .86, h)], mat, n=6, rot=(0, 0, a0 * 60), smooth=False); s.pop()
    def screw(s, r, at, mat, axis='z', rot=(0, 0, 0), kind='pan'):
        T = TR(at, rot, axis); s.stack.append(s.xf); s.xf = s.xf @ T; q = s.rnd(0, 90)
        cross = [s.box((r * 1.15, r * .26, r * .8), (0, 0, r * .55), rot=(0, 0, q + a), tool=True) for a in ((0, 90) if kind != 'slot' else (0,))]
        if kind == 'flat': s.lathe([(r, -r * .1), (r, r * .12), (r * .9, r * .2)], mat, n=20, cut=[*cross])
        else: s.lathe([(r, -r * .1), (r, r * .12), (r * .85, r * .42), (r * .45, r * .55), (0, r * .58)], mat, n=20, cut=cross)
        s.pop()
    def rivet(s, r, at, mat, axis='z', rot=(0, 0, 0)):
        s.lathe([(r, 0), (r * .92, r * .35), (r * .6, r * .62), (0, r * .72)], mat, at, rot, axis, n=16)
    def spring(s, r, wire, h, turns, mat, at=(0, 0, 0), rot=(0, 0, 0), axis='z', n=10):
        N = int(turns * 20); s.push(at, rot, axis); s.tube([(r * math.cos(2 * pi * i / 20), r * math.sin(2 * pi * i / 20), h * i / N - h / 2) for i in range(N + 1)], wire, mat, n=n); s.pop()

    # ---------------------------------------------------------- finish
    def finish(s, out, title, tags, res=None, quality=88):
        res = res or RES; C = bpy.context; sel = lambda obs: ([o.select_set(False) for o in C.scene.objects], [o.select_set(True) for o in obs], setattr(C.view_layer.objects, 'active', obs[0]))
        area = 0.
        for o in s.parts:
            me = o.data; area += sum(p.area for p in me.polygons); a = me.uv_layers.new(name='atlas'); me.uv_layers.active = a; a.active_render = True
        side = math.sqrt(area)
        own = [o for o in s.parts if o['uvd']]; auto = [o for o in s.parts if not o['uvd']]
        for o in own:   # strips keep their own mapping; long ones are cut to fit the atlas
            me = o.data; n = len(me.loops); uv = np.empty(n * 2, 'f'); me.uv_layers['mat'].uv.foreach_get('vector', uv); uv = uv.reshape(-1, 2); lim = side * .55
            q = np.empty(n, 'i')
            for p in me.polygons: l = list(p.loop_indices); q[l] = int((uv[l].mean(0)[0] - uv[:, 0].min()) / lim)
            uv = uv - uv.min(0); w = np.ptp(uv[:, 1]) + .02; uv[:, 0] -= q * lim; uv[:, 1] += q * w * 1.1; me.uv_layers['atlas'].uv.foreach_set('vector', uv.ravel())
        if auto:
            sel(auto); bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.uv.smart_project(angle_limit=rad(60), island_margin=0., scale_to_bounds=False, correct_aspect=False); bpy.ops.object.mode_set(mode='OBJECT')
        sel(s.parts); bpy.ops.object.join() if len(s.parts) > 1 else None; ob = C.view_layer.objects.active; me = ob.data
        b0 = [min(v.co[i] for v in me.vertices) for i in range(3)]; b1 = [max(v.co[i] for v in me.vertices) for i in range(3)]; mv = (-(b0[0] + b1[0]) / 2, -(b0[1] + b1[1]) / 2, -b0[2]); me.transform(Matrix.Translation(mv)); s.nodes = [(n, tuple(a + c for a, c in zip(p, mv)) if i else p) for i, (n, p) in enumerate(s.nodes)]
        me.uv_layers.active = me.uv_layers['atlas']; me.uv_layers['atlas'].active_render = True
        # drop kept (glass) faces out of the atlas by shrinking them to a point
        keep = [i for i, m in enumerate(me.materials) if m.get('keep')]
        bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.uv.select_all(action='SELECT')
        bpy.ops.uv.average_islands_scale(); bpy.ops.object.mode_set(mode='OBJECT'); isl = favour_visible(me, set(keep)); U = me.uv_layers['atlas'].uv; flat = np.empty(len(me.loops) * 2, 'f'); U.foreach_get('vector', flat); mine = pack_rects(flat.reshape(-1, 2).copy(), isl, .0013)
        bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.uv.select_all(action='SELECT'); bpy.ops.uv.pack_islands(rotate=True, margin_method='FRACTION', margin=.0013, shape_method='AABB' if len(me.polygons) > 60000 else 'CONCAVE'); bpy.ops.object.mode_set(mode='OBJECT')
        U = me.uv_layers['atlas'].uv; U.foreach_get('vector', flat); big = max(isl, key=len); spread = lambda a: float(np.sqrt(a[big].var(0).sum()))
        print('PACK rects', round(spread(mine), 4), 'blender', round(spread(flat.reshape(-1, 2)), 4), file=sys.stderr)
        if spread(mine) > spread(flat.reshape(-1, 2)): U.foreach_set('vector', mine.ravel())
        w = ob.modifiers.new('w', 'WEIGHTED_NORMAL'); w.keep_sharp = True; w.weight = 60; me.set_sharp_from_angle(angle=rad(48)); bpy.ops.object.modifier_apply(modifier='w')
        # bake
        sc = C.scene; sc.render.engine = 'CYCLES'; sc.cycles.samples = SPP; sc.cycles.use_denoising = False; sc.render.bake.margin = 6; sc.view_settings.view_transform = 'Standard'
        gp = bpy.data.meshes.new('ground'); gp.from_pydata([(-20, -20, -.002), (20, -20, -.002), (20, 20, -.002), (-20, 20, -.002)], [], [(0, 1, 2, 3)]); go = bpy.data.objects.new('ground', gp); C.collection.objects.link(go)
        imgs = {}
        for nm, kind in (('COL', 'EMIT'), ('ORM', 'EMIT'), ('NOR', 'NORMAL')):
            im = bpy.data.images.new(f'{s.name}_{nm.lower()}', *([res // 2 if nm == 'ORM' else res] * 2), alpha=False, float_buffer=False); im.colorspace_settings.name = 'sRGB' if nm == 'COL' else 'Non-Color'; imgs[nm] = im
            for m in me.materials:
                nt = m.node_tree; t = nt.nodes.get('TARGET') or nt.nodes.new('ShaderNodeTexImage'); t.name = 'TARGET'; t.image = im; nt.nodes.active = t
                if not m.get('keep'): nt.links.new(nt.nodes[nm].outputs[0], nt.nodes['OUT'].inputs[0])
            sc.cycles.samples = {'COL': SPP, 'ORM': SPP + 1, 'NOR': 2}[nm]; sc.render.bake.margin = 4 if nm == 'ORM' else 6
            sel([ob]); bpy.ops.object.bake(type=kind); 
            im.pack()
        bpy.data.objects.remove(go)
        fm = bpy.data.materials.new(s.name); fm.use_nodes = True; nt = fm.node_tree; b = nt.nodes['Principled BSDF']; tn = {}
        for k, im in imgs.items(): tn[k] = nt.nodes.new('ShaderNodeTexImage'); tn[k].image = im
        nt.links.new(tn['COL'].outputs[0], b.inputs['Base Color']); sp = nt.nodes.new('ShaderNodeSeparateColor'); nt.links.new(tn['ORM'].outputs[0], sp.inputs[0]); nt.links.new(sp.outputs[1], b.inputs['Roughness']); nt.links.new(sp.outputs[2], b.inputs['Metallic'])
        nmn = nt.nodes.new('ShaderNodeNormalMap'); nmn.uv_map = 'atlas'; nt.links.new(tn['NOR'].outputs[0], nmn.inputs[1]); nt.links.new(nmn.outputs[0], b.inputs['Normal'])
        ks = [me.materials[i] for i in keep]; idx = np.empty(len(me.polygons), 'i'); me.polygons.foreach_get('material_index', idx); new = np.zeros_like(idx)
        for j, i in enumerate(keep):
            new[idx == i] = j + 1; q = ks[j]; q.node_tree.nodes.remove(q.node_tree.nodes['TARGET']); q.name = f'glass_{j + 1}' if j else 'glass'
        me.materials.clear(); [me.materials.append(m) for m in [fm, *ks]]; me.polygons.foreach_set('material_index', new)
        me.uv_layers.remove(me.uv_layers['mat']); me.color_attributes.remove(me.color_attributes['pv'])
        nid = np.empty(len(me.polygons), 'i'); me.attributes['nid'].data.foreach_get('value', nid); tris = sum(len(p.vertices) - 2 for p in me.polygons)
        root = None; objs = []; dims = Vector(ob.dimensions)
        for i, (nm, pv) in enumerate(s.nodes):
            if not (nid == i).any(): continue
            c = ob.copy(); c.data = me.copy(); c.name = nm; C.collection.objects.link(c)
            if len(s.nodes) > 1:
                kn = np.empty((len(c.data.loops), 3), 'f'); c.data.corner_normals.foreach_get('vector', kn.ravel()) if False else None
                bm = bmesh.new(); bm.from_mesh(c.data); L = bm.faces.layers.int['nid']; bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[L] != i], context='FACES'); bm.to_mesh(c.data); bm.free()
            c.data.attributes.remove(c.data.attributes['nid']); c.data.transform(Matrix.Translation([-x for x in pv])); c.location = pv
            if root: c.parent = root
            else: root = c
            objs.append(c)
        bpy.data.objects.remove(ob); sel(objs); os.makedirs(out, exist_ok=True); path = os.path.join(out, s.name + '.glb')
        bpy.ops.export_scene.gltf(filepath=path, use_selection=True, export_format='GLB', export_image_format='JPEG', export_jpeg_quality=quality, export_tangents=False, export_animations=False, export_apply=False)
        patch(path); e = {'title': title, 'tags': sorted(tags), 'size_m': [round(dims.x, 3), round(dims.z, 3), round(dims.y, 3)], 'triangles': tris, 'bytes': os.path.getsize(path), 'moving_parts': [o.name for o in objs][1:], 'sources': {}}
        e['own_textures'] = True
        if not e['moving_parts']: del e['moving_parts']
        return e


def favour_visible(me, keep):
    """Shrink UV islands nobody sees (butt joints, insides, undersides) so the visible ones get more texels."""
    from mathutils.bvhtree import BVHTree
    P = [v.co.copy() for v in me.vertices]; polys = me.polygons; bvh = BVHTree.FromPolygons(P, [tuple(p.vertices) for p in polys]); size = max((max(v[i] for v in P) - min(v[i] for v in P)) for i in range(3))
    dirs = [Vector((math.cos(a) * r, math.sin(a) * r, z)) for z, r, a in [((i + .5) / 9, math.sqrt(1 - ((i + .5) / 9) ** 2), i * 2.39996) for i in range(9)]]; zmin = min(v.z for v in P)
    uvl = me.uv_layers['atlas'].uv; n = len(me.loops); uv = np.empty(n * 2, 'f'); uvl.foreach_get('vector', uv); uv = uv.reshape(-1, 2)
    par = list(range(len(polys)))
    def find(a):
        while par[a] != a: par[a] = par[par[a]]; a = par[a]
        return a
    seen = {}
    for p in polys:
        L = list(p.loop_indices); V = list(p.vertices)
        for i in range(len(V)):
            a, b = L[i], L[(i + 1) % len(L)]; u, w = V[i], V[(i + 1) % len(V)]; ka, kb = (u, round(float(uv[a, 0]), 5), round(float(uv[a, 1]), 5)), (w, round(float(uv[b, 0]), 5), round(float(uv[b, 1]), 5)); k = (ka, kb) if ka < kb else (kb, ka)
            if k in seen: par[find(p.index)] = find(seen[k])
            else: seen[k] = p.index
    acc = {}
    for p in polys:
        r = find(p.index); q = p.normal.to_track_quat('Z', 'Y'); c = p.center + p.normal * size * 2e-4; hit = 0
        for d in dirs:
            d = q @ d
            if d.z < 0 and (c.z - zmin) < -d.z * size * .5: hit += .6    # looks at the floor
            elif bvh.ray_cast(c, d, size)[0] is not None: hit += 1
        a = acc.setdefault(r, [0., 0., []]); a[0] += p.area; a[1] += p.area * (1 - hit / len(dirs)); a[2].extend(p.loop_indices)
    # slivers can come out of the unwrap absurdly long: hold every island to its real length
    vi = np.empty(n, 'i'); me.loops.foreach_get('vertex_index', vi); co = np.array(P); ua = np.zeros(len(polys)); pa = np.array([p.area for p in polys])
    for p in polys: q = uv[list(p.loop_indices)]; ua[p.index] = abs(np.dot(q[:, 0], np.roll(q[:, 1], -1)) - np.dot(q[:, 1], np.roll(q[:, 0], -1))) / 2
    good = pa > np.quantile(pa, .5); k = math.sqrt(ua[good].sum() / pa[good].sum())
    for ar, op, L in acc.values():
        d3 = np.linalg.norm(np.ptp(co[vi[L]], axis=0)); d2 = np.linalg.norm(np.ptp(uv[L], axis=0))
        if d2 > 1.8 * k * d3 and d2 > 0: m = uv[L].mean(0); uv[L] = m + (uv[L] - m) * (k * d3 / d2)
    for ar, op, L in acc.values():
        v = op / max(ar, 1e-12); f = .25 if v < .03 else .5 if v < .12 else .75 if v < .3 else 1.
        if f < 1: m = uv[L].mean(0); uv[L] = m + (uv[L] - m) * f
    uvl.foreach_set('vector', uv.ravel()); return [np.array(a[2]) for a in acc.values()]


def pack_rects(uv, isl, pad):
    """Pack islands as upright rectangles on a skyline; planks and strips fill the square far better this way."""
    A = [math.pi / 2 * i / 12 for i in range(12)]; R = []
    for L in isl:
        q = uv[L]; best = None
        for a in A:
            c, s = math.cos(a), math.sin(a); x, y = q[:, 0] * c - q[:, 1] * s, q[:, 0] * s + q[:, 1] * c; w, h = float(np.ptp(x)), float(np.ptp(y))
            if best is None or w * h < best[0] * .98: best = (w * h, w, h, x, y)
        _, w, h, x, y = best
        if h > w: x, y, w, h = y, -x, h, w
        uv[L, 0] = x - x.min(); uv[L, 1] = y - y.min(); R.append((w, h))
    order = sorted(range(len(R)), key=lambda i: (-max(R[i]), -R[i][1]))
    def attempt(k):
        sky = [[0., 0., 1.]]; out = {}     # x, y, width
        for i in order:
            w0, h0 = R[i][0] * k + 2 * pad, R[i][1] * k + 2 * pad; best = None
            for turn, (w, h) in enumerate(((w0, h0), (h0, w0))):
                for a in range(len(sky)):
                    x = sky[a][0]
                    if x + w > 1.: break
                    y = 0.; b = a; left = w
                    while left > 1e-9: y = max(y, sky[b][1]); left -= sky[b][2]; b += 1
                    if y + h <= 1. and (best is None or (y + h, x) < best[:2]): best = (y + h, x, y, w, h, turn)
            if best is None: return None
            top, x, y, w, h, turn = best; out[i] = (x, y, turn); new = []
            for sx, sy, sw in sky:
                if sx + sw <= x + 1e-12 or sx >= x + w - 1e-12: new.append([sx, sy, sw]); continue
                if sx < x: new.append([sx, sy, x - sx])
                if sx + sw > x + w: new.append([x + w, sy, sx + sw - x - w])
            new.append([x, top, w]); new.sort(); sky = [new[0]]
            for q in new[1:]:
                if abs(q[1] - sky[-1][1]) < 1e-9: sky[-1][2] += q[2]
                else: sky.append(q)
        return out
    k = 1.05 / math.sqrt(sum(w * h for w, h in R)); lo = 0.; res = None
    k = min(k, .99 / max(max(r) for r in R)); hi = k; step_ = .93
    while res is None: res = attempt(k); lo = k; hi = k / step_ if res else hi; k *= step_
    for _ in range(3):
        m = (lo + hi) / 2; t = attempt(m)
        if t: res, lo = t, m
        else: hi = m
    for i, L in enumerate(isl):
        x, y, turn = res[i]; u, v = uv[L, 0] * lo, uv[L, 1] * lo
        if turn: u, v = R[i][1] * lo - v, u
        uv[L, 0] = u + x + pad; uv[L, 1] = v + y + pad
    return uv


def patch(path):
    """Point occlusion at the red channel of the packed map."""
    d = open(path, 'rb').read(); n = struct.unpack('<I', d[12:16])[0]; j = json.loads(d[20:20 + n]); rest = d[20 + n:]
    for m in j['materials']:
        t = m.get('pbrMetallicRoughness', {}).get('metallicRoughnessTexture')
        if t: m['occlusionTexture'] = {'index': t['index']}; m.pop('doubleSided', None)
    j['asset']['generator'] = 'Lexi-assets realistic garage and garden set'
    b = json.dumps(j, separators=(',', ':')).encode(); b += b' ' * (-len(b) % 4)
    open(path, 'wb').write(struct.pack('<4sIIII', b'glTF', 2, 20 + len(b) + len(rest), len(b), 0x4E4F534A) + b + rest)
