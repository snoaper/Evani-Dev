"""Check finished models. Usage: python3 check.py [category ...]. Needs no Blender."""
import json
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES, MAX_TRIS = 8_000_000, 100_000
OK_REQUIRED = set()


def check(path, entry):
    b = path.read_bytes()
    if b[:4] != b'glTF' or struct.unpack('<I', b[8:12])[0] != len(b):
        return ['not a complete GLB']
    n = struct.unpack('<I', b[12:16])[0]
    j, bad = json.loads(b[20:20 + n]), []
    if len(b) > MAX_BYTES:
        bad.append(f'{len(b) / 1e6:.1f} MB is over {MAX_BYTES / 1e6:.0f} MB')
    if set(j.get('extensionsRequired', [])) - OK_REQUIRED:
        bad.append('needs extensions ' + ', '.join(j['extensionsRequired']))
    if any('uri' in x for x in j.get('images', []) + j.get('buffers', [])):
        bad.append('points at outside files')
    acc, tris = j['accessors'], 0
    for m in j.get('meshes', []):
        for p in m['primitives']:
            tris += acc[p.get('indices', p['attributes']['POSITION'])]['count'] // 3
            if 'material' not in p:
                bad.append(f"{m.get('name')} has no material")
            elif 'baseColorTexture' in j['materials'][p['material']].get('pbrMetallicRoughness', {}) \
                    and 'TEXCOORD_0' not in p['attributes']:
                bad.append(f"{m.get('name')} is textured but has no UVs")
    if tris > MAX_TRIS:
        bad.append(f'{tris} triangles is over {MAX_TRIS}')
    if not entry:
        bad.append('missing from index.json')
    else:
        if entry['bytes'] != len(b):
            bad.append('index.json is out of date')
        if max(entry['size_m']) > 40 or max(entry['size_m']) < .01:
            bad.append(f"odd size {entry['size_m']}")
        for k, s in entry['sources'].items():
            if s.get('licence') != 'CC0-1.0' or not s.get('url') or not s.get('authors'):
                bad.append(f'source {k} lacks a CC0 licence, link or author')
    if j.get('images') and entry and not entry['sources'] and not entry.get('own_textures'):
        bad.append('has pictures but lists no source; set own_textures if you made them')
    if not (path.parent / 'previews' / f'{path.stem}.jpg').exists():
        bad.append('no preview')
    return bad


cats = sys.argv[1:] or sorted(p.parent.name for p in ROOT.glob('*/index.json'))
count = fails = 0
for c in cats:
    index = json.loads((ROOT / c / 'index.json').read_text())
    for id in index:
        if not (ROOT / c / f'{id}.glb').exists():
            print(f'{c}/{id}: in index.json but has no GLB')
            fails += 1
    for g in sorted((ROOT / c).glob('*.glb')):
        count += 1
        for x in check(g, index.get(g.stem)):
            print(f'{c}/{g.stem}: {x}')
            fails += 1
print(f'{count} models, {fails} problems')
sys.exit(bool(fails))
