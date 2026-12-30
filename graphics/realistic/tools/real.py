"""Shared tools for the realistic set: CC0 surfaces, scene helpers and one exporter.

Blender axes while modelling: metres, Z up, front faces -Y, resting on z = 0.
The exporter turns that into glTF's Y up with the front facing +Z.
"""
import hashlib
import json
import math
import os
from pathlib import Path
import re
import tempfile
import urllib.request

import bpy
import imagequant
from mathutils import Vector
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get('REAL_CACHE', Path.home() / '.cache/realistic-sources'))
API = 'https://api.polyhaven.com'
AGENT = {'User-Agent': 'asset-build-script/1.0'}
MAX_BYTES, MAX_TRIS, MAX_TEX = 8_000_000, 100_000, 2048

_sources = {}


def reset():
    """Empty scene. Call once before each model."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _sources.clear()


def reset_scene():
    """Empty scene that keeps the recorded sources."""
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _get(url, md5=None, name=None):
    CACHE.mkdir(parents=True, exist_ok=True)
    out = CACHE / (name or hashlib.sha1(url.encode()).hexdigest())
    if not out.exists():
        with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=180) as r:
            data = r.read()
        if md5 and hashlib.md5(data).hexdigest() != md5:
            raise SystemExit('Checksum mismatch: ' + url)
        out.parent.mkdir(parents=True, exist_ok=True)
        tmp = out.with_suffix(out.suffix + f'.{os.getpid()}')
        tmp.write_bytes(data)
        tmp.replace(out)
    return out


def _files(asset):
    return json.loads(_get(f'{API}/files/{asset}', name=f'{asset}/files.json').read_text())


def _credit(asset, use):
    info = json.loads(_get(f'{API}/info/{asset}', name=f'{asset}/info.json').read_text())
    _sources[asset] = {'title': info['name'], 'authors': sorted(info['authors']), 'use': use,
                       'url': f'https://polyhaven.com/a/{asset}', 'licence': 'CC0-1.0'}


def haven_maps(asset, res='1k'):
    """Download a Poly Haven texture set. Returns paths by kind: color, normal, arm, alpha."""
    files, out = _files(asset), {}
    for kind, names in (('color', ('Diffuse', 'diff', 'col1', 'col_01', 'coll1')), ('normal', ('nor_gl',)),
                        ('arm', ('arm',)), ('alpha', ('Alpha', 'alpha'))):
        for key in names:
            entry = files.get(key, {}).get(res)
            fmt = entry and ('png' if kind == 'alpha' and 'png' in entry else 'jpg' if 'jpg' in entry else None)
            if fmt:
                f = entry[fmt]
                out[kind] = _get(f['url'], f['md5'], f'{asset}/{Path(f["url"]).name}')
                break
    if 'color' not in out:
        raise SystemExit(f'{asset} has no colour map; it offers {list(files)}')
    _credit(asset, 'surface')
    return out


def material(name, color=(.8, .8, .8), rough=.5, metal=0., maps=None, cutout=False, tint=None,
             normal=1., glass=False, emit=None):
    """PBR material the exporter understands. `maps` is haven_maps(...) or your own {kind: path}.
    `tint` multiplies the colour map. `cutout` alpha-tests the colour map's alpha."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m['real'] = json.dumps({'color': list(color), 'rough': rough, 'metal': metal, 'cutout': cutout,
                            'tint': tint, 'normal': normal, 'glass': glass, 'emit': emit,
                            'maps': {k: str(v) for k, v in (maps or {}).items()}})
    _wire(m)
    return m


