"""Build the genre kits. Usage: build.py [--batch 01 02] [--only NAME ...] [--check]

--check rebuilds in memory order and compares with the files on disk instead of writing them.
"""
import argparse
import filecmp
import importlib
import json
from multiprocessing import Pool
from pathlib import Path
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
        forge.begin(a['name'])
        a['build']()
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
        if not 150 <= row['triangles'] <= 30000:
            note += f" triangles {row['triangles']}"
        if row['bytes'] > 900000:
            note += f" bytes {row['bytes']}"
        if fight:
            note += f' coplanar {fight}'
        return i, dict(file=rel, name=a['name'], theme=a['theme'], batch=int(a['batch'][6:8]), genres=a['genres'],
                       words=a['words'], **row), note
    except Exception:
        return i, None, traceback.format_exc(limit=-3)


def main():
    q = argparse.ArgumentParser(description=__doc__)
    q.add_argument('--batch', nargs='*')
    q.add_argument('--only', nargs='*')
    q.add_argument('--check', action='store_true')
    o = q.parse_args()
    assets = load()
    jobs = [(i, o.check) for i, a in enumerate(assets)
            if (not o.batch or a['batch'][6:8] in o.batch) and (not o.only or a['name'] in o.only)]
    index = KITS/'index.json'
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
