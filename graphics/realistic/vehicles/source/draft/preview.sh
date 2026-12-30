#!/bin/zsh
# preview.sh <yaw> <pitch> <id> ...: write the preview picture of finished vehicles
VIEW=${VIEW:-~/Documents/lexi-real-assets/preview/view}; d=${0:A:h}/../..; y=$1 p=$2; shift 2
for i in $@; do $VIEW $d/$i.glb $d/previews/$i.jpg $y $p 960 & done; wait
