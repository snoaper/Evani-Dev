"""Materials, surfaces drawn in code, and the GLB writer. Standard library only.

A triangle's material may end in `@part`; each part becomes its own node, turning about its pivot.
"""
from functools import lru_cache
import fcntl
import json
import math
from pathlib import Path
import random
import struct
import sys
import zlib

from surf import Mesh, unit

ROOT = Path(__file__).resolve().parents[1]

# Linear colour, roughness, metalness, then options: tex (surface, metres), alpha, coat, emit, glass
LIB = {
    'paint': ((.012, .042, .115), .36, .5, dict(coat=1)),
    'glass': ((.010, .016, .014), .03, 0, dict(alpha=.42)),
    'darkglass': ((.02, .022, .022), .04, 0, dict(alpha=.62)),
    'lens': ((.03, .032, .034), .03, 0, dict(alpha=.12)),
    'gap': ((.004, .004, .004), .9, 0, {}),
    'redlens': ((.300, .0020, .0030), .24, 0, dict(coat=.5)),
    'redin': ((.70, .02, .015), .25, 0, dict(emit=(.22, .003, .002), coat=1)),
    'redback': ((.085, .006, .006), .30, .6, {}),
    'carpet': ((.012, .012, .013), .98, 0, dict(tex=('weave', .012))),
    'bedliner': ((.014, .014, .015), .80, 0, dict(tex=('grain', .04))),
    'blue': ((.004, .03, .55), .08, 0, dict(alpha=.80, emit=(.0, .02, .25))),
    'routelight': ((.90, .45, .06), .4, 0, dict(emit=(.95, .42, .03))),
    'stripeyellow': ((.72, .46, .01), .45, 0, {}),
    'lime': ((.05, .35, .03), .3, 0, dict(emit=(.02, .20, .01))),
    'frameblue': ((.02, .06, .22), .3, .2, dict(coat=.6)),
    'dialface': ((.006, .006, .007), .30, 0, {}),
    'dashtrim': ((.075, .078, .082), .34, .5, {}),
    'screenblue': ((.004, .010, .020), .12, 0, dict(emit=(.008, .022, .045), coat=1)),
    'screenmid': ((.02, .05, .09), .2, 0, dict(emit=(.012, .04, .08))),
    'screenlight': ((.10, .25, .32), .2, 0, dict(emit=(.04, .13, .18))),
    'signlight': ((.85, .80, .62), .35, 0, dict(emit=(.55, .48, .30))),
    'steelrim': ((.24, .245, .25), .42, .6, {}),
    'chromerim': ((.72, .73, .74), .08, 1, {}),
    'canvas': ((.42, .36, .26), .95, 0, dict(tex=('weave', .010))),
    'tape': ((.012, .012, .012), .72, 0, dict(tex=('leather', .05))),
    'wicker': ((.30, .17, .075), .72, 0, {}),
    'bottle': ((.55, .58, .60), .35, 0, dict(alpha=.80)),
    'chassis': ((.020, .020, .021), .60, .3, dict(tex=('grain', .06))),
    'gravel': ((.20, .185, .165), .95, 0, dict(tex=('rubber', .10))),
    'cable': ((.45, .02, .02), .45, 0, {}),
    'enginecase': ((.17, .17, .175), .42, .85, dict(tex=('grain', .03))),
    'frame': ((.012, .012, .013), .34, .2, dict(coat=.5)),
    'fork': ((.40, .41, .42), .25, 1, {}),
    'forkgold': ((.62, .36, .085), .28, 1, {}),
    'steelwarm': ((.42, .33, .24), .30, 1, {}),
    'radiator': ((.05, .05, .052), .55, .6, {}),
    'moquette': ((.03, .055, .16), .95, 0, dict(tex=('weave', .02))),
    'yellowrail': ((.78, .55, .02), .35, 0, {}),
    'mirrorglass': ((.02, .024, .026), .04, 0, dict(coat=1)),
    'steelgrey': ((.33, .34, .35), .45, .8, {}),
    'tanleather': ((.26, .10, .035), .50, 0, dict(tex=('leather', .10))),
    'rimyellow': ((.72, .42, .012), .42, 0, dict(coat=.5)),
    'orangetrim': ((.80, .17, .008), .40, 0, dict(coat=.4)),
    'griptape': ((.016, .016, .017), .97, 0, dict(tex=('rubber', .02))),
    'deckpaint': ((.03, .24, .30), .30, 0, dict(coat=.6)),
    'ply1': ((.52, .33, .16), .55, 0, {}),
    'ply2': ((.36, .10, .06), .55, 0, {}),
    'plywood': ((.40, .27, .15), .70, 0, dict(tex=('wood', .60))),
    'cream': ((.76, .73, .62), .42, 0, dict(coat=.3)),
    'galvanised': ((.47, .49, .50), .46, .9, dict(tex=('spangle', .18))),
    'boatpaint': ((.60, .62, .58), .38, 0, dict(coat=.3)),
    'varnish': ((.27, .105, .030), .26, 0, dict(tex=('wood', .50), coat=.8)),
    'plank1': ((.42, .22, .085), .46, 0, dict(tex=('wood', .50), coat=.3)),
    'plank2': ((.36, .175, .065), .48, 0, dict(tex=('wood', .50), coat=.3)),
    'copper': ((.55, .24, .12), .40, 1, {}),
    'rope': ((.50, .40, .24), .92, 0, dict(tex=('weave', .012))),
    'hosered': ((.50, .012, .010), .45, 0, {}),
    'hoseblue': ((.012, .06, .42), .45, 0, {}),
    'white': ((.75, .75, .73), .4, 0, dict(coat=.8)),
    'amber': ((.75, .20, .01), .18, 0, dict(coat=.6)),
    'reflector': ((.30, .31, .32), .28, .8, {}),
    'bulb': ((.34, .37, .42), .03, .3, dict(emit=(.07, .08, .09), coat=1)),
    'drl': ((.9, .92, .95), .2, 0, dict(emit=(.8, .85, .95))),
    'trim': ((.012, .012, .013), .62, 0, dict(tex=('grain', .05))),
    'plastic': ((.016, .016, .017), .70, 0, dict(tex=('grain', .05))),
    'gloss': ((.004, .004, .0045), .08, 0, dict(coat=1)),
    'black': ((.010, .010, .011), .42, 0, {}),
    'liner': ((.006, .006, .006), .95, 0, {}),
    'rubber': ((.013, .013, .0135), .84, 0, dict(tex=('rubber', .06))),
    'tread': ((.014, .014, .0145), .88, 0, dict(tex=('tread', 1))),
    'alloy': ((.46, .47, .48), .27, 1, dict(coat=.4)),
    'steel': ((.52, .52, .52), .28, 1, {}),
    'castiron': ((.10, .095, .09), .62, .8, dict(tex=('grain', .03))),
    'disc': ((.40, .39, .38), .30, 1, {}),
    'caliper': ((.09, .09, .095), .48, .4, {}),
    'chrome': ((.80, .81, .82), .05, 1, {}),
    'cloth': ((.030, .030, .033), .94, 0, dict(tex=('weave', .020))),
    'lining': ((.11, .105, .098), .95, 0, {}),
    'leather': ((.020, .018, .017), .50, 0, dict(tex=('leather', .10))),
    'saddle': ((.016, .015, .0145), .52, 0, dict(tex=('leather', .08))),
    'grip': ((.012, .012, .012), .9, 0, dict(tex=('grain', .03))),
    'plate': ((.72, .72, .70), .38, 0, {}),
    'rimblack': ((.009, .009, .010), .30, .5, {}),
    'chain': ((.20, .185, .17), .36, 1, {}),
    'guard': ((.010, .010, .011), .28, 0, dict(coat=.4)),
}


