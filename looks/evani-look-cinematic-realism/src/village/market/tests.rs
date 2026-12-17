use super::*;
use std::collections::BTreeSet;

#[test]
fn overhead_canvas_clears_the_aisle() {
    let mut b = Batch::new();
    cloth::canopy(&mut b, &mut Rng(1));
    let mut lib = MeshLibrary::default();
    let mut bottom = f32::INFINITY;
    for part in b.install(&mut lib).unwrap() {
        if part.material == Cloth.slot() {
            for v in &lib.get(part.mesh).unwrap().vertices {
                bottom = bottom.min(v[1] + part.position[1]);
            }
        }
    }
    eprintln!("lowest cloth edge {bottom:.3} m");
    assert!((2.02..2.2).contains(&bottom));
}

fn masks_lantern([a, b, c]: [P; 3], offset: f32) -> bool {
    let eye = [offset, 2.08 + 0.22 * offset, 0.];
    let ray = sub([4.32, 1.29, -6.9], eye);
    let (u, v) = (sub(b, a), sub(c, a));
    let n = cross(u, v);
    let delta = sub(eye, a);
    let side = dot(n, delta);
    let det = -dot(n, ray);
    if side <= 0. || side >= det * 0.96 {
        return false;
    }
    let x = dot(delta, cross(ray, v));
    let y = dot(ray, cross(delta, u));
    x >= 0. && y >= 0. && x + y <= det
}

#[test]
fn market_faces_and_walk_clearance() {
    // The gallery's unchanged stall contacts, in local metres.
    let footprints = [
        [2.83, -7.97, 5.63, -6.16],
        [2.62, -10.97, 5.61, -8.1],
        [3.35, -6.16, 4.87, -5.27],
    ];
    // The original seed stream continues into the trees and garden.
    for (seed, next) in [
        (1, 3_941_421_767),
        (514263, 22_801_269),
        (42, 1_264_108_490),
    ] {
        let mut b = Batch::new();
        let mut r = Rng(seed);
        stalls(&mut b, &mut r);
        assert_eq!(r.0, next);
        let mut lib = MeshLibrary::default();
        let mut faces = BTreeSet::new();
        for part in b.install(&mut lib).unwrap() {
            let mesh = lib.get(part.mesh).unwrap();
            let point = |v: [f32; 6]| add(part.position, [v[0], v[1], v[2]]);
            let normal = |v: [f32; 6]| [v[3], v[4], v[5]];
            for &v in &mesh.vertices {
                assert!(v.iter().all(|a| a.is_finite()));
                let n = normal(v);
                assert!((dot(n, n) - 1.).abs() < 0.001, "non-unit {v:?}");
                let [x, y, z] = point(v);
                assert!(x > 2.5 && z > -11. && z < -5.12 && y > -0.07);
                assert!(
                    y >= 2.08
                        || footprints.iter().any(|&[a, b, c, d]| {
                            x >= a - 0.01 && x <= c + 0.01 && z >= b - 0.01 && z <= d + 0.01
                        }),
                    "outside footprint {v:?}"
                );
            }
            for &ids in mesh.indices.as_chunks::<3>().0 {
                let verts = ids.map(|i| mesh.vertices[i as usize]);
                let p = verts.map(point);
                // Quantize to ten microns and ignore winding. This catches
                // exact copies, reversed triangles and tiny rounding errors.
                let mut key = p.map(|a| a.map(|q| (q * 100_000.).round() as i32));
                key.sort_unstable();
                assert!(faces.insert(key), "coincident or reversed {p:?}");
                let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                assert!(dot(n, n) > 1e-19, "collapsed {p:?}");
                let [a, b, c] = verts.map(normal);
                assert!(dot(n, add(add(a, b), c)) > 0., "inverted {p:?}");
                for offset in [0., 0.6] {
                    assert!(
                        !masks_lantern(p, offset),
                        "lamp obscured from {offset} by {p:?}"
                    );
                }
            }
        }
        eprintln!("market seed {seed}, {} triangles", faces.len());
    }
}
