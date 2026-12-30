"""Build the genre kits. Usage: build.py [--batch 01 02] [--only NAME ...] [--check | --index]

--check rebuilds in memory order and compares with the files on disk instead of writing them.
--index builds nothing: it lists the files as they are, after merging models built elsewhere.
"""
import argparse
import filecmp
import importlib
import json
from multiprocessing import Pool
from pathlib import Path
import struct
import sys
import tempfile
import traceback

import forge

HERE = Path(__file__).resolve().parent
KITS = HERE.parent
GENRES = {g['id'] for g in json.loads((HERE.parents[3]/'catalog/genres.json').read_text())['genres']}


def load():
    for f in sorted(HERE.glob('batch_*.py')):
        importlib.import_module(f.stem)
    names = [a['name'] for a in forge.ASSETS]
    dup = {n for n in names if names.count(n) > 1}
    bad = {g for a in forge.ASSETS for g in a['genres']}-GENRES
    if dup or bad:
        raise SystemExit(f'duplicate names {dup} unknown genres {bad}')
    return forge.ASSETS


def make(job):
    i, check = job
    a = forge.ASSETS[i]
    rel = f"{a['theme']}/{a['name']}.glb"
    try:
        forge.shape(a['name'], a['build'])
        fight = forge.overlaps()
        extras = {'genres': a['genres'], 'license': 'MIT'}
        if check:
            with tempfile.TemporaryDirectory() as t:
                p = Path(t)/'x.glb'
                row = forge.write(p, a['name'], extras)
                note = '' if (KITS/rel).exists() and filecmp.cmp(p, KITS/rel, shallow=False) else 'differs from disk'
        else:
            (KITS/a['theme']).mkdir(exist_ok=True)
            row = forge.write(KITS/rel, a['name'], extras)
            note = ''
        if not 150 <= row['triangles'] <= 60000:
            note += f" triangles {row['triangles']}"
        if row['bytes'] > 3000000:
            note += f" bytes {row['bytes']}"
        if fight:
            note += f' coplanar {fight}'
        return i, dict(file=rel, name=a['name'], theme=a['theme'], batch=int(a['batch'][6:8]), genres=a['genres'],
                       words=a['words'], **row), note
    except Exception:
        return i, None, traceback.format_exc(limit=-3)


def measure(a):
    """The index row of a model that is already on disk."""
    rel = f"{a['theme']}/{a['name']}.glb"
    raw = (KITS/rel).read_bytes()
    doc = json.loads(raw[20:20+struct.unpack('<I', raw[12:16])[0]])
    acc, tris, verts = doc['accessors'], 0, 0
    lo, hi = [1e9]*3, [-1e9]*3
    for n in doc['nodes']:
        off = n.get('translation', (0, 0, 0))
        for p in doc['meshes'][n['mesh']]['primitives'] if 'mesh' in n else ():
            q = acc[p['attributes']['POSITION']]
            tris, verts = tris+acc[p['indices']]['count']//3, verts+q['count']
            lo = [min(x, y+o) for x, y, o in zip(lo, q['min'], off)]
            hi = [max(x, y+o) for x, y, o in zip(hi, q['max'], off)]
    s = [round(h-l, 3) for l, h in zip(lo, hi)]
    return dict(file=rel, name=a['name'], theme=a['theme'], batch=int(a['batch'][6:8]), genres=a['genres'], words=a['words'], triangles=tris, vertices=verts,
                size_m=[s[0], s[2], s[1]], bytes=len(raw), nodes=[n['name'] for n in doc['nodes'][1:]])


def main():
    q = argparse.ArgumentParser(description=__doc__)
    q.add_argument('--batch', nargs='*')
    q.add_argument('--only', nargs='*')
    q.add_argument('--check', action='store_true')
    q.add_argument('--index', action='store_true')
    o = q.parse_args()
    assets = load()
    jobs = [(i, o.check) for i, a in enumerate(assets)
            if (not o.batch or a['batch'][6:8] in o.batch) and (not o.only or a['name'] in o.only)]
    index = KITS/'index.json'
    if o.index:
        rows = [measure(a) for a in assets]
        index.write_text('{"assets": [\n'+',\n'.join(json.dumps(r) for r in rows)+'\n]}\n')
        big = [r['name'] for r in rows if r['triangles'] > 60000 or r['bytes'] > 3000000]
        print(f"{len(rows)} in index, {sum(r['bytes'] for r in rows)/1e6:.1f} MB, over the limits: {big}")
        return
    rows = {r['name']: r for r in json.loads(index.read_text())['assets']} if index.exists() else {}
    bad = 0
    with Pool() as pool:
        for i, row, note in pool.imap(make, jobs, chunksize=2):
            if note:
                bad += 1
                print(assets[i]['name'], note)
            if row:
                rows[row['name']] = row
    if not o.check:
        known = [a['name'] for a in assets]
        rows = [rows[n] for n in known if n in rows]
        index.write_text('{"assets": [\n'+',\n'.join(json.dumps(r) for r in rows)+'\n]}\n')
    done = [rows[n] for n in rows] if isinstance(rows, dict) else rows
    print(f"{len(jobs)} processed, {bad} flagged, {len(done)} in index, {sum(r['bytes'] for r in done)/1e6:.1f} MB")
    sys.exit(bool(bad))


if __name__ == '__main__':
    main()
