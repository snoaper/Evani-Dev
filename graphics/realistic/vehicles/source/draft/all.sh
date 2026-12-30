#!/bin/zsh
# all.sh <out folder> [id ...]: rebuild every vehicle (or some), picture them and write their previews; N at a time
export S=${0:A:h}/.. O=$1; shift
jobs=("${(@f)$(cd $S && python3 -B - <<'P'
import car_designs, van_designs, truck_designs, bus_designs, bike, moto
for f, d in (('car.py', car_designs.CARS), ('bike.py', bike.BIKES), ('moto.py', moto.KINDS)):
    for i in d:
        print(f, i)
try:
    import misc
    for i in misc.THINGS:
        print('misc.py', i)
except ImportError:
    pass
P
)}")
for j in $jobs; do [[ $# -eq 0 || " $* " == *" ${j#* } "* ]] && print -l ${=j}; done | nice -n 5 xargs -n 2 -P ${N:-3} zsh -c '
python3 -B $S/$0 $1 2>&1 | tail -2
case $0 in car.py) y=38 z=215;; bike.py) y=68 z=-60;; moto.py) y=62 z=-125;; *) y=40 z=215;; esac
A="$y 10 1000" B="$z 13 1000" $S/draft/two.sh $O $1; $S/draft/preview.sh $y 10 $1'