def _wire(m, tex=None):
    s = json.loads(m['real'])
    maps = tex or s['maps']
    nt = m.node_tree
    nt.nodes.clear()
    out, b = nt.nodes.new('ShaderNodeOutputMaterial'), nt.nodes.new('ShaderNodeBsdfPrincipled')
    nt.links.new(b.outputs[0], out.inputs[0])
    b.inputs['Base Color'].default_value = (*s['color'], 1)
    b.inputs['Roughness'].default_value = s['rough']
    b.inputs['Metallic'].default_value = s['metal']
    if s['glass']:
        b.inputs['Transmission Weight'].default_value = 1
        b.inputs['IOR'].default_value = 1.45
    if s['emit']:
        b.inputs['Emission Color'].default_value = (*s['emit'][:3], 1)
        b.inputs['Emission Strength'].default_value = s['emit'][3]

    def image(kind, data):
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = bpy.data.images.load(str(maps[kind]), check_existing=True)
        n.image.colorspace_settings.name = 'Non-Color' if data else 'sRGB'
        return n
    if 'color' in maps:
        n = image('color', False)
        src = n.outputs[0]
        if s['tint']:
            mix = nt.nodes.new('ShaderNodeMix')
            mix.data_type, mix.blend_type = 'RGBA', 'MULTIPLY'
            mix.inputs[0].default_value = 1
            mix.inputs[7].default_value = (*s['tint'], 1)
            nt.links.new(src, mix.inputs[6])
            src = mix.outputs[2]
        nt.links.new(src, b.inputs['Base Color'])
        if s['cutout']:
            r = nt.nodes.new('ShaderNodeMath')
            r.operation = 'ROUND'
            nt.links.new(n.outputs[1], r.inputs[0])
            nt.links.new(r.outputs[0], b.inputs['Alpha'])
    if 'normal' in maps:
        n, nm = image('normal', True), nt.nodes.new('ShaderNodeNormalMap')
        nm.inputs['Strength'].default_value = s['normal']
        nt.links.new(n.outputs[0], nm.inputs['Color'])
        nt.links.new(nm.outputs[0], b.inputs['Normal'])
    if 'arm' in maps:
        n, sep = image('arm', True), nt.nodes.new('ShaderNodeSeparateColor')
        nt.links.new(n.outputs[0], sep.inputs[0])
        nt.links.new(sep.outputs[1], b.inputs['Roughness'])
        nt.links.new(sep.outputs[2], b.inputs['Metallic'])
        g = bpy.data.node_groups.get('glTF Material Output')
        if not g:
            g = bpy.data.node_groups.new('glTF Material Output', 'ShaderNodeTree')
            g.interface.new_socket('Occlusion', in_out='INPUT', socket_type='NodeSocketFloat')
        gn = nt.nodes.new('ShaderNodeGroup')
        gn.node_tree = g
        nt.links.new(sep.outputs[0], gn.inputs[0])


