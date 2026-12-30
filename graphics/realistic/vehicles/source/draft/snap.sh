#!/bin/zsh
# snap.sh <work folder> [id ...]: rebuild from a frozen copy of the code, so it can be edited meanwhile; then `snap.sh <work folder> take` copies results back
d=${0:A:h}/../..; w=$1; shift
if [[ $1 == take ]]; then
  cp $w/*.glb $d/; cp $w/previews/*.jpg $d/previews/; python3 - $d $w <<'P'
import json, pathlib, sys
d, w = (pathlib.Path(p) for p in sys.argv[1:])
mine, new = (json.loads((p / 'index.json').read_text()) for p in (d, w))
mine.update({g.stem: new[g.stem] for g in w.glob('*.glb')})
(d / 'index.json').write_text(json.dumps(mine, indent=1, sort_keys=True) + '\n')
P
  exit
fi
mkdir -p $w/previews $w/pics; rm -rf $w/source; cp -R $d/source $w/source; cp $d/index.json $w/
$w/source/draft/all.sh $w/pics $@ > $w/log 2>&1; echo finished >> $w/log
