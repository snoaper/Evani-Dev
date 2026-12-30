"""Draw labelled contact sheets of built kits with Blender's Cycles. Usage: render.py OUT_DIR COLUMNS PIXELS GLB..."""
import math
from multiprocessing import Pool
from pathlib import Path
import sys

from PIL import Image, ImageDraw, ImageFont


def part(bpy):
    """Where two parts of one material share a plane an engine draws one of them, but Cycles shades both black: ease them apart."""
    import numpy as np
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    for o in bpy.data.objects:
        if o.type != 'MESH':
            continue
        n, e = len(o.data.vertices), np.empty(len(o.data.edges)*2, int)
        V, N = np.empty(n*3, np.float32), np.empty(n*3, np.float32)
        o.data.edges.foreach_get('vertices', e)
        o.data.vertices.foreach_get('co', V)
        o.data.vertices.foreach_get('normal', N)
        V, N = V.reshape(-1, 3), N.reshape(-1, 3)
        _, w = np.unique(np.round(V/np.ptp(V), 6), axis=0, return_inverse=True)
        w = w.reshape(-1)
        k, c = connected_components(coo_matrix((np.ones(len(e)//2), (w[e[::2]], w[e[1::2]])), shape=(n, n)), False)
        s = np.random.default_rng(1).uniform(0, 2.5e-4, k)*np.ptp(V)
        o.data.vertices.foreach_set('co', (V+N*s[c[w]][:, None]).ravel())
        o.data.update()


def shot(job):
    glb, out, px = job
    import bpy
    from mathutils import Vector
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb))
    sc = bpy.context.scene
    part(bpy)
    pts = [o.matrix_world @ Vector(c) for o in sc.objects if o.type == 'MESH' for c in o.bound_box]
    lo, hi = Vector(map(min, zip(*pts))), Vector(map(max, zip(*pts)))
    mid, size = (lo+hi)/2, (hi-lo).length
    d = Vector((-.62, -1, .52)).normalized()
    cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam'))
    cam.data.lens = 70
    cam.rotation_euler = d.to_track_quat('Z', 'Y').to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam
    cam.data.clip_start, cam.data.clip_end = size*.01, size*50
    cam.location = mid+d*size*3
    bpy.context.view_layer.update()
    sc.render.resolution_x = sc.render.resolution_y = px
    loc, _ = cam.camera_fit_coords(bpy.context.evaluated_depsgraph_get(), [c for p in pts for c in p])
    cam.location = loc+d*size*.12
    for rot, e, col, ang in (((50, 0, -40), 3.6, (1, .95, .88), 8), ((60, 0, 130), 1.6, (.75, .86, 1), 30)):
        li = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
        li.data.energy, li.data.color, li.data.angle = e, col, math.radians(ang)
        li.rotation_euler = [math.radians(a) for a in rot]
        sc.collection.objects.link(li)
    bpy.ops.mesh.primitive_plane_add(size=size*40, location=(mid.x, mid.y, lo.z-size*.001))
    m = bpy.data.materials.new('floor')
    m.use_nodes = True
    m.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.36, .38, .41, 1)
    bpy.context.object.data.materials.append(m)
    w = bpy.data.worlds.new('w')
    sc.world = w
    w.use_nodes = True
    w.node_tree.nodes['Background'].inputs[0].default_value = (.62, .7, .8, 1)
    w.node_tree.nodes['Background'].inputs[1].default_value = .75
    sc.render.engine = 'CYCLES'
    sc.cycles.samples, sc.cycles.use_denoising, sc.cycles.max_bounces, sc.cycles.transparent_max_bounces = 12, True, 4, 48
    sc.render.threads_mode, sc.render.threads = 'FIXED', 1
    sc.view_settings.view_transform = 'Standard'
    sc.render.filepath = str(out)
    sc.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)


def main():
    out, cols, px = Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
    glbs = [Path(x) for x in sys.argv[4:]]
    out.mkdir(parents=True, exist_ok=True)
    jobs = [(g, out/(g.stem+'.png'), px) for g in glbs]
    with Pool(maxtasksperchild=12) as pool:
        pool.map(shot, jobs, chunksize=1)
    per = cols*cols
    font = ImageFont.load_default(max(11, px//18))
    for s in range(0, len(jobs), per):
        page = jobs[s:s+per]
        im = Image.new('RGB', (cols*px, math.ceil(len(page)/cols)*px))
        dr = ImageDraw.Draw(im)
        for i, (g, p, _) in enumerate(page):
            x, y = i % cols*px, i//cols*px
            im.paste(Image.open(p).convert('RGB'), (x, y))
            dr.text((x+6, y+px-px//18-8), g.stem, fill='white', font=font, stroke_width=2, stroke_fill='black')
        im.save(out/f'sheet-{s//per+1:02}.jpg', quality=88)


if __name__ == '__main__':
    main()