def _pack(m, tmp, size):
    """Shrink a material's maps to the export size and format."""
    s, out = json.loads(m['real']), {}
    for kind, path in s['maps'].items():
        if kind == 'alpha':
            continue
        img = Image.open(path)
        limit = min(size if kind == 'color' else max(size // 2, 512), MAX_TEX)
        alpha = None
        if s['cutout']:
            if 'alpha' in s['maps']:
                alpha = Image.open(s['maps']['alpha'])
                if alpha.mode.startswith('I'):
                    alpha = Image.fromarray((np.asarray(alpha) >> 8).astype('uint8'))
                alpha = alpha.convert('L').resize(img.size, Image.LANCZOS)
            elif img.mode == 'RGBA':
                alpha = img.getchannel('A')
        img = img.convert('RGB')
        scale = min(1, limit / max(img.size))
        dim = tuple(max(1, round(v * scale)) for v in img.size)
        img = img.resize(dim, Image.LANCZOS)
        name = re.sub(r'\W+', '-', m.name) + '-' + kind
        if kind == 'color' and alpha is not None:
            img.putalpha(alpha.resize(dim, Image.LANCZOS))
            p = tmp / (name + '.png')
            imagequant.quantize_pil_image(img, dithering_level=.7, max_colors=256).save(p, optimize=True)
        else:
            p = tmp / (name + '.jpg')
            img.save(p, quality=90 if kind != 'arm' else 85, subsampling=0 if kind == 'normal' else 2)
        out[kind] = p
    return out


def meshes():
    return [o for o in bpy.context.scene.objects if o.type == 'MESH' and not o.hide_render]


def triangles(objs=None):
    dg, n = bpy.context.evaluated_depsgraph_get(), 0
    for o in objs or meshes():
        me = o.evaluated_get(dg).to_mesh()
        me.calc_loop_triangles()
        n += len(me.loop_triangles)
    return n


def bounds(objs=None):
    dg = bpy.context.evaluated_depsgraph_get()
    pts = [o.matrix_world @ v.co for o in objs or meshes() for v in o.evaluated_get(dg).data.vertices]
    a = np.array([tuple(p) for p in pts])
    return a.min(0), a.max(0)


def ground(objs=None):
    """Move the whole model so it is centred on x, y and rests on z = 0."""
    bpy.context.view_layer.update()
    lo, hi = bounds(objs)
    d = Vector((-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2]))
    for o in (objs or meshes()):
        if o.parent is None:
            o.location += d
    bpy.context.view_layer.update()


def export(category, id, title, tags, tex=2048, centre=True):
    """Write <category>/<id>.glb and its entry in <category>/index.json."""
    if centre:
        ground()
    folder = ROOT / category
    folder.mkdir(parents=True, exist_ok=True)
    glb = folder / f'{id}.glb'
    used = {m for o in meshes() for m in o.data.materials if m}
    with tempfile.TemporaryDirectory() as t:
        for m in used:
            if 'real' not in m:
                raise SystemExit(f'{m.name}: make materials with real.material()')
            _wire(m, _pack(m, Path(t), tex))
            del m['real']
        bpy.ops.export_scene.gltf(filepath=str(glb), export_format='GLB', export_apply=True, export_yup=True,
                                  export_tangents=False, export_animations=False, export_extras=False,
                                  export_image_format='AUTO', use_renderable=True)
    lo, hi = bounds()
    entry = {'title': title, 'tags': sorted(tags), 'size_m': [round(float(hi[i] - lo[i]), 3) for i in (0, 2, 1)],
             'triangles': triangles(), 'bytes': glb.stat().st_size,
             'sources': dict(sorted(_sources.items()))}
    idx = folder / 'index.json'
    data = json.loads(idx.read_text()) if idx.exists() else {}
    data[id] = entry
    idx.write_text(json.dumps(dict(sorted(data.items())), indent=1, ensure_ascii=False) + '\n')
    print(f"{id}: {entry['triangles']} tris, {entry['bytes'] / 1e6:.2f} MB, {entry['size_m']} m")
    return glb


# ---- small modelling helpers -------------------------------------------------

def obj(name, verts, faces, mat, uvs=None, smooth=True):
    """Mesh object from lists. `uvs` is one (u, v) per vertex."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(v) for v in verts], [], faces)
    if uvs is not None:
        layer = me.uv_layers.new(name='UVMap')
        idx = np.empty(len(me.loops), dtype=np.int32)
        me.loops.foreach_get('vertex_index', idx)
        layer.data.foreach_set('uv', np.asarray(uvs, dtype=np.float32)[idx].ravel())
    me.materials.append(mat)
    me.polygons.foreach_set('use_smooth', [smooth] * len(me.polygons))
    me.validate()
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def bevel(o, width=.004, segments=3):
    m = o.modifiers.new('bevel', 'BEVEL')
    m.width, m.segments, m.limit_method, m.harden_normals = width, segments, 'ANGLE', True
    return o


def box_uv(o, metres=1.):
    """Project UVs from six sides so one texture repeat covers `metres`."""
    me = o.data
    layer = me.uv_layers.active or me.uv_layers.new(name='UVMap')
    s = o.matrix_world.to_scale()
    for p in me.polygons:
        a = max(range(3), key=lambda i: abs(p.normal[i]))
        u, v = [(1, 2), (0, 2), (0, 1)][a]
        for li in p.loop_indices:
            c = me.vertices[me.loops[li].vertex_index].co
            layer.data[li].uv = (c[u] * s[u] / metres, c[v] * s[v] / metres)
    return o
