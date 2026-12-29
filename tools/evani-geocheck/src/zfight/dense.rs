//! Native partial depth check for material batches too large for convex
//! extraction. Visit the drawn triangles once and keep just the nearest two
//! surfaces at each pixel centre. No shading, visibility readback or GPU.

use super::{DepthSetup, Plane, View, Viewer};
use crate::{
    geom::*,
    image::{Camera, components_by},
    report::{Check, Issue},
    scene::Config,
};
use evani_render::{
    mesh::{self, MeshLibrary},
    world::{MeshInstance, RenderWorld},
};
use serde_json::{Value, json};

#[derive(Clone, Copy, Default)]
struct Hit {
    draw: usize,
    triangle: usize,
    normal: V3,
    snap: f64,
    z: f64, // forward metres; zero means empty
    depth: f64,
}

struct Samples {
    view: View,
    set: DepthSetup,
    width: u32,
    height: u32,
    z_max: f64,
    hits: Vec<[Hit; 2]>,
}

impl Samples {
    fn ray(&self, x: u32, y: u32) -> V3 {
        let v = &self.view;
        v.ray([(x as f64 + 0.5) * v.px - v.tx, v.ty - (y as f64 + 0.5) * v.px])
    }

    fn triangle(&mut self, p: [V3; 3], draw: usize, triangle: usize, off: f64) {
        let v = &self.view;
        let q = p.map(|a| {
            let r = sub(a, v.eye);
            [dot(v.s, r), -dot(v.u, r), dot(v.f, r)]
        });
        let near = self.set.near;
        if q.iter().all(|a| a[2] < near) || q.iter().all(|a| a[2] > self.z_max) {
            return;
        }
        // Clip to the near plane before division. A clipped triangle is at
        // most a quad. Test it as one polygon so it contributes only one hit.
        let mut polygon = [[0.; 2]; 4];
        let mut count = 0;
        let mut project = |[x, y, z]: V3| {
            polygon[count] = [(x / z + v.tx) / v.px - 0.5, (y / z + v.ty) / v.px - 0.5];
            count += 1;
        };
        let mut prev = q[2];
        for point in q {
            if (point[2] < near) != (prev[2] < near) {
                project(lerp(prev, point, (near - prev[2]) / (point[2] - prev[2])));
            }
            if point[2] >= near {
                project(point);
            }
            prev = point;
        }
        let poly = &mut polygon[..count];
        let bounds = |k: usize, side: u32| {
            let lo = poly.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
            let hi = poly.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
            (lo.ceil().max(0.) as i32, hi.floor().min(f64::from(side - 1)) as i32)
        };
        let (x0, x1) = bounds(0, self.width);
        let (y0, y1) = bounds(1, self.height);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let area = area_2d(poly);
        // View-space +Y maps to decreasing screen rows, so a CCW front
        // face has negative signed area after projection.
        if area == 0. || (!self.set.back_faces && area > 0.) {
            return;
        }
        if area < 0. {
            poly.reverse();
        }
        let normal = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        let plane = Plane::at(&self.set, v, normal, p[0], off);
        if plane.dist == 0. {
            return;
        }
        // Half-open edges give an exact shared edge to only one triangle.
        let mut edges = [(0., 0., 0., false); 4];
        let mut a = poly[count - 1];
        for (&b, edge) in poly.iter().zip(&mut edges) {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            *edge = (-dy, dx, a[0] * b[1] - a[1] * b[0], dy < 0. || dy == 0. && dx >= 0.);
            a = b;
        }
        let toward = self.set.toward();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if edges[..count].iter().any(|&(a, b, c, inclusive)| {
                    let d = a * f64::from(x) + b * f64::from(y) + c;
                    d < 0. || d == 0. && !inclusive
                }) {
                    continue;
                }
                let ray = self.ray(x as u32, y as u32);
                let z = 1. / plane.inv_z(ray);
                if !(near..=self.z_max).contains(&z) {
                    continue;
                }
                let depth = self.set.depth(z) + toward * plane.off;
                let [front, back] = &mut self.hits[y as usize * self.width as usize + x as usize];
                let hit = Hit {
                    draw,
                    triangle,
                    normal,
                    snap: plane.snap,
                    z,
                    depth,
                };
                if front.z == 0. || toward * (depth - front.depth) > 0. {
                    *back = *front;
                    *front = hit;
                } else if back.z == 0. || toward * (depth - back.depth) > 0. {
                    *back = hit;
                }
            }
        }
    }

    fn epsilon(&self, i: usize) -> f64 {
        let [a, b] = self.hits[i];
        let ray = self.ray(i as u32 % self.width, i as u32 / self.width);
        self.view.error(&self.set, ray, a.z, b.z, [a.snap, b.snap])
    }
}

