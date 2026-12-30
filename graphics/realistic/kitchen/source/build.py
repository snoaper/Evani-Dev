"""python build.py [id ...]  Builds the kitchen set, or only the named models, each in its own process."""
import importlib, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
FILES = [p.stem for p in sorted(HERE.glob('m_*.py'))]


def one(id):
    import kit
    for f in FILES:
        m = importlib.import_module(f)
        if id in m.MODELS:
            fn, title, tags = m.MODELS[id]
            kit.reset(); fn()
            e = kit.finish(id, title, tags.split())
            print(f"{id}: {e['triangles']} tris, {e['bytes']/1e6:.2f} MB, {e['size_m']}")
            print('ENTRY '+json.dumps(e))
            return
    raise SystemExit('unknown model '+id)


def main(ids):
    import ast
    if not ids:
        for f in FILES:
            for n in ast.parse((HERE/f'{f}.py').read_text()).body:
                if isinstance(n, ast.Assign) and n.targets[0].id == 'MODELS': ids += [k.value for k in n.value.keys]
    def run(i): return i, subprocess.run([sys.executable, __file__, '--one', i], capture_output=True, text=True)
    idx = HERE.parent/'index.json'
    data = json.loads(idx.read_text()) if idx.exists() else {}
    bad = 0
    with ThreadPoolExecutor(3) as ex:
        for i, r in ex.map(run, ids):
            got = [l for l in r.stdout.splitlines() if l.startswith('ENTRY ')]
            if got: data[i] = json.loads(got[0][6:]); print('\n'.join(l for l in r.stdout.splitlines() if l.startswith((i, '  '+i))))
            else: bad += 1; print('FAILED', i, r.stderr.strip().splitlines()[-1], [l.strip() for l in r.stderr.splitlines() if 'm_' in l][-1:])
    idx.write_text(json.dumps(dict(sorted(data.items())), indent=1, ensure_ascii=False)+'\n')
    return bad


if __name__ == '__main__':
    if sys.argv[1:2] == ['--one']: one(sys.argv[2])
    else: sys.exit(main(sys.argv[1:]))
