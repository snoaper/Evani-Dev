"""Build the kitchenware GLBs and their index entries.

python3 build.py [id ...] [--jobs N]      all models, or the named ones
"""
import argparse, importlib, json, pathlib, subprocess, sys, time
HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent
sys.path.insert(0, str(HERE))
a = argparse.ArgumentParser(); a.add_argument('ids', nargs='*'); a.add_argument('--jobs', type=int, default=1); a = a.parse_args()
import forge
M = {}
for m in sorted(HERE.glob('models_*.py')): M.update(importlib.import_module(m.stem).MODELS)
ids = a.ids or sorted(M)
if a.jobs > 1:
    ps = [subprocess.Popen([sys.executable, __file__, *ids[i::a.jobs]]) for i in range(a.jobs) if ids[i::a.jobs]]
    sys.exit(max(p.wait() for p in ps))
import fcntl
for i in ids:
    fn, title, tags = M[i]; t = time.time()
    tris, size, s = forge.build(i, fn, str(OUT / f'{i}.glb'))
    with open(HERE / '.lock', 'w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX); f = OUT / 'index.json'; d = json.loads(f.read_text()) if f.exists() else {}
        d[i] = {'title': title, 'tags': sorted(tags.split()), 'size_m': [round(float(s[k]), 3) for k in (0, 2, 1)], 'triangles': tris, 'bytes': size, 'sources': {}, 'own_textures': True}
        f.write_text(json.dumps(dict(sorted(d.items())), indent=1, ensure_ascii=False) + '\n')
    print(f'BUILT {i}: {tris} tris, {size / 1e6:.2f} MB, {[round(float(x), 3) for x in s]} m, {time.time() - t:.0f} s', flush=True)
