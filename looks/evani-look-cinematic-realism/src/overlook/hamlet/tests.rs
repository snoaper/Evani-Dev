use super::*;

struct Model {
    lib: MeshLibrary,
    parts: Parts,
}
impl Model {
    fn install(b: Batch) -> Self {
        let mut lib = MeshLibrary::default();
        let parts = b.install(&mut lib).unwrap();
        Self { lib, parts }
    }
    fn count(&self) -> (usize, usize) {
        self.lib.meshes().iter().fold((0, 0), |(v, t), m| {
            (v + m.vertices.len(), t + m.indices.len() / 3)
        })
    }
    fn check(&self, local: Wall, extent: [f32; 2]) -> (f32, f32) {
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for part in &self.parts {
            let mesh = self.lib.get(part.mesh).unwrap();
            let offset = sub(part.position, local.origin);
            for &[x, y, z, nx, ny, nz] in &mesh.vertices {
                let p = add([x, y, z], offset);
                let n = [nx, ny, nz];
                assert!(p.iter().all(|v| v.is_finite()));
                assert!((dot(n, n) - 1.).abs() < 0.001, "normal {n:?}");
                assert!(
                    dot(p, local.right).abs() <= extent[0] + 0.0001,
                    "overhang X {p:?}"
                );
                assert!(
                    dot(p, local.out).abs() <= extent[1] + 0.0001,
                    "overhang Z {p:?}"
                );
                low = low.min(p[1]);
                high = high.max(p[1]);
            }
            for tri in mesh.indices.as_chunks::<3>().0 {
                let [a, d, e] = tri.map(|k| mesh.vertices[k as usize]);
                let p = |v: [f32; 6]| [v[0], v[1], v[2]];
                let n = |v: [f32; 6]| [v[3], v[4], v[5]];
                let normal = cross(sub(p(d), p(a)), sub(p(e), p(a)));
                assert!(
                    dot(normal, normal) > 1.0e-18,
                    "degenerate {tri:?} {a:?} {d:?} {e:?}"
                );
                assert!(
                    dot(normal, add(n(a), add(n(d), n(e)))) > 0.,
                    "reversed {} {tri:?} {a:?} {d:?} {e:?}",
                    part.material
                );
            }
        }
        (low, high)
    }

    fn trace(&self, origin: P, ray: P) -> Option<u32> {
        let mut distance = 1.;
        let mut hit = None;
        for part in &self.parts {
            let mesh = self.lib.get(part.mesh).unwrap();
            for tri in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|i| {
                    let v = mesh.vertices[i as usize];
                    add([v[0], v[1], v[2]], part.position)
                });
                let ab = sub(b, a);
                let ac = sub(c, a);
                let p = cross(ray, ac);
                let det = dot(ab, p);
                if det.abs() < 1.0e-9 {
                    continue;
                }
                let ao = sub(origin, a);
                let u = dot(ao, p) / det;
                if !(0.0..=1.).contains(&u) {
                    continue;
                }
                let q = cross(ao, ab);
                let v = dot(ray, q) / det;
                if v < 0. || v + u > 1. {
                    continue;
                }
                let d = dot(ac, q) / det;
                if d >= 0. && d < distance {
                    distance = d;
                    hit = Some(part.material);
                }
            }
        }
        hit
    }
}

fn one(seed: u32, at: Wall, size: P, yaw: f32, depth: f32) -> Model {
    let mut b = Batch::new();
    house(&mut b, seed, at.origin, size, yaw, depth);
    Model::install(b)
}

