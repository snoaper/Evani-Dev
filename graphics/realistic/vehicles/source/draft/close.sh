#!/bin/zsh
# close.sh <out.png> <id> ["yaw pitch zoom x y z" ...]: close-up pictures of one vehicle on one sheet (default: a car's four corners)
P=~/Documents/lexi-real-assets/preview; d=${0:A:h}/../..; o=$1 i=$2; shift 2; t=$(mktemp -d)
[[ $# -eq 0 ]] && set -- "25 6 2.2 .3 .7 1.2" "90 4 1.3 0 .75 0" "205 8 2.2 .3 .75 -1.2" "70 14 3 .5 1.0 .2"
n=0; for a in $@; do v=(${=a}); n=$((n+1)); $P/view $d/$i.glb $t/$n.png $v[1] $v[2] 1280 $v[3,-1] & done; wait
$P/sheet $o 2 1200 $t/*.png
