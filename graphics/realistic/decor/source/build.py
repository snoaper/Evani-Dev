"""Build and picture decor models: build.py [id ...] [--no-render] [--size 640] [--close]
Each model runs in its own process, four at a time."""
import argparse, subprocess, sys, importlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import kit
for p in sorted(Path(__file__).parent.glob('models_*.py')): importlib.import_module(p.stem)
a=argparse.ArgumentParser(); a.add_argument('ids',nargs='*'); a.add_argument('--no-render',action='store_true'); a.add_argument('--close',action='store_true'); a.add_argument('--size',default='640'); a.add_argument('--samples',default='48'); a.add_argument('--one',action='store_true'); a=a.parse_args()
if a.one: kit.build(a.ids[0]); sys.exit()
def job(id):
    m=kit.MODELS[id]; me=str(Path(__file__).resolve()); R=str(kit.real.ROOT/'tools/render.py'); view=['decor',id,'--yaw',str(m['yaw']),'--pitch',str(m['pitch']),'--samples',a.samples]
    todo=[[me,id,'--one']]+([] if a.no_render else [[R,*view,'--size',a.size]])+([[R,*view,'--close','--size',a.size]] if a.close else [])
    for c in todo:
        r=subprocess.run([sys.executable,*c],capture_output=True,text=True); o=r.stdout+r.stderr
        if r.returncode or 'Traceback' in o: return f'FAIL {id}\n'+o[-1500:]
        if c[0]==me: s=[l for l in o.splitlines() if ' tris, ' in l][-1]
    return s
kit.MADE.mkdir(parents=True,exist_ok=True)
with ThreadPoolExecutor(4) as t:
    for r in t.map(job,a.ids or list(kit.MODELS)): print(r,flush=True)
