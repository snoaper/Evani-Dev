"""Build bedroom models. Usage: build.py [--only id ...] [--jobs N] [--list]"""
import argparse
import importlib
from multiprocessing import get_context
from pathlib import Path
import re
import sys
import time
import traceback

FILES = ('beds', 'storage', 'pieces')


def catalogue():
    out = {}
    for f in FILES:
        for k, v in importlib.import_module(f).MODELS.items():
            out[k] = (f, *v)
    return out


def names():
    """Ids in file order, read as text because Blender's module can't be loaded here and again in a worker."""
    here = Path(__file__).parent
    return [i for f in FILES for i in re.findall(r"^@model\('([^']+)'", (here/f'{f}.py').read_text(), re.M)]


def run(id):
    import kit
    f, fn, title, tags, seed = catalogue()[id]
    t = time.time()
    try:
        kit.reset(sum(map(ord, id))*7+seed)
        fn()
        kit.deliver(id, title, tags, 60000)
        return f'{id} {time.time()-t:.0f}s'
    except Exception:
        return f'FAILED {id}\n{traceback.format_exc()}'


if __name__ == '__main__':
    a = argparse.ArgumentParser()
    a.add_argument('--only', nargs='*')
    a.add_argument('--jobs', type=int, default=4)
    a.add_argument('--list', action='store_true')
    a = a.parse_args()
    ids = a.only or names()
    if a.list:
        print('\n'.join(ids))
        sys.exit()
    with get_context('spawn').Pool(a.jobs, maxtasksperchild=1) as p:
        for r in p.imap_unordered(run, ids, 1):
            print(r, flush=True)