#[test]
fn homes_work_at_both_size_limits_and_on_deep_terraces() {
    for (seed, size, angle, depth) in [
        (24, [3.35, 2.72, 3.], 0., 0.),
        (514263, [5.21, 5.44, 4.36], 0.583, 1.96),
        (0, [4.59, 4.209, 3.28], -1.773, 0.113),
        (u32::MAX, [3.801, 4.21, 3.51], 2.927, 3.48),
    ] {
        let at = Wall::new([84., 7., -161.], angle);
        let home = one(seed, at, size, angle, depth);
        let [w, h, d] = size;
        let (low, high) = home.check(at, [w * 0.5 + 0.30, d * 0.5 + 0.30]);
        assert!((low + depth).abs() < 0.002, "footing {low} {depth}");
        assert!(high > h + 0.78 && high < h + 2.55, "roof {high} {h}");
        assert!(home.parts.iter().any(|p| p.material == Glass.slot()));
        // Probe both gables and both eaves from the street. Every façade
        // needs a glazed casement and a continuous weatherproof enclosure.
        let mut wall = at;
        for side in 0..4 {
            let span = if side % 2 == 0 { w } else { d };
            let mut glass = home.parts.iter().filter(|p| p.material == Glass.slot());
            assert!(glass.any(|part| {
                home.lib
                    .get(part.mesh)
                    .unwrap()
                    .vertices
                    .iter()
                    .any(|v| dot([v[3], v[4], v[5]], wall.out) > 0.99)
            }));
            for sample in [-0.379, 0.023, 0.271] {
                assert!(
                    home.trace(wall.at(span * sample, 1.391, 4.), mul(wall.out, -4.))
                        .is_some()
                );
            }
            wall = wall.next();
        }
        let down = [0., -3.59, 0.];
        for i in -2..=2 {
            for j in -2..=2 {
                let p = at.at(w * i as f32 * 0.215, h + 3., d * j as f32 * 0.215);
                let hit = home.trace(p, down);
                assert!(
                    hit.is_some() && hit != Some(Wood.slot()),
                    "exposed roof boarding at {p:?}"
                );
            }
        }
        eprintln!("home {seed} {:?} extents {low}..{high}", home.count());
    }
}

#[test]
fn ridge_rebuilds_are_repeatable_and_share_materials() {
    let root = Wall::new([0.; 3], 0.);
    let build = |seed| one(seed, root, [4.35, 3.43, 3.75], 0., 0.59);
    let home = build(12);
    assert!(home.lib == build(12).lib);
    assert!(home.lib != build(13).lib);
    let mut b = Batch::new();
    let mut rng = Rng(0xd3c87a18);
    for seed in 0..55 {
        let lot = seed + u32::from(seed >= 27);
        let p = [
            86.4 + ((lot % 11) as f32 - 5.) * 7.5,
            1.,
            -167.5 - ((lot / 11) as f32 - 2.) * 7.5,
        ];
        let size = [
            rng.range(3.35, 5.21),
            rng.range(2.72, 5.44),
            rng.range(3., 4.36),
        ];
        house(
            &mut b,
            seed,
            p,
            size,
            rng.range(-0.69, 0.69),
            rng.range(0.1, 2.1),
        );
    }
    tower(&mut b, 47, [86.4, 1., -167.5]);
    let model = Model::install(b);
    model.check(Wall::new([90., 1., -167.], 0.), [46., 27.]);
    let (vertices, triangles) = model.count();
    eprintln!(
        "55 houses + tower: {} groups, {vertices} vertices, {triangles} triangles",
        model.parts.len()
    );
    assert!(model.parts.len() < 40);
}

#[test]
fn all_four_archways_have_open_air_beside_the_bell() {
    let mut b = Batch::new();
    let mut f = Wall::new([86.4, 5.077, -167.5], 0.);
    tower(&mut b, 17, f.origin);
    let tower = Model::install(b);
    let (low, high) = tower.check(f, [1.25, 1.25]);
    eprintln!("tower {:?} extents {low}..{high}", tower.count());
    assert!(low < 0. && (high - 8.5).abs() < 0.02);
    for _ in 0..4 {
        let ray = mul(f.out, -4.);
        assert_eq!(tower.trace(f.at(0., 4.617, 2.), ray), Some(Metal.slot()));
        for side in [-0.47, 0.47] {
            assert_eq!(tower.trace(f.at(side, 4.617, 2.), ray), None);
        }
        f = f.next();
    }
}
