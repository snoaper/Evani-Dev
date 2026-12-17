//! Bell Yard. Facades use metres along the wall, height and outward relief.
//! All four sides of each house share the same joinery and masonry tools.
use crate::atelier::*;
use Mat::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod backstreet;
mod buildings;
mod facade;
mod garden;
mod ground;
mod market;
mod well;

const STONE: &[u32] = &[
    0x968a78, 0xa59c8b, 0xb6ab97, 0x948e87, 0x80786c, 0xa59487, 0xafa492,
];
const PALE: &[u32] = &[0xc8bcaa, 0xb6ab97, 0xb0a18c, 0xb9a997, 0xafa492];
const PAVING: &[u32] = &[
    0x998e7e, 0x93887a, 0x9b9186, 0xa4998b, 0x958c82, 0x897d74, 0x8c8271, 0xafa492,
];
const OAK: &[u32] = &[0x644832, 0x705038, 0x553b29, 0x5a402f, 0x795b42];
const TILE: &[u32] = &[
    0x944f39, 0x985e47, 0x87513d, 0x814939, 0x9a6044, 0xa66447, 0x80483b,
];
const LIME: &[u32] = &[0xd2c4ac, 0xe0cdb1, 0xc0ad96, 0xc3b9a7];
const MORTAR: u32 = 0x6a6154;
const UMBER: u32 = 0x422f23;
const IRON: u32 = 0x423e38;
const BRASS: u32 = 0x9f723e;
const DARK: u32 = 0x30271e;
const SOIL: u32 = 0x4c3b28;
const LIGHT: u32 = 0xffaf51;
const LINEN: u32 = 0xecdcbf;
const HERBS: &[u32] = &[0x4a5421, 0x575e26, 0x6b742d, 0x434d23, 0x777e39, 0x849044];
const BLOOMS: &[u32] = &[0xba4133, 0xda553b, 0xf5c153, 0xdbddd1];
const UP: P = [0., 1., 0.];

/// A local wall, object or street frame, its face looking down positive Z.
#[derive(Clone, Copy)]
struct Frame {
    o: P,
    yaw: f32,
}
impl Frame {
    const fn new(o: P, yaw: f32) -> Self {
        Self { o, yaw }
    }
    fn at(self, x: f32, y: f32, z: f32) -> P {
        let (s, c) = self.yaw.sin_cos();
        add(self.o, [x * c + z * s, y, z * c - x * s])
    }
    fn shifted(self, x: f32, y: f32, z: f32, yaw: f32) -> Self {
        Self::new(self.at(x, y, z), self.yaw + yaw)
    }
    fn part(self, b: &mut Batch, m: Mat, col: u32, p: P, sz: P) {
        b.block_yaw(m, col, self.at(p[0], p[1], p[2]), sz, 0., self.yaw);
    }
    fn timber(self, b: &mut Batch, col: u32, p: P, sz: P) {
        self.part(b, Wood, col, p, sz);
    }
    fn rail(self, b: &mut Batch, col: u32, a: P, d: P, w: f32, h: f32) {
        b.beam(
            Wood,
            col,
            self.at(a[0], a[1], a[2]),
            self.at(d[0], d[1], d[2]),
            w,
            h,
        );
    }
}

/// The outer four corners are irregularly clipped, then pitched inwards along
/// an arris. The inset follows the face, so it works on sloping or radial work.
fn hewn(b: &mut Batch, r: &mut Rng, col: u32, corners: [P; 4], depth: f32, chip: f32) {
    let n = unit(cross(
        sub(corners[1], corners[0]),
        sub(corners[3], corners[0]),
    ));
    let mid = mul(
        add(add(corners[0], corners[1]), add(corners[2], corners[3])),
        0.25,
    );
    let mut rim = [[0.; 3]; 8];
    let mut face = rim;
    for i in 0..4 {
        let a = corners[i];
        let k = r.range(0.42, 1.66) * chip;
        for side in 0..2 {
            let v = sub(corners[(i + 3 + side * 2) % 4], a);
            let j = 2 * i + side;
            // Convert an absolute chip distance to a displacement on this edge.
            rim[j] = add(
                a,
                mul(
                    unit(v),
                    (k * r.range(0.55, 1.36)).min(dot(v, v).sqrt() * 0.28),
                ),
            );
            face[j] = add(
                rim[j],
                add(
                    mul(unit(sub(mid, rim[j])), chip * r.range(0.23, 0.66)),
                    mul(n, chip * r.range(0.27, 0.60)),
                ),
            );
        }
    }
    let top = add(mid, mul(n, chip * 0.72));
    let mesh = b.mesh(Rock, col);
    let base = mesh.vertices.len() as u32;
    let push =
        |mesh: &mut Mesh, p: P, n: P| mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
    push(mesh, top, n);
    for j in 0..8 {
        let side = unit(cross(sub(rim[(j + 1) % 8], rim[(j + 7) % 8]), n));
        push(mesh, face[j], unit(add(n, mul(side, 0.16))));
        push(mesh, rim[j], unit(add(side, mul(n, 0.63))));
        push(mesh, sub(rim[j], mul(n, depth)), side);
    }
    for j in 0..8 {
        let a = base + 1 + 3 * j;
        let d = base + 1 + 3 * ((j + 1) % 8);
        mesh.indices.extend([
            base,
            a,
            d,
            a,
            a + 1,
            d + 1,
            a,
            d + 1,
            d,
            a + 1,
            a + 2,
            d + 2,
            a + 1,
            d + 2,
            d + 1,
        ]);
    }
}