# How dirty each vehicle is (0 to 1) and how far up the road splash reaches, in metres
DIRT = {None: (.35, .30), 'family-hatchback': (.40, .30), 'executive-saloon': (.22, .26), 'taxi': (.45, .30), 'off-roader': (.95, .52), 'pickup-truck': (.70, .42), 'panel-van': (.55, .40), 'parcel-van': (.60, .42),
        'classic-saloon': (.12, .24), 'roadster': (.12, .22), 'sports-coupe': (.15, .22), 'sports-motorcycle': (.12, .2), 'cruiser-motorcycle': (.12, .2), 'dirt-motorcycle': (.95, .50), 'motor-scooter': (.25, .22),
        'tipper-truck': (.95, .75), 'concrete-mixer': (.90, .70), 'box-truck': (.60, .55), 'curtain-truck': (.60, .55), 'semi-tractor': (.50, .50), 'fire-engine': (.25, .45), 'city-bus': (.45, .45), 'coach': (.30, .45), 'double-decker-bus': (.45, .45),
        'farm-tractor': (.95, .80), 'quad-bike': (.95, .45), 'forklift': (.60, .40), 'wheelbarrow': (.85, .32), 'box-trailer': (.60, .40), 'golf-cart': (.25, .25), 'mountain-bicycle': (.70, .35), 'bmx-bicycle': (.40, .25),
        'rowing-boat': (0, .1), 'wheelchair': (0, .1), 'skateboard': (0, .1), 'electric-scooter': (.30, .16), 'childs-bicycle': (.20, .2)}
