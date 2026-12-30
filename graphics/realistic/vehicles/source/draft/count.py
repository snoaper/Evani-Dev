"""Triangles by part and material: python3 count.py <id>"""
import json
from pathlib import Path
import struct
import sys

b = (Path(__file__).resolve().parents[2] / f'{sys.argv[1]}.glb').read_bytes()
j = json.loads(b[20:20 + struct.unpack('<I', b[12:16])[0]])
for m in j['meshes']:
    print(m['name'], *(f"{j['materials'][p['material']]['name']} {j['accessors'][p['indices']]['count'] // 3}" for p in
                       sorted(m['primitives'], key=lambda p: -j['accessors'][p['indices']]['count'])[:9]), sep=', ')