/// Fired clay, hoops, mouldings and turned wooden vessels all use true sections.
fn turned(b: &mut Batch, m: Mat, col: u32, p: P, profile: &[[f32; 2]], sides: usize) {
    b.yaw(m, col, lathe(profile, sides), p, 0.);
}

/// Circles in the same east/north convention used by the shared survey.
pub(crate) fn street_contacts(out: &mut Vec<P>, origin: P) {
    backstreet::contacts(out, origin);
}

pub fn build(b: &mut Batch, seed: u32) {
    // Independent seeds preserve placement when a neighbouring trade changes.
    ground::court(b, &mut Rng(seed));
    buildings::district(b, &mut Rng(seed ^ 0xac09_a546));
    well::spring(b, &mut Rng(seed ^ 0x6adc_54f3));
    market::stalls(b, &mut Rng(seed ^ 0x7101_faa6));
    garden::plantings(b, &mut Rng(seed ^ 0x39e6_dfb5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn market_gate_contacts_leave_a_through_lane() {
        let mut contacts = Vec::new();
        let anchor = [55., 0., 73.];
        street_contacts(&mut contacts, anchor);
        for j in -92..=8 {
            let x = j as f32 * 0.25;
            for z in [-0.73, 0., 0.73] {
                assert!(
                    contacts
                        .iter()
                        .all(|&[a, d, r]| (a - x - anchor[0]).hypot(d + z + anchor[2]) > r),
                    "blocked at {x},{z}"
                );
            }
        }
        for j in -99..=0 {
            let z = j as f32 * 0.25;
            assert!(
                contacts
                    .iter()
                    .all(|&[a, d, r]| (a - 1.5 - anchor[0]).hypot(d + z + anchor[2]) > r),
                "stair blocked at {z}"
            );
        }
        for (x, z) in [
            (-12.2, 2.1),
            (-12.2, -4.25),
            (-6.546, 2.03),
            (14.43, -34.516),
        ] {
            assert!(
                contacts
                    .iter()
                    .any(|&[a, d, r]| (a - x - anchor[0]).hypot(d + z + anchor[2]) < r)
            );
        }
    }

    #[test]
    fn yard_surfaces_lane_and_lamp_sightlines() {
        // The second sample is the market stream of Valdora seed 514263.
        for seed in [0x04bd_1942, 0x0221_485a] {
            inspect_market(seed);
        }
    }

    fn inspect_market(seed: u32) {
        let mut batch = Batch::new();
        build(&mut batch, seed);
        let mut lib = MeshLibrary::default();
        let parts = batch.install(&mut lib).unwrap();
        assert!(!parts.is_empty() && parts.len() <= 200);
        let mut triangles = 0;
        let mut vertices = 0;
        let eye = [0., 2.08, 0.];
        let landmarks = [
            ("wall sconce", [-2.72, 1.94, -8.06]),
            ("inn lantern", [-4.94, 1.47, -10.04]),
            ("stall lamp", [4.32, 1.29, -6.9]),
            ("bell", [14.43, 9.97, -34.516]),
        ];
        for part in &parts {
            let mesh = lib.get(part.mesh).unwrap();
            let origin = sub(eye, part.position);
            triangles += mesh.indices.len() / 3;
            vertices += mesh.vertices.len();
            for v in &mesh.vertices {
                assert!(v.iter().all(|a| a.is_finite()));
                let n = [v[3], v[4], v[5]];
                assert!((dot(n, n) - 1.).abs() < 0.001, "non-unit normal {v:?}");
                let [x, y, z] = add([v[0], v[1], v[2]], part.position);
                // The west lane is open to both the body and the eye. Above
                // the street the gate is a vault rather than a solid building.
                assert!(z >= -37.0, "market mesh outside its north boundary {v:?}");
                if (-23.0..2.0).contains(&x) && z.abs() < 0.58 {
                    assert!(!(0.16..2.31).contains(&y), "west lane obstructed by {v:?}");
                }
                if (1.19..1.81).contains(&x) && (-25.14..0.).contains(&z) {
                    let floor = ((-z - 13.55) / 0.4).ceil().clamp(0., 7.) * 0.16;
                    assert!(
                        y < floor + 0.186 || y > floor + 2.01,
                        "lane obstructed by {v:?}"
                    );
                }
            }
            let point = |i: u32| {
                let v = mesh.vertices[i as usize];
                [v[0], v[1], v[2]]
            };
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let u = sub(point(b), point(a));
                let v = sub(point(c), point(a));
                let n = cross(u, v);
                assert!(
                    dot(n, n) > 1.0e-19,
                    "degenerate triangle in {:?}",
                    part.mesh
                );
                // Barycentric segment tests stop just short of the objects.
                // This catches a branch, roof or post crossing the sightline.
                let delta = sub(origin, point(a));
                let side = dot(n, delta);
                if side <= 0. {
                    continue;
                }
                for (name, target) in landmarks {
                    let ray = sub(target, eye);
                    let det = -dot(n, ray);
                    if side >= det * 0.96 {
                        continue;
                    }
                    let x = dot(delta, cross(ray, v));
                    if x < 0. || x > det {
                        continue;
                    }
                    let y = dot(ray, cross(delta, u));
                    assert!(
                        y < 0. || x + y > det,
                        "{name} obscured at {:?}",
                        lerp(eye, target, side / det)
                    );
                }
            }
        }
        eprintln!(
            "{} groups, {vertices} vertices, {triangles} triangles",
            parts.len()
        );
    }
}
