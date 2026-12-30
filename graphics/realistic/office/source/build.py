"""Build the office set: python3 build.py [id ...]. Runs four models at a time."""
import concurrent.futures as cf, importlib, subprocess, sys, zlib
from pathlib import Path
HERE = Path(__file__).parent
MODS = sorted(p.stem for p in HERE.glob('models_*.py'))


def models():
    out = {}
    for m in MODS: out.update(importlib.import_module(m).MODELS)
    return out


if sys.argv[1:2] == ['--one']:
    import kit
    fn, title, tags = models()[sys.argv[2]]
    kit.reset(zlib.crc32(sys.argv[2].encode())); kit.finish(sys.argv[2], title, tags, **(fn() or {}))
else:
    ids = sys.argv[1:] or list(models())
    def go(i):
        r = subprocess.run([sys.executable, __file__, '--one', i], capture_output=True, text=True)
        return i, r.returncode, [l for l in r.stdout.splitlines() if l.startswith(i)], r.stderr[-1500:]
    bad = 0
    with cf.ThreadPoolExecutor(4) as ex:
        for i, c, o, e in ex.map(go, ids): print(*(o or [i, 'FAILED', e])); bad += bool(c)
    sys.exit(bool(bad))
