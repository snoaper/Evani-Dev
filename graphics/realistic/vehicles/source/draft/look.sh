#!/bin/zsh
# look.sh <id> <out folder>: four pictures of a finished file, using the built viewer in $VIEW
VIEW=${VIEW:-~/Documents/lexi-real-assets/preview/view}
f=${0:A:h}/../../$1.glb
$VIEW $f $2/a.png 38 10 1500 & $VIEW $f $2/b.png 215 14 1500 & $VIEW $f $2/c.png ${=3:-38 8 1500 3 .6 .55 1.8} & $VIEW $f $2/d.png ${=4:-80 6 1500 2.4 .8 1.0 .1} & wait