/// All submitted mesh and decal triangles in a single frozen frame. Call
/// sequentially for each camera; no library copies or retained face list.
pub fn scan(frame: &RenderWorld, lib: &MeshLibrary, materials: &[&str], size: [u32; 2], cfg: &Config) -> Result<Value, String> {
    scan_with_depth(frame, lib, materials, size, cfg, DepthSetup::engine())
}

/// Like [`scan`], using the projection and depth buffer from the sampled
/// surface. External surfaces may change clip distances between frames.
pub fn scan_with_depth(
    frame: &RenderWorld,
    lib: &MeshLibrary,
    materials: &[&str],
    size: [u32; 2],
    cfg: &Config,
    set: DepthSetup,
) -> Result<Value, String> {
    if !(set.near > 0. && set.far > set.near && set.far.is_finite() && set.a.is_finite() && set.b.is_finite() && set.b != 0.) {
        return Err("dense scan needs a finite perspective depth range".into());
    }
    let [width, height] = size;
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 1920 * 1080 || !frame.views.is_empty() {
        return Err("dense scan needs a single non-empty viewport of at most 2,073,600 samples".into());
    }
    let camera = Camera::from_pose(&frame.camera, f64::from(width) / f64::from(height));
    let view = View::new(&Viewer::new(camera, f64::from(height), "frozen", None));
    let mut samples = Samples {
        view,
        set,
        width,
        height,
        z_max: cfg.view_distance.min(set.far),
        hits: vec![[Hit::default(); 2]; (width * height) as usize],
    };
    let draws: Vec<&MeshInstance> = frame.meshes.iter().chain(&frame.decals).collect();
    let mut triangles = 0usize;
    for (draw, m) in draws.iter().enumerate() {
        let builtin = mesh::builtin(m.mesh);
        let mesh = builtin
            .as_ref()
            .or_else(|| lib.get(m.mesh))
            .ok_or_else(|| format!("draw {draw} missing mesh {}", m.mesh.0))?;
        let (tris, tail) = mesh.indices.as_chunks::<3>();
        if !tail.is_empty() {
            return Err(format!("draw {draw} has incomplete indices"));
        }
        let off = if draw >= frame.meshes.len() { set.decal_offset } else { 0. };
        let q = quat(m.rotation);
        let pos = v3(m.position);
        let scale = v3(m.scale);
        for (tri, indices) in tris.iter().enumerate() {
            let mut p = [[0.; 3]; 3];
            for (dst, &idx) in p.iter_mut().zip(indices) {
                let v = mesh
                    .vertices
                    .get(idx as usize)
                    .ok_or_else(|| format!("draw {draw} triangle {tri} missing vertex {idx}"))?;
                *dst = add(pos, rotate(q, std::array::from_fn(|i| f64::from(v[i]) * scale[i])));
                if !dst.iter().all(|x| x.is_finite()) {
                    return Err(format!("draw {draw} triangle {tri} has nonfinite positions"));
                }
            }
            samples.triangle(p, draw, tri, off);
        }
        triangles += tris.len();
    }

    let cos = cfg.zfight_angle.to_radians().cos();
    let mut covered = 0;
    let mut paired = 0;
    let mut visible = vec![0u32; draws.len()];
    let mask: Vec<bool> = samples
        .hits
        .iter()
        .enumerate()
        .map(|(i, &[a, b])| {
            if a.z == 0. {
                return false;
            }
            visible[a.draw] += 1;
            covered += 1;
            if b.z == 0. {
                return false;
            }
            paired += 1;
            let alignment = dot(a.normal, b.normal);
            let (ma, mb) = (draws[a.draw], draws[b.draw]);
            if alignment.abs() < cos || (alignment > 0. && ma.material == mb.material && ma.color == mb.color) {
                return false;
            }
            (a.depth - b.depth).abs() < samples.epsilon(i)
        })
        .collect();
    let pair = |i: usize| {
        let [a, b] = samples.hits[i];
        (a.draw.min(b.draw), a.draw.max(b.draw))
    };
    let label = |i: usize| {
        let m = draws[i];
        materials.get(m.material as usize).copied().unwrap_or("unknown")
    };
    let mut pixels = vec![];
    let mut issues = vec![];
    for (blob, members) in components_by(&mask, width, height, |i, j| pair(i) == pair(j)) {
        if (blob.pixels as f64) < cfg.zfight_px {
            continue;
        }
        // Choose a real sample near the centroid, which may itself be outside.
        let distance = |p: u32| (f64::from(p % width) - blob.center[0]).powi(2) + (f64::from(p / width) - blob.center[1]).powi(2);
        let Some(&p) = members.iter().min_by(|&&i, &&j| distance(i).total_cmp(&distance(j))) else {
            continue;
        };
        let [a, b] = samples.hits[p as usize];
        let ray = samples.ray(p % width, p / width);
        let at = add(view.eye, mul(ray, a.z));
        let kind = if a.draw == b.draw {
            "opposed faces within a batch"
        } else if a.depth == b.depth {
            "equal sampled depths"
        } else {
            "near-equal sampled depths"
        };
        let mut issue = Issue::new(Check::ZFight, kind, at);
        issue.pixels = Some(blob.rect);
        issue.measure = blob.pixels as f64;
        issue.unit = "pixel centres".into();
        issue.items = vec![a.draw, b.draw];
        issue.objects = [a, b]
            .map(|h| format!("{} (mesh {}, draw {})", label(h.draw), draws[h.draw].mesh.0, h.draw))
            .into();
        issue.fix = "Inspect the pair in motion at this camera. Remove duplicate faces or separate overlapping layers, then rescan.".into();
        issue.data = json!({
            "sample_xy": [p%width,p/width], "depth_delta": (a.depth-b.depth).abs(),
            "depth_epsilon": samples.epsilon(p as usize), "ray_gap_m": (b.z-a.z).abs()*len(ray),
            "surfaces": ([a,b].map(|h| {
                let m = draws[h.draw];
                json!({"draw":h.draw,"mesh":m.mesh.0,"triangle":h.triangle,"material_id":m.material,
                       "material":label(h.draw),"color":m.color,"decal":h.draw >= frame.meshes.len(),
                       "depth":h.depth,"view_distance_m":h.z,"normal":h.normal})
            }))
        });
        let mut row = issue.to_json();
        row["at"] = json!(at);
        issues.push(row);
        pixels.extend(members);
    }
    drop(samples);
    let visible_draws: Vec<_> = visible
        .iter()
        .enumerate()
        .filter(|(_, count)| **count != 0)
        .map(|(i, n)| json!({"draw":i,"mesh":draws[i].mesh.0,"material":label(i),"material_id":draws[i].material,"pixels":n}))
        .collect();
    let mut result = json!({
        "camera":{"eye":camera.eye,"target":camera.target,"up":camera.up,"fov_y_deg":camera.fov_y_deg,"aspect":camera.aspect},
        "draws":draws.len(),"decals":frame.decals.len(),"triangles":triangles,"visible_draws":visible_draws,
        "covered_pixels":covered,"paired_pixels":paired,"candidate_pixels":mask.iter().filter(|&&b|b).count(),
        "region_pixels":pixels
    });
    result["issues"] = Value::Array(issues);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mesh::{Mesh, MeshId};

    fn panel() -> (MeshLibrary, RenderWorld) {
        let mut lib = MeshLibrary::default();
        let id = lib
            .try_add(Mesh {
                vertices: [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
                    .map(|[x, y]| [x, y, 0., 0., 0., 1.])
                    .to_vec(),
                indices: vec![0, 1, 2, 0, 2, 3],
            })
            .unwrap();
        let mut frame = RenderWorld::default();
        frame.camera.eye = [0.; 3];
        frame.camera.target = [0., 0., -1.];
        frame.camera.fov_y_deg = 90.;
        let a = MeshInstance::new(id, [0., 0., -2.]);
        let mut b = a;
        b.material = 1;
        frame.meshes = vec![a, b];
        (lib, frame)
    }

    fn probe(lib: &MeshLibrary, frame: &RenderWorld) -> Value {
        scan(frame, lib, &["wood", "metal"], [64, 64], &Config::default()).unwrap()
    }

    #[test]
    fn sampled_projection_respects_clip_range_depth_convention_and_culling() {
        use super::super::DepthFormat;
        let (lib, mut f) = panel();
        let run = |frame: &RenderWorld, set| scan_with_depth(frame, &lib, &["wood", "metal"], [64, 64], &Config::default(), set);
        assert_eq!(run(&f, DepthSetup::engine()).unwrap(), probe(&lib, &f));
        let setup = |near, far| DepthSetup::perspective(near, far, false, DepthFormat::Depth32Float);
        assert!(run(&f, setup(0., 10.)).is_err());
        assert!(run(&f, setup(1., 1.)).is_err());
        assert_eq!(run(&f, setup(2.1, 10.)).unwrap()["covered_pixels"], 0);
        assert_eq!(run(&f, setup(0.15, 1.99)).unwrap()["covered_pixels"], 0);
        let mut set = setup(0.15, 4500.);
        set.back_faces = false;
        let visible = run(&f, set).unwrap();
        assert_eq!(visible["candidate_pixels"], 256);
        let d = visible["issues"][0]["data"]["surfaces"][0]["depth"].as_f64().unwrap();
        assert!((d - set.depth(2.)).abs() < 1e-10);
        f.meshes[0].scale[0] = -1.;
        assert_eq!(run(&f, set).unwrap()["paired_pixels"], 0);
        assert_eq!(probe(&lib, &f)["paired_pixels"], 256);
    }

    #[test]
    fn coplanar_panels_have_exact_screen_box_and_world_depth() {
        let (lib, mut frame) = panel();
        let view = probe(&lib, &frame);
        assert_eq!(view["covered_pixels"], 256);
        assert_eq!(view["paired_pixels"], 256);
        let rows = view["issues"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["pixels"], json!([24, 24, 16, 16]));
        assert_eq!(rows[0]["data"]["surfaces"][1]["material"], "metal");
        assert_eq!(rows[0]["at"][2], -2.);
        assert_eq!(rows[0]["data"]["depth_delta"], 0.);
        // The two triangles in one panel have a shared edge through 16 pixel centres.
        frame.meshes.pop();
        assert_eq!(probe(&lib, &frame)["paired_pixels"], 0);
    }

    #[test]
    fn one_ulp_gap_is_inside_the_transform_bound_but_range_still_applies() {
        let (lib, mut frame) = panel();
        frame.meshes[1].position[2] = f32::from_bits((-2f32).to_bits() + 1);
        let view = probe(&lib, &frame);
        let data = &view["issues"][0]["data"];
        let delta = data["depth_delta"].as_f64().unwrap();
        assert!(delta > 0. && delta < data["depth_epsilon"].as_f64().unwrap());
        let cfg = Config {
            view_distance: 1.9,
            ..Config::default()
        };
        assert_eq!(scan(&frame, &lib, &[], [64, 64], &cfg).unwrap()["covered_pixels"], 0);
    }

    #[test]
    fn occlusion_decal_offset_distance_and_same_look_are_respected() {
        let (lib, mut f) = panel();
        let mut occluder = f.meshes[0];
        occluder.position[2] = -1.;
        f.meshes.push(occluder);
        assert_eq!(probe(&lib, &f)["candidate_pixels"], 0);
        f.meshes.pop();
        f.meshes[1].position[2] = -2.01;
        assert_eq!(probe(&lib, &f)["candidate_pixels"], 0);
        f.meshes[1].position[2] = -2.;
        f.meshes[1].material = 0;
        assert_eq!(probe(&lib, &f)["candidate_pixels"], 0);
        f.meshes[1].material = 1;
        f.decals.push(f.meshes.pop().unwrap());
        assert_eq!(probe(&lib, &f)["candidate_pixels"], 0);
    }

    #[test]
    fn opposed_faces_inside_one_mesh_and_unknown_mesh_errors() {
        let (mut lib, mut f) = panel();
        f.meshes.pop();
        let mut mesh = lib.get(f.meshes[0].mesh).unwrap().clone();
        mesh.indices.extend([2, 1, 0, 3, 2, 0]);
        f.meshes[0].mesh = lib.try_add(mesh).unwrap();
        let view = probe(&lib, &f);
        assert_eq!(view["candidate_pixels"], 256);
        assert_eq!(view["issues"][0]["items"], json!([0, 0]));
        f.meshes[0].mesh = MeshId(u16::MAX);
        assert!(scan(&f, &lib, &[], [64, 64], &Config::default()).is_err());
    }

    #[test]
    fn near_clipping_keeps_a_partial_panel_and_both_windings() {
        let (lib, mut f) = panel();
        for m in &mut f.meshes {
            m.position[2] = -0.2;
            m.rotation = evani_render::math::quat_axis_angle([0., 1., 0.], 1.2);
        }
        let view = probe(&lib, &f);
        let n = view["candidate_pixels"].as_u64().unwrap();
        assert!(n > 0 && n < 64 * 64);
        assert_eq!(view["covered_pixels"], n);
    }

    #[test]
    fn adjacent_draw_pairs_do_not_merge_to_clear_a_threshold() {
        let (lib, mut f) = panel();
        let mut right = f.meshes[1];
        right.position[0] = 0.25;
        right.scale[0] = 0.5;
        f.meshes[1].scale[0] = 0.5;
        f.meshes[1].position[0] = -0.25;
        f.meshes.push(right);
        let cfg = Config {
            zfight_px: 129.,
            ..Config::default()
        };
        let view = scan(&f, &lib, &[], [64, 64], &cfg).unwrap();
        assert_eq!(view["candidate_pixels"], 256);
        assert_eq!(view["issues"], json!([]));
        assert_eq!(probe(&lib, &f)["issues"].as_array().unwrap().len(), 2);
    }
}
