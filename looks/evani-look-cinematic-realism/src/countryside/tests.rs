use super::*;
use std::collections::{BTreeSet, HashSet};

fn count(lib: &MeshLibrary, parts: &Parts) -> (usize, u32) {
    let mut total = (0, 0);
    for p in parts {
        let m = lib.get(p.mesh).unwrap();
        total.0 += m.vertices.len();
        total.1 += m.triangles();
    }
    total
}

fn verify(lib: &MeshLibrary, parts: &Parts, label: &str) {
    let mut seen = HashSet::new();
    for p in parts {
        let mesh = lib.get(p.mesh).unwrap();
        assert_eq!(p.position, [0.; 3], "unexpected template transform");
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        for &[x, y, z, nx, ny, nz] in &mesh.vertices {
            assert!(x.is_finite() && y.is_finite() && z.is_finite());
            assert!(
                (nx * nx + ny * ny + nz * nz - 1.).abs() < 0.001,
                "bad normal in {label}"
            );
        }
        for &face in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|id| {
                let v = mesh.vertices[id as usize];
                [v[0], v[1], v[2]]
            });
            let n = cross(sub(b, a), sub(c, a));
            assert!(
                dot(n, n) > 1.0e-24,
                "zero area in {label}, material {}, {a:?} {b:?} {c:?}",
                p.material
            );
            let mut canonical = [a, b, c].map(|v| v.map(|d| if d == 0. { 0 } else { d.to_bits() }));
            canonical.sort_unstable();
            assert!(
                seen.insert(canonical),
                "duplicate face in {label}, material {}, {a:?} {b:?} {c:?}",
                p.material
            );
        }
    }
}

fn first(lib: &MeshLibrary, parts: &Parts, eye: P, ray: P) -> (u32, f32) {
    let mut hits = [(ray, f32::INFINITY, u32::MAX)];
    probe_scene(lib, parts, [0.; 3], eye, &mut hits);
    (hits[0].2, hits[0].1)
}

fn check_architecture(lib: &MeshLibrary, model: &Parts, tower: bool, kind: usize) {
    let [width, depth] = if tower { [CAMPANILE; 2] } else { COTTAGE };
    let (material, distance) = first(lib, model, [0., 1.02, depth * 0.5 + 2.], [0., 0., -1.]);
    assert_eq!(material, Mat::Wood.slot(), "entry {kind}");
    assert!((distance - 2.).abs() < 0.02, "door is off the centreline");
    for (outward, height) in [(0.221, 0.118), (0.483, 0.055)] {
        let (mat, dist) = first(lib, model, [0., 0.3, depth * 0.5 + outward], [0., -1., 0.]);
        assert_eq!(mat, Mat::Rock.slot());
        assert!(
            (0.3 - dist - height).abs() < 0.007,
            "entry step at {}",
            0.3 - dist
        );
    }
    let mut f = masonry::Face::front();
    for side in 0..4 {
        let (span, d) = if side % 2 == 0 {
            (width, depth)
        } else {
            (depth, width)
        };
        let x = if tower {
            0.12
        } else if side % 2 == 0 {
            span / 3. + 0.133
        } else {
            span / 4. + 0.13
        };
        let y = if tower && side == 0 { 2.70 } else { 1.071 };
        let (m, r) = first(lib, model, f.pt(x, y, 0.5 * d + 1.6), mul(f.z, -1.));
        assert_eq!(
            m,
            Mat::Glass.slot(),
            "glazing, tower={tower} side={side} index={kind}, x={x} y={y} t={r}"
        );
        assert!((r - 1.732).abs() < 0.014);
        let (m, r) = first(
            lib,
            model,
            f.pt(0.293 * span, 0.311, d * 0.5 + 0.8),
            mul(f.z, -1.),
        );
        assert_eq!(m, Mat::Rock.slot(), "exposed plinth");
        assert!(
            (0.73..0.81).contains(&r),
            "wall footprint mismatch, distance {r}"
        );
        if tower {
            let deck = if kind == 0 { 6.24 } else { 6.89 };
            let (m, r) = first(lib, model, f.pt(0., deck + 1.11, 4.), mul(f.z, -1.));
            assert_eq!(m, Mat::Metal.slot());
            assert!(
                r > 3.32 && r < 3.66,
                "bell not visible through arch on side {side}"
            );
        }
        f = f.next();
    }
    // A real roof seals every room; sample independently of the placement
    // tests so missing rear pitches and exposed interior gaps are caught.
    let mut tile = 0;
    for x in [-0.412, -0.247, -0.016, 0.181, 0.373] {
        for z in [-0.404, -0.272, 0.032, 0.192, 0.387] {
            let (m, d) = first(lib, model, [x * width, 20., z * depth], mul(UP, -1.));
            assert!(d.is_finite() && d < 17., "open roof");
            tile += usize::from(m == Mat::Tile.slot());
        }
    }
    assert!(tile >= 20, "roof coverage {tile}/25 for {kind}");
}

