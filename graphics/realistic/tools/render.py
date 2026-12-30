"""Render finished GLBs in Cycles, so a picture shows the file itself.

python3 render.py <category> [id ...] [--size 640] [--samples 48] [--yaw 30] [--close] [--sheet]
Writes <category>/previews/<id>.jpg. --close writes /tmp/<id>-close.jpg for judging detail.
"""
import argparse
import math
from pathlib import Path
import sys

import bpy
from mathutils import Vector
from PIL import Image, ImageDraw
sys.path.insert(0, str(Path(__file__).parent))
import real

a = argparse.ArgumentParser()
a.add_argument('category')
a.add_argument('ids', nargs='*')
a.add_argument('--size', type=int, default=640)
a.add_argument('--samples', type=int, default=48)
a.add_argument('--yaw', type=float, default=30)
a.add_argument('--pitch', type=float, default=12)
a.add_argument('--close', action='store_true')
a.add_argument('--sheet', action='store_true')
a = a.parse_args()
folder = real.ROOT / a.category
ids = a.ids or sorted(p.stem for p in folder.glob('*.glb'))
(folder / 'previews').mkdir(exist_ok=True)


def shot(id):
    real.reset()
    bpy.ops.import_scene.gltf(filepath=str(folder / f'{id}.glb'))
    sc = bpy.context.scene
    model = real.meshes()
    lo, hi = real.bounds()
    lo, hi = Vector(lo), Vector(hi)
    mid, rad = (lo + hi) / 2, (hi - lo).length / 2
    y, p = math.radians(a.yaw), math.radians(a.pitch)
    d = Vector((math.sin(y) * math.cos(p), -math.cos(y) * math.cos(p), math.sin(p)))
    flat, across = Vector((-d.x, -d.y, 0)).normalized(), Vector((math.cos(y), math.sin(y), 0))
    # seamless backdrop: a floor that curves up into a wall behind the model
    curve = [(-30 * rad, 0)] + [(rad * (4 + 3 * math.sin(t * math.pi / 20)), rad * 3 * (1 - math.cos(t * math.pi / 20)))
                                for t in range(11)] + [(7 * rad, 30 * rad)]
    base = Vector((mid.x, mid.y, lo.z))
    floor = bpy.data.meshes.new('floor')
    floor.from_pydata([base + flat * u + Vector((0, 0, v)) + across * w * rad for u, v in curve for w in (-30, 30)], [],
                      [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(curve) - 1)])
    floor.polygons.foreach_set('use_smooth', [True] * len(floor.polygons))
    fm = bpy.data.materials.new('floor')
    fm.use_nodes = True
    fm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.55, .54, .52, 1)
    fm.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = .8
    floor.materials.append(fm)
    sc.collection.objects.link(bpy.data.objects.new('floor', floor))
    hdri = 'kloofendal_48d_partly_cloudy_puresky' if rad > 1.8 else 'studio_small_09'
    f = real._files(hdri)['hdri']['1k']['hdr']
    path = real._get(f['url'], f['md5'], f'{hdri}.hdr')
    w = bpy.data.worlds.new('w')
    sc.world = w
    w.use_nodes = True
    nt = w.node_tree
    env = nt.nodes.new('ShaderNodeTexEnvironment')
    env.image = bpy.data.images.load(str(path))
    nt.links.new(env.outputs[0], nt.nodes['Background'].inputs[0])
    nt.nodes['Background'].inputs[1].default_value = 1.35
    cam = bpy.data.cameras.new('cam')
    cam.lens, cam.sensor_width = 70, 36
    co = bpy.data.objects.new('cam', cam)
    sc.collection.objects.link(co)
    sc.camera = co
    up = across.cross(-d)
    pts = [o.matrix_world @ v.co - mid for o in model for v in o.data.vertices]
    xs, zs = [q.dot(across) for q in pts], [q.dot(up) for q in pts]
    mid = mid + across * (min(xs) + max(xs)) / 2 + up * (min(zs) + max(zs)) / 2
    dist = max(max(xs) - min(xs), max(zs) - min(zs)) / 2 * 1.12 * 70 / 18 + rad * .5
    if a.close:
        dist *= .36
    if a.close:
        mid = mid + Vector((0, 0, (hi.z - lo.z) * .18))
    co.location = mid + d * dist
    co.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
    cam.clip_end = 5000
    sc.render.engine = 'CYCLES'
    sc.cycles.samples, sc.cycles.use_denoising = a.samples, True
    sc.cycles.transparent_max_bounces = 24
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    sc.render.resolution_x = sc.render.resolution_y = a.size
    sc.render.image_settings.file_format = 'JPEG'
    sc.render.image_settings.quality = 88
    out = f'/tmp/{id}-close.jpg' if a.close else str(folder / 'previews' / f'{id}.jpg')
    sc.render.filepath = out
    bpy.ops.render.render(write_still=True)
    print('wrote', out)


for i in ids:
    shot(i)
if a.sheet:
    ids = sorted(p.stem for p in folder.glob('*.glb'))
    cols, s = 6, 300
    sheet = Image.new('RGB', (cols * s, math.ceil(len(ids) / cols) * (s + 22)), 'white')
    for n, i in enumerate(ids):
        x, y = n % cols * s, n // cols * (s + 22)
        sheet.paste(Image.open(folder / 'previews' / f'{i}.jpg').resize((s, s), Image.LANCZOS), (x, y))
        ImageDraw.Draw(sheet).text((x + 8, y + s + 5), i, fill='black')
    sheet.save(folder / 'previews' / 'sheet.jpg', quality=88)