DUST = (.200, .168, .130)
GRIMY = {'paint', 'black', 'white', 'alloy', 'steelrim', 'rimblack', 'rimyellow', 'trim', 'chassis', 'guard', 'frame', 'steelgrey', 'enginecase', 'chromerim'}
SPAN = 1.6                                      # one dirt picture covers this many metres along the vehicle


# ---- surfaces ----------------------------------------------------------------

def png(w, h, data, channels=3):
    raw = b''.join(b'\0' + data[y * w * channels:(y + 1) * w * channels] for y in range(h))

    def chunk(k, d):
        return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, {1: 0, 3: 2, 4: 6}[channels], 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))


def _cells(n, count, seed, power=1):
    """Tiling distance to the two nearest of `count` scattered points: pebbles, hide and grain."""
    rnd = random.Random(seed)
    g = max(int(math.sqrt(count)), 1)
    pts = {(i, j): ((i + rnd.random()) / g, (j + rnd.random()) / g) for i in range(g) for j in range(g)}
    out = []
    for y in range(n):
        for x in range(n):
            u, v = x / n, y / n
            i, j, a, b = int(u * g), int(v * g), 9., 9.
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    p = pts[(i + di) % g, (j + dj) % g]
                    dx, dy = abs(p[0] - u), abs(p[1] - v)
                    d = math.hypot(min(dx, 1 - dx), min(dy, 1 - dy)) * g
                    if d < a:
                        a, b = d, a
                    elif d < b:
                        b = d
            out.append(min((b - a) * 2.2, 1) ** power)
    return out


def _noise(n, grid, seed):
    """Smooth tiling noise from -1 to 1."""
    rnd = random.Random(seed)
    g = [[rnd.uniform(-1, 1) for _ in range(grid)] for _ in range(grid)]
    out = []
    for y in range(n):
        v = y / n * grid
        j, fy = int(v), v % 1
        fy = fy * fy * (3 - 2 * fy)
        for x in range(n):
            u = x / n * grid
            i, fx = int(u), u % 1
            fx = fx * fx * (3 - 2 * fx)
            a, b = g[j % grid], g[(j + 1) % grid]
            p, q = i % grid, (i + 1) % grid
            out.append((a[p] * (1 - fx) + a[q] * fx) * (1 - fy) + (b[p] * (1 - fx) + b[q] * fx) * fy)
    return out


