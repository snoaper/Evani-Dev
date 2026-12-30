"""python3 build.py [id ...]: rebuild models in this folder. Without ids, all of them.  python3 build.py --list"""
import sys

import kit
import seating, chairs, tables, storage, hearth  # noqa: F401,E401  each registers its models

ids = [a for a in sys.argv[1:] if a[0] != '-'] or list(kit.MODELS)
if '--list' in sys.argv:
    print(*ids)
    sys.exit()
for i in ids:
    fn, title, tags = kit.MODELS[i]
    kit.reset(sum(map(ord, i)))
    fn()
    kit.finish(i, title, ['living room', *tags])
