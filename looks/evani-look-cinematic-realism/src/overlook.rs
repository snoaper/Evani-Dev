//! Cambria. A rough limestone shelf above the vineyards and the river plain.
//! Coordinates in the survey functions use d = -z (distance north in metres).
//! All meshes, including foliage and the distant hills, live in world space.
use crate::atelier::*;
use std::f32::consts::{PI, TAU};

mod botany;
mod crossing;
mod hamlet;
mod verge;
mod wetland;
pub use verge::Verge;
mod flora;
mod oak;
mod stone;
mod trees;
pub use trees::{Habit as TreeKind, sapling as plant_tree};
mod valley;

const UP: P = [0., 1., 0.];
const EAST: P = [1., 0., 0.];
const NORTH: P = [0., 0., -1.];
type Ground<'a> = &'a dyn Fn(f32, f32) -> f32;

use evani_world_engram::uplands::{Country, ease, hill, knot, mix, noise, smooth, trail};

pub fn build(b: &mut Batch, seed: u32, height: Ground<'_>) {
    let plan = Country::new(seed, height);
    build_plan(b, &plan, &mut Vec::new());
}

pub fn build_plan(b: &mut Batch, plan: &Country, trunks: &mut Vec<[f32; 3]>) {
    let seed = plan.seed;
    let north = |x: f32, d: f32| plan.height(x, d);
    valley::landscape(b, plan, trunks, &north);
    stone::outcrops(b, &mut Rng(seed ^ 0x81d0af71), &north);
    flora::understory(b, &mut Rng(seed ^ 0xc50237a5), &north, trunks);
    oak::veteran(b, &mut Rng(seed ^ 0x74f4d369), &north);
}

pub(crate) fn tread(x: f32, d: f32) -> f32 {
    let (cx, half) = trail(d);
    let rough = noise(x * 4.5, d * 3.4) * 0.095 + noise(x * 15., d * 17.) * 0.058;
    let main = ((x - cx).abs() + rough) / half;
    // The branch track leaves the old footpath on the level behind the rocks.
    let east = if x > 0. {
        ((d - 4. - 0.16 * (x * 0.5).sin()).abs() + rough) / (0.68 + 0.38 * ease(3., 11., x))
            + 1.15 * (1. - ease(0.35, 4., x))
    } else {
        f32::MAX
    };
    main.min(east)
}
fn point(x: f32, d: f32, h: Ground<'_>) -> P {
    [x, h(x, d), -d]
}

fn vertex(mesh: &mut Mesh, p: P, n: P) -> u32 {
    let id = mesh.vertices.len() as u32;
    mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
    id
}
/// The forward renderer draws both faces. Emit a single leaf membrane
/// with continuous normals, avoiding depth ties between reversed copies.
fn ribbon(mesh: &mut Mesh, strip: &[(P, P)], tip: P) {
    let mut last_n = UP;
    for (i, &(l, r)) in strip.iter().enumerate() {
        let f = strip.get(i + 1).map_or(tip, |&(a, b)| lerp(a, b, 0.5));
        let w = sub(r, l);
        let n = unit(cross(w, sub(f, l)));
        let edge = mul(unit(w), 0.18);
        let j = vertex(mesh, l, unit(sub(n, edge)));
        vertex(mesh, r, unit(add(n, edge)));
        if i > 0 {
            mesh.indices.extend([j - 2, j - 1, j, j, j - 1, j + 1]);
        }
        last_n = n;
    }
    let end = vertex(mesh, tip, last_n);
    mesh.indices.extend([end - 2, end - 1, end]);
}