#[test]
fn inventory_geometry_and_surveyed_openings() {
    let mut lib = MeshLibrary::default();
    let shapes = Specimens::grow(&mut lib, 514263).unwrap();
    let vertices: usize = lib.meshes().iter().map(|m| m.vertices.len()).sum();
    let triangles: u32 = lib.meshes().iter().map(Mesh::triangles).sum();
    println!(
        "COUNTRY {} slots, {vertices} unique vertices, {triangles} triangles",
        lib.live_count()
    );
    assert!(lib.live_count() <= 300 && vertices <= 2_000_000);
    for (k, home) in shapes.houses.iter().enumerate() {
        println!("cottage {k}: {:?}", count(&lib, home));
        verify(&lib, home, &format!("cottage {k}"));
        check_architecture(&lib, home, false, k);
    }
    for (k, tower) in shapes.towers.iter().enumerate() {
        println!("tower {k}: {:?}", count(&lib, tower));
        verify(&lib, tower, &format!("tower {k}"));
        check_architecture(&lib, tower, true, k);
    }
    for (k, tree) in shapes.trees.iter().enumerate() {
        let near = count(&lib, &tree.canopy);
        let distant = count(&lib, &tree.distant);
        println!("tree {k}: {near:?} / {distant:?}");
        verify(&lib, &tree.canopy, &format!("tree {k}"));
        verify(&lib, &tree.distant, &format!("outer ring {k}"));
        assert!(near.1 > distant.1);
        let wood = |parts: &Parts| {
            parts
                .iter()
                .find(|p| p.material == Mat::Wood.slot())
                .unwrap()
                .mesh
        };
        let trunk = lib.get(wood(&tree.canopy)).unwrap();
        let skeleton = lib.get(wood(&tree.distant)).unwrap();
        let nodes: HashSet<_> = trunk.vertices.iter().map(|p| p.map(f32::to_bits)).collect();
        assert!(!skeleton.vertices.is_empty());
        assert!(
            skeleton
                .vertices
                .iter()
                .all(|p| nodes.contains(&p.map(f32::to_bits)))
        );
        assert!(skeleton.vertices.iter().any(|p| p[1] < 0.));
        assert!(
            skeleton
                .vertices
                .iter()
                .any(|p| p[1] > 0.48 * TREE_AGES[k / SPECIES.len()])
        );
        assert!(
            tree.canopy.iter().any(
                |tree| tree.material == Mat::Wood.slot() && tree_mesh_reaches_grade(&lib, tree)
            )
        );
        assert!(tree.distant.iter().any(|p| p.material == Mat::Leaf.slot()));
    }
    for (k, herbs) in shapes.herbs.iter().enumerate() {
        verify(&lib, herbs, &format!("grass {k}"));
        assert!(herbs.iter().any(|part| tree_mesh_reaches_grade(&lib, part)));
    }
}

fn tree_mesh_reaches_grade(lib: &MeshLibrary, p: &MeshInstance) -> bool {
    let m = lib.get(p.mesh).unwrap();
    m.vertices.iter().any(|v| v[1] < 0.) && m.vertices.iter().any(|v| v[1] > 0.06)
}

#[test]
fn sites_reuse_resident_models_and_align_with_doors_after_rebasing() {
    let mut lib = MeshLibrary::default();
    let shapes = Specimens::grow(&mut lib, 41).unwrap();
    let world = evani_world_engram::expanse::Expanse::new(514263);
    let initial = lib.live_count();
    let mut types = BTreeSet::new();
    let mut total = 0usize;
    for x in -2..=3 {
        for z in -2..=3 {
            for s in world.sites(x, z) {
                let root = [(s.x - 61.2) as f32, 5. + s.y, (s.z - 91.1) as f32];
                let mut a = vec![];
                let mut b = vec![];
                shapes.place(&mut a, &s, root);
                shapes.place_far(&mut b, &s, root);
                assert!(
                    a.iter()
                        .chain(&b)
                        .all(|p| p.position == root && lib.is_live(p.mesh))
                );
                types.insert(s.kind);
                total += 1;
                if let Some([dx, dz]) = s.door() {
                    assert_eq!(a, b, "building changed with distance");
                    let (sn, cs) = s.yaw.sin_cos();
                    let door = [(dx - 61.2) as f32, root[1] + s.scale, (dz - 91.1) as f32];
                    let direction = [sn, 0., cs];
                    let (m, t) =
                        first(&lib, &a, add(door, mul(direction, 1.)), mul(direction, -1.));
                    assert_eq!(m, Mat::Wood.slot());
                    assert!((t - 1.).abs() < 0.022);
                } else {
                    let near = a.iter().find(|p| p.material == Mat::Wood.slot()).unwrap();
                    let far = b.iter().find(|p| p.material == Mat::Wood.slot()).unwrap();
                    assert_eq!(near.position, far.position);
                    assert_eq!(near.rotation, far.rotation);
                    assert_eq!(near.scale, far.scale);
                }
            }
        }
    }
    assert_eq!(types.len(), 3);
    assert!(total > 20 && initial == lib.live_count());
    let mut a = vec![];
    let mut b = vec![];
    shapes.grass(&mut a, [4., 1., -5.], 197, 0.73);
    shapes.grass(&mut b, [4., 1., -5.], 197, 0.73);
    assert!(!a.is_empty() && a == b);
}

#[test]
fn budget_failure_does_not_consume_slots() {
    let mut lib = MeshLibrary::default();
    for _ in 12..evani_render::mesh::MAX_CUSTOM_MESHES {
        lib.try_add(Mesh::default()).unwrap();
    }
    let before = lib.live_count();
    assert!(Specimens::grow(&mut lib, 123).is_err());
    assert_eq!(lib.live_count(), before);
}
