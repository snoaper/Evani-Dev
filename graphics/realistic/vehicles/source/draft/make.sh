#!/bin/zsh
# make.sh <out folder> <builder.py> <id> ...: build vehicles two at a time, picture them, and tile everything into <out>/<first id>-sheet.png
VIEW=${VIEW:-~/Documents/lexi-real-assets/preview/view}; SHEET=${VIEW:h}/sheet
export S=${0:A:h}/.. O=$1 KIT=$2; shift 2
print -l $@ | nice -n 5 xargs -n 1 -P ${N:-2} zsh -c 'python3 -B $S/$KIT $0 2>&1 | tail -3; $S/draft/two.sh $O $0'
f=(); for i in $@; do f+=($O/$i-a.png $O/$i-b.png); done
$SHEET $O/$1-sheet.png 2 ${W:-900} $f