fn stem(mesh: &mut Mesh, a: P, b: P, ra: f32, rb: f32, sides: u32) {
    let axis = sub(b, a);
    let l = dot(axis, axis).sqrt();
    if l < 0.00001 {
        return;
    }
    let t = mul(axis, 1. / l);
    let x = unit(cross(if t[1].abs() > 0.86 { EAST } else { UP }, t));
    let y = cross(t, x);
    let first = mesh.vertices.len() as u32;
    for i in 0..sides {
        let (s, c) = (i as f32 * TAU / sides as f32).sin_cos();
        let outward = add(mul(x, c), mul(y, s));
        let n = unit(add(outward, mul(t, (ra - rb) / l)));
        let lo = vertex(mesh, add(a, mul(outward, ra)), n);
        vertex(mesh, add(b, mul(outward, rb)), n);
        let next = first + 2 * ((i + 1) % sides);
        mesh.indices
            .extend([lo, next, lo + 1, next, next + 1, lo + 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shelf(x: f32, z: f32) -> f32 {
        let d = -z;
        -0.058 * d + 0.0007 * d * d + 0.30 * smooth(x.abs() / 6.) - 0.98 * ease(6., 12., d)
    }

    #[test]
    fn playable_shelf_tracks_height_sampler() {
        for x in -72..145 {
            for z in -48..65 {
                let (x, z) = (x as f32 * 0.25, z as f32 * 0.25);
                let error =
                    (evani_world_engram::uplands::ground(&shelf, x, -z) - shelf(x, z)).abs();
                assert!(error < 0.04, "ground mismatch at {x},{z}: {error}");
            }
        }
    }

    #[test]
    fn assembled_landscape_has_valid_batches_and_open_exit() {
        for seed in [24, 514263] {
            check_overlook(seed);
        }
    }

    fn check_overlook(seed: u32) {
        let mut batch = Batch::new();
        let plan = Country::new(seed, &shelf);
        let mut trunks = Vec::new();
        build_plan(&mut batch, &plan, &mut trunks);
        let mut lib = MeshLibrary::default();
        let parts = batch.install(&mut lib).unwrap();
        assert!(lib.live_count() <= evani_render::mesh::MAX_CUSTOM_MESHES);
        // Probe the sun opening and the bridge deck from eye height.
        // Test in world space so the probes are independent of resolution.
        let eye = [0., 1.64, 0.];
        let mut probes = [
            ([-0.40, 0.146, -0.90], f32::INFINITY, u32::MAX),
            (sub([8., -14.08, -151.], eye), f32::INFINITY, u32::MAX),
        ];
        probe_scene(&lib, &parts, [0.; 3], eye, &mut probes);
        assert_eq!(probes[0].2, u32::MAX, "a branch obscures the sun");
        assert_eq!(probes[1].2, Mat::Rock.slot(), "the bridge deck is obscured");
        assert!((probes[1].1 - 1.).abs() < 0.01);
        let mut vertices = 0;
        let mut triangles = 0;
        let mut submitted = 0u64;
        let mut radii = std::collections::BTreeMap::new();
        for part in &parts {
            let mesh = lib.get(part.mesh).unwrap();
            let radius = *radii.entry(part.mesh.0).or_insert_with(|| {
                assert!(mesh.indices.len().is_multiple_of(3));
                assert!(
                    mesh.indices
                        .iter()
                        .all(|&id| (id as usize) < mesh.vertices.len())
                );
                let mut max_sq = 0.0f32;
                for &[x, y, z, nx, ny, nz] in &mesh.vertices {
                    assert!(x.is_finite() && y.is_finite() && z.is_finite());
                    assert!((nx * nx + ny * ny + nz * nz - 1.).abs() < 0.001);
                    max_sq = max_sq.max(x * x + y * y + z * z);
                }
                vertices += mesh.vertices.len();
                triangles += mesh.triangles();
                max_sq.sqrt()
            });
            submitted += u64::from(mesh.triangles());
            let radius = radius * part.scale.into_iter().fold(0., f32::max);
            if part.material == Mat::Leaf.slot()
                || (part.position[2] + 4.).abs() > 0.52 + radius
                || part.position[0] < -radius
                || part.position[0] > 36. + radius
            {
                continue;
            }
            for &[x, y, z, ..] in &mesh.vertices {
                let [x, y, z] = placed(part, [x, y, z]);
                if x > 0. && x <= 36. && (z + 4.).abs() < 0.52 {
                    let rise = y - shelf(x, z);
                    assert!(rise < 0.13 || rise > 2.2, "exit blocked at {x},{y},{z}");
                }
            }
        }
        assert_eq!(lib.live_count(), radii.len());
        println!(
            "seed {seed}: {} slots, {} placements, {vertices} unique vertices, {triangles} unique triangles, {submitted} instanced triangles",
            lib.live_count(),
            parts.len()
        );
        if seed == 514263 {
            let mut verge = Verge::grow(&mut lib, seed).unwrap();
            verge.survey(&plan);
            // The complete stationary forest and its actual close growth
            // must leave every established bend open at either eye position.
            let origin = [0., 16., 0.];
            let targets = [
                [8., 1.92, -151.],
                [18.4, 0.04, -166.],
                [25.8, 0.04, -184.],
                [22.4, 0.04, -195.],
                [10.6, 0.04, -212.],
                [8.5, 0.04, -222.],
                [16.9, 0.04, -239.],
                [25.8, 0.04, -259.],
            ];
            for x in [0., 0.6] {
                let eye = [x, 17.64 + x * 0.22, 0.];
                let mut moving = Vec::new();
                verge.around(&mut moving, &plan, origin, eye);
                let mut rays = targets.map(|p| (sub(p, eye), f32::INFINITY, u32::MAX));
                probe_scene(&lib, &parts, origin, eye, &mut rays);
                probe_scene(&lib, &moving, [0.; 3], eye, &mut rays);
                for (i, &(_, depth, material)) in rays.iter().enumerate() {
                    let expected = if i == 0 {
                        Mat::Rock.slot()
                    } else {
                        Mat::Water.slot()
                    };
                    assert_eq!(
                        material, expected,
                        "eye x={x}, blocked target {:?}",
                        targets[i]
                    );
                    assert!((depth - 1.).abs() < 0.01);
                }
            }
            println!(
                "combined slots={}, registered trees={}",
                lib.live_count(),
                trunks.len()
            );
        }
    }
}