@lru_cache(None)
def surface(name):
    """(normal map, occlusion-roughness-metal map) as PNG bytes, both tiling."""
    n = 256
    if name == 'tread':
        w, h = 256, 256
        hgt, slope = [], 3.2
        for y in range(h):
            a = y / h * 2 - 1
            for x in range(w):
                s = (x / w * 6 + abs(a) * .9) % 1
                rib = min(abs(abs(a) - g) for g in (.10, .43))
                groove = min(rib / .035, 1)
                cut = min(min(s, 1 - s) / .05, 1) if abs(a) > .10 else 1
                fine = min(abs((x / w * 24 + a * 3) % 1 - .5) / .10, 1) if .12 < abs(a) < .74 else 1
                hgt.append(min(groove, cut, .55 + .45 * fine))
    else:
        w, h = n, n
        slope = {'grain': 1.1, 'leather': 1.5, 'weave': 2.6, 'rubber': .5, 'turned': .5, 'wood': .28, 'spangle': .16}[name]
        if name == 'grain':
            hgt = _cells(n, 900, 3, .7)
        elif name == 'leather':
            c, d = _cells(n, 700, 5, .6), _noise(n, 9, 6)
            hgt = [p + .25 * q for p, q in zip(c, d)]
        elif name == 'weave':
            hgt = []
            for y in range(n):
                for x in range(n):
                    u, v = x / n * 8, y / n * 8
                    over = (int(u) + int(v)) % 2
                    a, b = (u % 1 - .5), (v % 1 - .5)
                    t = math.sqrt(max(1 - (2 * (a if over else b)) ** 2, 0)) * math.cos((b if over else a) * 2.2)
                    hgt.append(t + .12 * math.sin((b if over else a) * 60 + (a if over else b) * 14))
        elif name == 'wood':
            a, b = _noise(n, 5, 11), _noise(n, 48, 12)
            hgt = [math.sin((y / n * 22 + a[y * n + x] * .8) * 2 * math.pi) * .6 + b[y * n + (x // 12) * 12] * .5 for y in range(n) for x in range(n)]
        elif name == 'spangle':
            hgt = _cells(n, 120, 9, .35)
        elif name == 'rubber':
            a, b = _noise(n, 64, 1), _noise(n, 23, 2)
            hgt = [p + q for p, q in zip(a, b)]
        else:
            rnd = random.Random(4)
            line = [rnd.uniform(-1, 1) for _ in range(n)]
            hgt = [line[y] for y in range(n) for _ in range(n)]
    nor, orm = bytearray(), bytearray()
    lo, hi = min(hgt), max(hgt)
    for y in range(h):
        for x in range(w):
            i = y * w + x
            dx = (hgt[y * w + (x + 1) % w] - hgt[y * w + x - 1 if x else y * w + w - 1]) * slope
            dy = (hgt[((y + 1) % h) * w + x] - hgt[((y - 1) % h) * w + x]) * slope
            k = 1 / math.sqrt(dx * dx + dy * dy + 1)
            # Rows run down the picture and glTF's v runs down too, while green means up
            nor += bytes((int(127.5 + 127.5 * -dx * k), int(127.5 + 127.5 * dy * k), int(127.5 + 127.5 * k)))
            t = (hgt[i] - lo) / (hi - lo)
            orm += bytes((int(150 + 105 * t), int(255 - 38 * t), 255))
    return png(w, h, bytes(nor)), png(w, h, bytes(orm))


# ---- writer ------------------------------------------------------------------

def shade(c):
    """Linear light to an 8-bit sRGB value."""
    c = min(max(c, 0), 1)
    return int(255 * (12.92 * c if c < .0031308 else 1.055 * c ** (1 / 2.4) - .055) + .5)


@lru_cache(None)
def splash(amount, reach):
    """Dirt from 0 to 1 over a picture whose rows run from high up down to the road."""
    w, h = 128, 256
    big, mid, fine = _noise(w, 5, 21), _noise(w, 17, 22), _noise(w, 53, 23)
    rnd, out = random.Random(24), []
    drops = {}
    for _ in range(420):
        x, y, r = rnd.randrange(w), int(h * (1 - min(rnd.expovariate(3.2), .99))), rnd.choice((0, 0, 0, 1))
        for i in range(-r, r + 1):
            drops[(x + i) % w, y] = drops[x, min(y + abs(i), h - 1)] = rnd.uniform(.25, .7)
    for y in range(h):
        z = (1 - (y + .5) / h) * 4 * reach
        for x in range(w):
            n = big[(y % w) * w + x] * .5 + mid[(y * 2 % w) * w + x] * .3 + fine[(y % w) * w + x] * .25
            g = math.exp(-(z / reach) ** 1.35) * (.80 + .55 * n) + .03 * (1 + n) + drops.get((x, y), 0) * math.exp(-z / reach / 1.3) * .8
            out.append(round(min(max(g * amount, 0), .80) * 40) / 40)
    return w, h, out


@lru_cache(None)
def grime(colour, rough, metal, amount, reach):
    """(colour map, coat-roughness-metal map) for one finish under road dirt."""
    w, h, dirt = splash(amount, reach)
    look = {g: (bytes(shade(c + (d - c) * g) for c, d in zip(colour, DUST)), bytes((int(255 * (1 - g)), int(255 * (rough + (.90 - rough) * g ** .6)), int(255 * metal * (1 - g))))) for g in set(dirt)}
    return png(w, h, b''.join(look[g][0] for g in dirt)), png(w, h, b''.join(look[g][1] for g in dirt))


@lru_cache(None)
def dusty(name, colour, amount):
    """Tiling colour map of a tyre: dust sits in the grooves and mottles the sidewall."""
    n = 128
    a, b = _noise(n, 7, 31), _noise(n, 29, 32)
    rows = bytearray()
    for y in range(n):
        for x in range(n):
            g = .16 + .10 * a[y * n + x] + .08 * b[y * n + x]
            if name == 'tread':
                q = y / n * 2 - 1
                s = (x / n * 6 + abs(q) * .9) % 1
                deep = min(min(abs(abs(q) - k) for k in (.10, .43)) / .035, min(s, 1 - s) / .05 if abs(q) > .10 else 1, 1)
                g += .55 * (1 - deep)
            rows += bytes(shade(c + (d - c) * min(max(round(g * 32) / 32, 0), 1) * (.25 + amount)) for c, d in zip(colour, DUST))
    return png(n, n, bytes(rows))


def swap(p):
    """X forward, Z up becomes glTF's front +Z, Y up."""
    return (p[1], p[2], p[0])


def write(mesh, id, title, tags, pivots=None, copies=None, colours=None):
    """Write <id>.glb and its index entry. `pivots` places parts; `copies` lists (node, part, at, half turn)."""
    pivots, lib = pivots or {}, {**LIB, **(colours or {})}
    amount, reach = DIRT.get(id, DIRT[None])
    dirty = {k for k in GRIMY | set(colours or {}) if amount and 'alpha' not in lib[k][3] and 'emit' not in lib[k][3] and lib[k][3].get('tex', ('grain',))[0] == 'grain'}
    groups = {}
    for a, b, c, m in mesh.t:
        mat, _, part = m.partition('@')
        groups.setdefault(part, {}).setdefault(mat, []).append((a, b, c))
    if mesh.v:
        placed, low = {c[1]: c[2][2] for c in copies or []}, 9e9
        for a, b, c, m in mesh.t:
            up = placed.get(m.partition('@')[2], 0)
            low = min(low, mesh.v[a][2] + up, mesh.v[b][2] + up, mesh.v[c][2] + up)
    blob, views, accs, images, texs = bytearray(), [], [], [], []
    mats, matid, meshes, nodes, tris = [], {}, [], [], {}

    def view(data, target=None):
        while len(blob) % 4:
            blob.append(0)
        views.append({'buffer': 0, 'byteOffset': len(blob), 'byteLength': len(data), **({'target': target} if target else {})})
        blob.extend(data)
        return len(views) - 1

    def material(name):
        if name in matid:
            return matid[name]
        col, rough, metal, o = lib[name]
        pbr = {'baseColorFactor': [*col, o.get('alpha', 1)], 'roughnessFactor': rough, 'metallicFactor': metal}
        d, ext = {'name': name, 'pbrMetallicRoughness': pbr}, {}

        def picture(data, label):
            key = zlib.crc32(data)
            known = next((k for k, x in enumerate(images) if x['key'] == key), None)
            if known is None:
                images.append({'key': key, 'name': label, 'mimeType': 'image/png', 'bufferView': view(data)})
                texs.append({'source': len(images) - 1, 'sampler': 1 if label.startswith('dirt') else 0})
                known = len(images) - 1
            return known
        if name in dirty:
            c, r = grime(tuple(col), rough, metal, amount, reach)
            pbr.update(baseColorFactor=[1, 1, 1, 1], roughnessFactor=1, metallicFactor=1, baseColorTexture={'index': picture(c, 'dirt-' + name)}, metallicRoughnessTexture={'index': picture(r, 'dirt-orm-' + name)})
        elif 'tex' in o:
            if o['tex'][0] in ('tread', 'rubber') and name in ('tread', 'rubber') and amount:
                pbr.update(baseColorFactor=[1, 1, 1, 1], baseColorTexture={'index': picture(dusty(name, tuple(col), amount), 'dust-' + name)})
            ids = []
            for data in surface(o['tex'][0]):
                ids.append(picture(data, f"{o['tex'][0]}-{'normal' if not ids else 'orm'}"))
            d['normalTexture'] = {'index': ids[0]}
            d['occlusionTexture'] = {'index': ids[1], 'strength': .6}
            pbr['metallicRoughnessTexture'] = {'index': ids[1]}
        if o.get('emit'):
            d['emissiveFactor'] = list(o['emit'])
        if o.get('alpha', 1) < 1:
            d['alphaMode'] = 'BLEND'
        if o.get('coat'):
            ext['KHR_materials_clearcoat'] = {'clearcoatFactor': o['coat'], 'clearcoatRoughnessFactor': .03}
            if name in dirty:                    # dirt dulls the lacquer too
                ext['KHR_materials_clearcoat']['clearcoatTexture'] = {'index': pbr['metallicRoughnessTexture']['index']}
        if ext:
            d['extensions'] = ext
        mats.append(d)
        matid[name] = len(mats) - 1
        return matid[name]
    placed_parts, order = {c[1] for c in copies or []}, {}
    for part in sorted(groups):
        piv = pivots.get(part, (0, 0, low if not part else 0))
        prims, count = [], 0
        for mat in sorted(groups[part], key=lambda k: ('alpha' in lib[k][3], k)):
            tex, soil = lib[mat][3].get('tex'), mat in dirty
            tex = ('dirt', 1) if soil else tex
            turns = part in placed_parts
            ids, pos, nor, uv, idx = {}, [], [], [], []
            for tri in groups[part][mat]:
                ps = [mesh.v[i] for i in tri]
                axis = 0
                if tex:
                    s = [sum(mesh.n[i][k] for i in tri) for k in range(3)]
                    axis = max(range(2 if soil else 3), key=lambda k: abs(s[k]))
                q = []
                for i, p in zip(tri, ps):
                    custom = mesh.uv.get(i) if hasattr(mesh, 'uv') and not soil else None
                    if soil:                     # u runs along the vehicle, v from high up down to the road
                        z = (.30 + 1.1 * math.hypot(p[0], p[2])) * reach / .3 * .55 if turns else p[2] - low
                        custom = (round(p[1 - axis] / SPAN, 4), round(min(max(1 - z / (4 * reach), .002), .998), 4))
                    key = (tuple(round(x, 5) for x in p), tuple(round(x, 2) for x in mesh.n[i]), axis if custom is None else custom)
                    if key not in ids:
                        ids[key] = len(ids)
                        pos.append(swap(tuple(p[k] - piv[k] for k in range(3))))
                        nor.append(swap(unit(mesh.n[i])))
                        if tex:
                            uv.append(custom or tuple(p[k] / tex[1] for k in range(3) if k != axis))
                    q.append(ids[key])
                if len(set(q)) == 3:
                    idx += q
            if not idx:
                continue
            at = {}
            for key, rows, size in (('POSITION', pos, 3), ('NORMAL', nor, 3), ('TEXCOORD_0', uv, 2)):
                if rows:
                    acc = {'bufferView': view(struct.pack('<%df' % (len(rows) * size), *(x for r in rows for x in r)), 34962),
                           'componentType': 5126, 'count': len(rows), 'type': 'VEC%d' % size}
                    if key == 'POSITION':
                        acc['min'] = [struct.unpack('<f', struct.pack('<f', min(r[k] for r in rows)))[0] for k in range(3)]
                        acc['max'] = [struct.unpack('<f', struct.pack('<f', max(r[k] for r in rows)))[0] for k in range(3)]
                    accs.append(acc)
                    at[key] = len(accs) - 1
            wide = len(pos) > 65535
            accs.append({'bufferView': view(struct.pack('<%d%s' % (len(idx), 'I' if wide else 'H'), *idx), 34963),
                         'componentType': 5125 if wide else 5123, 'count': len(idx), 'type': 'SCALAR'})
            prims.append({'attributes': at, 'indices': len(accs) - 1, 'material': material(mat)})
            count += len(idx) // 3
        meshes.append({'name': part or 'body', 'primitives': prims})
        order[part], tris[part] = len(meshes) - 1, count
        if not any(c[1] == part for c in copies or []):
            nodes.append({'name': part or 'body', 'mesh': order[part], **({'translation': swap((piv[0], piv[1], piv[2] - low))} if part else {})})
    total = sum(tris.values())
    for name, part, at, turn in copies or []:
        nodes.append({'name': name, 'mesh': order[part], 'translation': swap((at[0], at[1], at[2] - low)),
                      **({'rotation': [0, 1, 0, 0]} if turn else {})})
    for part in {c[1] for c in copies or []}:
        total += tris[part] * (sum(c[1] == part for c in copies) - 1)
    doc = {'asset': {'version': '2.0', 'generator': 'lexi-assets vehicles'}, 'scene': 0,
           'scenes': [{'nodes': [len(nodes)]}], 'nodes': nodes + [{'name': id, 'children': list(range(len(nodes)))}],
           'meshes': meshes, 'materials': mats, 'accessors': accs, 'bufferViews': views}
    if images:
        doc.update(images=[{k: v for k, v in x.items() if k != 'key'} for x in images], textures=texs,
                   samplers=[{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 10497}, {'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 33071}])
    if any('extensions' in m for m in mats):
        doc['extensionsUsed'] = ['KHR_materials_clearcoat']
    while len(blob) % 4:
        blob.append(0)
    doc['buffers'] = [{'byteLength': len(blob)}]
    js = json.dumps(doc, separators=(',', ':')).encode()
    js += b' ' * (-len(js) % 4)
    out = struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(blob)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(blob), b'BIN\0') + blob
    (ROOT / f'{id}.glb').write_bytes(out)
    lo, hi = [9e9] * 3, [-9e9] * 3
    for nd in nodes:
        t, r = nd.get('translation', (0, 0, 0)), -1 if 'rotation' in nd else 1
        for p in meshes[nd['mesh']]['primitives']:
            a = accs[p['attributes']['POSITION']]
            for c in (a['min'], a['max']):
                for k in range(3):
                    v = c[k] * (r if k != 1 else 1) + t[k]
                    lo[k], hi[k] = min(lo[k], v), max(hi[k], v)
    entry = {'title': title, 'tags': sorted(tags), 'size_m': [round(hi[k] - lo[k], 3) for k in range(3)],
             'triangles': total, 'bytes': len(out), 'sources': {}, 'own_textures': True}
    index = ROOT / 'index.json'
    with open(index, 'a+') as f:                 # locked, so several vehicles can build at once
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        data = {**json.loads(f.read() or '{}'), id: entry}
        f.truncate(0)
        f.write(json.dumps(dict(sorted(data.items())), indent=1, ensure_ascii=False) + '\n')
    print(f'{id}: {total} tris, {len(out) / 1e6:.2f} MB, {entry["size_m"]} m')
