"""Build models into this category. Usage: build.py [name ...]   REAL_RES and REAL_SPP lower the bake for drafts."""
import fcntl, glob, importlib, json, os, sys, time, traceback
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from forge import Model

OUT = Path(os.environ.get('REAL_OUT', HERE.parent)); names = sys.argv[1:]
models = {}
for m in sorted(HERE.glob('[a-z]_*.py')):
    models.update({f.__name__.replace('_', '-'): (f, *v) for f, v in importlib.import_module(m.stem).ALL.items()})
bad = 0
for n in names or models:
    f, title, tags = models[n]; t = time.time()
    try:
        M = Model(n); f(M); e = M.finish(str(OUT), title, tags.split())
        with open('/tmp/realistic-index.lock', 'w') as lk:
            fcntl.flock(lk, fcntl.LOCK_EX); idx = OUT / 'index.json'
            d = json.loads(idx.read_text()) if idx.exists() else {}; d[n] = e
            idx.write_text(json.dumps(dict(sorted(d.items())), indent=1, ensure_ascii=False) + '\n')
        print(f"DONE {n}: {e['triangles']} tris, {e['bytes'] / 1e6:.2f} MB, {e['size_m']} m, {time.time() - t:.0f} s", file=sys.stderr, flush=True)
    except Exception:
        bad += 1; print('FAILED', n, file=sys.stderr); traceback.print_exc()
sys.exit(bad)
