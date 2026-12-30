"""Build bathroom models: build.py [name ...] [--out DIR] [--px 2048]. A draft with --out leaves index.json alone."""
import argparse
import importlib
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).parent))
import forge

HERE = Path(__file__).parent


def catalogue():
    c = {}
    for m in ('fixtures', 'accessories', 'toiletries', 'laundry', 'cleaning'):
        if (HERE/f'{m}.py').exists():
            c.update({f.__name__.replace('_', '-'): f for f in importlib.import_module(m).MODELS})
    return c


if __name__ == '__main__':
    a = argparse.ArgumentParser()
    a.add_argument('names', nargs='*')
    a.add_argument('--out', type=Path)
    a.add_argument('--px', type=int, default=2048)
    a = a.parse_args()
    C = catalogue()
    forge.TMP.mkdir(parents=True, exist_ok=True)
    for n in a.names or C:
        t = time.time()
        forge.reset(n)
        title, tags, kw = C[n]()
        e = forge.finish((a.out or HERE.parent)/f'{n}.glb', title, tags.split(), record=not a.out, **{'px': a.px, **kw})
        print(f"BUILT {n} tris={e['triangles']} MB={e['bytes']/1e6:.2f} size={e['size_m']} parts={e.get('parts')} {time.time()-t:.0f}s", flush=True)
