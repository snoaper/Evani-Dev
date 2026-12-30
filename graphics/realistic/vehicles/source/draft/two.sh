#!/bin/zsh
# two.sh <out folder> <id> ...: builds nothing; front and rear pictures of finished vehicles, side by side in one sheet
VIEW=${VIEW:-~/Documents/lexi-real-assets/preview/view}
d=${0:A:h}/../..; o=$1; shift
for i in $@; do $VIEW $d/$i.glb $o/$i-a.png ${=A:-38 10 1100} & $VIEW $d/$i.glb $o/$i-b.png ${=B:-215 14 1100} & done; wait
