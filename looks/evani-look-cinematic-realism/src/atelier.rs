//! Instance assembly, sRGB pigments, seeded sampling and grouped model surfaces.
//! Each batch is reusable in any game with the Cinematic Realism look.
pub use evani_render::{
    mesh::{Mesh, MeshId, MeshLibrary},
    world::MeshInstance,
};
#[cfg(feature = "sculpt")]
pub use evani_world_engram::contour::{lathe, rounded_box, sweep};
pub use evani_world_engram::style::{linear, transform};
use std::collections::BTreeMap;

pub type P = [f32; 3];
pub type Parts = Vec<MeshInstance>;

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Mat {
    Meadow,
    Leaf,
    Wood,
    Plaster,
    Tile,
    Metal,
    Asphalt,
    Dark,
    Glass,
    Cloth,
    Paint,
    Water,
    Rock,
    Sky,
    Light,
    Skin,
}

impl Mat {
    pub const ALL: [Self; 16] = [
        Self::Meadow,
        Self::Leaf,
        Self::Wood,
        Self::Plaster,
        Self::Tile,
        Self::Metal,
        Self::Asphalt,
        Self::Dark,
        Self::Glass,
        Self::Cloth,
        Self::Paint,
        Self::Water,
        Self::Rock,
        Self::Sky,
        Self::Light,
        Self::Skin,
    ];
    pub const NAMES: [&'static str; 16] = [
        "meadow", "leaf", "wood", "plaster", "tile", "metal", "asphalt", "dark", "glass", "cloth",
        "paint", "water", "rock", "sky", "light", "skin",
    ];
    pub fn slot(self) -> u32 {
        self as u32
    }
}

pub fn rgb(hex: u32) -> [f32; 4] {
    let [r, g, b] = linear(hex);
    [r, g, b, 1.]
}
pub fn add(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn mul(a: P, k: f32) -> P {
    a.map(|x| x * k)
}
pub fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn unit(a: P) -> P {
    let n = dot(a, a);
    if n < 1.0e-16 {
        [0., 1., 0.]
    } else {
        mul(a, n.sqrt().recip())
    }
}
pub fn lerp(a: P, b: P, t: f32) -> P {
    add(a, mul(sub(b, a), t))
}
#[derive(Debug, Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn pick(&mut self, values: &[u32]) -> u32 {
        if values.is_empty() {
            0xffffff
        } else {
            values[(self.unit() * values.len() as f32) as usize % values.len()]
        }
    }
}

type SurfaceMeshes = BTreeMap<(Mat, u32), Mesh>;

/// A shape ID is local to one batch. The first placement supplies its
/// geometry, subsequent placements carry only a transform and pigment.
#[derive(Default)]
struct Shared {
    shapes: BTreeMap<u32, (Mesh, Parts)>,
    assemblies: BTreeMap<u32, (SurfaceMeshes, Parts)>,
}

#[derive(Default)]
pub struct Batch {
    groups: SurfaceMeshes,
    // Preserve the usual lightweight material-only assembly until a model
    // actually requests instancing.
    shared: Option<Box<Shared>>,
    assembling: bool,
}

fn pose(at: P, yaw: f32, scale: P, tint: u32) -> MeshInstance {
    MeshInstance {
        rotation: evani_render::math::quat_axis_angle([0., 1., 0.], yaw),
        scale,
        color: rgb(tint),
        ..MeshInstance::new(MeshId::CUBE, at)
    }
}

fn tint_pigment(color: u32, tint: u32) -> u32 {
    [0, 8, 16].iter().fold(0, |bits, &shift| {
        let v = (((color >> shift) & 255) * ((tint >> shift) & 255) + 127) / 255;
        bits | (v << shift)
    })
}

impl Batch {
    /// True inside a grove builder. Emit local geometry directly if the
    /// builder can do so, avoiding nested placement calculations.
    pub fn assembling(&self) -> bool {
        self.assembling
    }

    fn bake(&mut self, mat: Mat, col: u32, at: P, yaw: f32, scale: P, mut mesh: Mesh) {
        for v in &mut mesh.vertices {
            for k in 0..3 {
                v[k] *= scale[k];
            }
            let n = unit([v[3] / scale[0], v[4] / scale[1], v[5] / scale[2]]);
            v[3..].copy_from_slice(&n);
        }
        self.yaw(mat, col, mesh, at, yaw);
    }

    /// Place one mesh with independent material, sRGB pigment, position,
    /// yaw about +Y (radians), and positive local XYZ scale. The builder is
    /// evaluated only on the first placement of this ID in a top-level batch.
    /// Nested models bake their local pose into the parent assembly.
    #[allow(clippy::too_many_arguments)] // A transform plus one material override.
    pub fn prototype(
        &mut self,
        id: u32,
        mat: Mat,
        col: u32,
        at: P,
        yaw: f32,
        scale: P,
        build: impl FnOnce() -> Mesh,
    ) {
        if self.assembling {
            self.bake(mat, col, at, yaw, scale, build());
            return;
        }
        let shared = self.shared.get_or_insert_with(Default::default);
        let (_, instances) = shared
            .shapes
            .entry(id)
            .or_insert_with(|| (build(), Vec::new()));
        let mut part = pose(at, yaw, scale, col);
        part.material = mat.slot();
        instances.push(part);
    }

    /// Place a multipart prototype. Material groups share one mesh each
    /// across all placements of the same ID. Tint is an sRGB multiplier
    /// (0xffffff is neutral). The local origin can be anywhere in the model.
    pub fn grove(
        &mut self,
        id: u32,
        at: P,
        yaw: f32,
        scale: P,
        tint: u32,
        build: impl FnOnce(&mut Batch),
    ) {
        let assemble = || {
            let mut local = Batch {
                assembling: true,
                ..Self::default()
            };
            build(&mut local);
            local.groups
        };
        if self.assembling {
            for ((mat, col), mesh) in assemble() {
                self.bake(mat, tint_pigment(col, tint), at, yaw, scale, mesh);
            }
            return;
        }
        let shared = self.shared.get_or_insert_with(Default::default);
        let (_, instances) = shared
            .assemblies
            .entry(id)
            .or_insert_with(|| (assemble(), Vec::new()));
        instances.push(pose(at, yaw, scale, tint));
    }
    pub fn new() -> Self {
        Self::default()
    }
    pub fn mesh(&mut self, m: Mat, col: u32) -> &mut Mesh {
        self.groups.entry((m, col)).or_default()
    }
    pub fn tri(&mut self, m: Mat, col: u32, a: P, b: P, c: P) {
        let n = unit(cross(sub(b, a), sub(c, a)));
        let mesh = self.mesh(m, col);
        let i = mesh.vertices.len() as u32;
        for p in [a, b, c] {
            mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        }
        mesh.indices.extend([i, i + 1, i + 2]);
    }
    /// Counter-clockwise from outside. Use reversed order for the back face.
    pub fn quad(&mut self, m: Mat, col: u32, a: P, b: P, c: P, d: P) {
        let n = unit(cross(sub(b, a), sub(d, a)));
        let mesh = self.mesh(m, col);
        let i = mesh.vertices.len() as u32;
        for p in [a, b, c, d] {
            mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        }
        mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn put(&mut self, m: Mat, col: u32, mesh: Mesh) {
        let dst = self.mesh(m, col);
        let base = dst.vertices.len() as u32;
        dst.vertices.extend(mesh.vertices);
        dst.indices
            .extend(mesh.indices.into_iter().map(|x| base + x));
    }
    pub fn yaw(&mut self, m: Mat, col: u32, mut mesh: Mesh, at: P, yaw: f32) {
        let (s, c) = yaw.sin_cos();
        for v in &mut mesh.vertices {
            let [x, y, z, u, h, w] = *v;
            *v = [
                at[0] + x * c + z * s,
                at[1] + y,
                at[2] + z * c - x * s,
                u * c + w * s,
                h,
                w * c - u * s,
            ];
        }
        self.put(m, col, mesh);
    }
    pub fn ellipsoid(&mut self, m: Mat, col: u32, at: P, size: P, sides: u32) {
        let mut mesh = evani_render::mesh::sphere(sides.clamp(6, 128), (sides / 2).clamp(4, 64));
        for v in &mut mesh.vertices {
            let n = unit(std::array::from_fn(|k| v[k + 3] / size[k].max(1.0e-6)));
            for k in 0..3 {
                v[k] = at[k] + size[k] * v[k];
                v[k + 3] = n[k];
            }
        }
        self.put(m, col, mesh);
    }
    /// Centred cuboid, full dimensions. A radius of zero has sharp edges.
    pub fn block(&mut self, m: Mat, col: u32, centre: P, size: P, radius: f32) {
        self.block_yaw(m, col, centre, size, radius, 0.);
    }
    pub fn block_yaw(&mut self, m: Mat, col: u32, centre: P, size: P, radius: f32, yaw: f32) {
        let mesh = box_mesh(size, radius);
        self.yaw(m, col, mesh, centre, yaw);
    }
    /// Rectangular section following segment a-b, width in the horizontal
    /// direction, thickness normal to the segment. A vertical post has X width.
    pub fn beam(&mut self, m: Mat, col: u32, a: P, b: P, width: f32, thickness: f32) {
        let dir = sub(b, a);
        let len = dot(dir, dir).sqrt();
        if len < 1.0e-5 {
            return;
        }
        let z = mul(dir, len.recip());
        let x = if z[1].abs() > 0.99999 {
            [1., 0., 0.]
        } else {
            unit(cross([0., 1., 0.], z))
        };
        let y = unit(cross(z, x));
        let turn = |u, v, w| add(mul(x, u), add(mul(y, v), mul(z, w)));
        let at = lerp(a, b, 0.5);
        let mut mesh = box_mesh([width, thickness, len], 0.);
        for v in &mut mesh.vertices {
            let p = add(at, turn(v[0], v[1], v[2]));
            let n = turn(v[3], v[4], v[5]);
            *v = [p[0], p[1], p[2], n[0], n[1], n[2]];
        }
        self.put(m, col, mesh);
    }
    #[cfg(feature = "sculpt")]
    pub fn tube(&mut self, m: Mat, col: u32, path: &[(P, f32)], sides: usize) {
        self.put(m, col, sweep(path, sides));
    }
    #[cfg(feature = "sculpt")]
    pub fn rod(&mut self, m: Mat, col: u32, a: P, b: P, r: f32, sides: usize) {
        self.tube(m, col, &[(a, r), (b, r)], sides);
    }
    /// Distinct mesh slots needed at installation, independent of placement count.
    pub fn len(&self) -> usize {
        let count = |g: &SurfaceMeshes| g.values().filter(|m| !m.indices.is_empty()).count();
        let base = count(&self.groups);
        let Some(shared) = &self.shared else {
            return base;
        };
        base + shared
            .shapes
            .values()
            .filter(|(mesh, _)| !mesh.indices.is_empty())
            .count()
            + shared
                .assemblies
                .values()
                .map(|(groups, _)| count(groups))
                .sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn install(self, lib: &mut MeshLibrary) -> Result<Parts, String> {
        let needed = self.len();
        if lib.live_count() + needed > evani_render::mesh::MAX_CUSTOM_MESHES {
            return Err(format!(
                "mesh slots {} + {} over the engine limit",
                lib.live_count(),
                needed
            ));
        }
        if let Some(shared) = &self.shared {
            let poses = shared
                .shapes
                .values()
                .map(|(_, poses)| poses)
                .chain(shared.assemblies.values().map(|(_, poses)| poses));
            for p in poses.flatten() {
                if !p.position.iter().chain(&p.rotation).all(|x| x.is_finite())
                    || !p.scale.iter().all(|&x| x.is_finite() && x > 0.)
                {
                    return Err("invalid instance transform".into());
                }
            }
        }
        let mut parts = Vec::with_capacity(needed);
        for ((mat, hex), mesh) in self.groups {
            if mesh.indices.is_empty() {
                continue;
            }
            let id = lib.try_add(mesh).map_err(|e| e.to_string())?;
            parts.push(MeshInstance {
                material: mat.slot(),
                color: rgb(hex),
                ..MeshInstance::new(id, [0.; 3])
            });
        }
        if let Some(shared) = self.shared {
            for (mesh, instances) in shared.shapes.into_values() {
                if mesh.indices.is_empty() {
                    continue;
                }
                let mesh = lib.try_add(mesh).map_err(|e| e.to_string())?;
                parts.extend(
                    instances
                        .into_iter()
                        .map(|instance| MeshInstance { mesh, ..instance }),
                );
            }
            for (groups, instances) in shared.assemblies.into_values() {
                for ((mat, hex), surface) in groups {
                    if surface.indices.is_empty() {
                        continue;
                    }
                    let mesh = lib.try_add(surface).map_err(|e| e.to_string())?;
                    let pigment = rgb(hex);
                    parts.extend(instances.iter().map(|&instance| MeshInstance {
                        mesh,
                        material: mat.slot(),
                        color: std::array::from_fn(|i| pigment[i] * instance.color[i]),
                        ..instance
                    }));
                }
            }
        }
        Ok(parts)
    }
}
fn box_mesh(size: P, _radius: f32) -> Mesh {
    #[cfg(feature = "sculpt")]
    if _radius > 0. {
        return rounded_box(size, _radius, 6);
    }
    let mut mesh = evani_render::mesh::cube();
    for v in &mut mesh.vertices {
        for k in 0..3 {
            v[k] *= size[k];
        }
    }
    mesh
}

fn rotate(q: [f32; 4], p: P) -> P {
    let v = [q[0], q[1], q[2]];
    let twice = mul(cross(v, p), 2.);
    add(p, add(mul(twice, q[3]), cross(v, twice)))
}

/// Local to world, including instance scale and rotation for CPU probes.
pub fn placed(part: &MeshInstance, p: P) -> P {
    add(
        part.position,
        rotate(part.rotation, std::array::from_fn(|i| p[i] * part.scale[i])),
    )
}

/// Trace non-normalized world-space rays against both sides, transforming
/// each ray into prototype space. Reject distant trees by their actual box
/// before visiting any of their triangles. The ray parameter is unchanged.
#[cfg(test)]
pub(crate) fn probe_scene<const N: usize>(
    lib: &MeshLibrary,
    parts: &Parts,
    origin: P,
    eye: P,
    probes: &mut [(P, f32, u32); N],
) {
    fn bounds(mesh: &Mesh) -> (P, P) {
        let mut low = [f32::INFINITY; 3];
        let mut high = [f32::NEG_INFINITY; 3];
        for v in &mesh.vertices {
            for k in 0..3 {
                low[k] = low[k].min(v[k]);
                high[k] = high[k].max(v[k]);
            }
        }
        (low, high)
    }
    fn overlaps((lo, hi): (P, P), at: P, dir: P, mut far: f32) -> bool {
        let mut near = 0.0f32;
        for i in 0..3 {
            if dir[i].abs() < 1e-10 {
                if at[i] < lo[i] || at[i] > hi[i] {
                    return false;
                }
                continue;
            }
            let a = (lo[i] - at[i]) / dir[i];
            let b = (hi[i] - at[i]) / dir[i];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if far < near {
                return false;
            }
        }
        true
    }
    let mut boxes = BTreeMap::new();
    for part in parts {
        let mesh = lib.get(part.mesh).unwrap();
        let extent = *boxes.entry(part.mesh.0).or_insert_with(|| bounds(mesh));
        let [x, y, z, w] = part.rotation;
        let inv = |v: P| {
            let p = rotate([-x, -y, -z, w], v);
            std::array::from_fn(|i| p[i] / part.scale[i])
        };
        let local = inv(sub(eye, add(origin, part.position)));
        for (dir, depth, kind) in probes.iter_mut() {
            let ray = inv(*dir);
            if !overlaps(extent, local, ray, *depth) {
                continue;
            }
            // Project once along the dominant ray component. Adjacent triangles
            // now evaluate their common edge with exactly opposite signs.
            // Use f64 before subtraction so quarter-metre river rows remain
            // hit-testable hundreds of metres from the eye.
            let k = if ray[0].abs() > ray[1].abs() { 0 } else { 1 };
            let k = if ray[2].abs() > ray[k].abs() { 2 } else { k };
            if ray[k] == 0. {
                continue;
            }
            let (x, y) = ((k + 1) % 3, (k + 2) % 3);
            let rz = f64::from(ray[k]).recip();
            let sx = f64::from(ray[x]) * rz;
            let sy = f64::from(ray[y]) * rz;
            let project = |i: u32| {
                let v = mesh.vertices[i as usize];
                let z = f64::from(v[k]) - f64::from(local[k]);
                [
                    f64::from(v[x]) - f64::from(local[x]) - sx * z,
                    f64::from(v[y]) - f64::from(local[y]) - sy * z,
                    z * rz,
                ]
            };
            let edge = |a: [f64; 3], b: [f64; 3]| a[0] * b[1] - a[1] * b[0];
            for &[i, j, k] in mesh.indices.as_chunks::<3>().0 {
                let (a, b, c) = (project(i), project(j), project(k));
                let u = edge(b, c);
                let v = edge(c, a);
                let w = edge(a, b);
                if (u < 0. || v < 0. || w < 0.) && (u > 0. || v > 0. || w > 0.) {
                    continue;
                }
                let det = u + v + w;
                if det == 0. {
                    continue;
                }
                let t = ((a[2] * u + b[2] * v + c[2] * w) / det) as f32;
                if t > 0. && t < *depth {
                    *depth = t;
                    *kind = part.material;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_prototype_is_shared_across_pigments_scales_and_rotations() {
        let mut batch = Batch::new();
        let mut made = 0;
        for n in 0..47 {
            let tint = if n == 0 { 0xdec983 } else { 0x368266 };
            batch.prototype(
                18,
                Mat::Leaf,
                tint,
                [3. * n as f32, 0., 0.],
                std::f32::consts::FRAC_PI_2,
                [2., 1., 0.5],
                || {
                    made += 1;
                    evani_render::mesh::cube()
                },
            );
        }
        assert_eq!(made, 1);
        assert_eq!(batch.len(), 1);
        let mut lib = MeshLibrary::default();
        let parts = batch.install(&mut lib).unwrap();
        assert_eq!(lib.live_count(), 1);
        assert_eq!(parts.len(), 47);
        assert!(parts.iter().all(|p| p.mesh == parts[0].mesh));
        assert_ne!(parts[0].color, parts[1].color);
        let mut ray = [([0., 0., -1.], f32::INFINITY, u32::MAX)];
        probe_scene(&lib, &parts, [10., 0., 0.], [13., 0., 4.], &mut ray);
        assert_eq!(ray[0].2, Mat::Leaf.slot());
        assert!((ray[0].1 - 3.).abs() < 1e-5);
        let p = placed(&parts[1], [0.5, 0., 0.]);
        assert!((p[2] + 1.).abs() < 1e-5 && (p[0] - 3.).abs() < 1e-5);
    }
    #[test]
    fn grove_uses_one_slot_per_surface_and_preserves_static_batches() {
        let mut b = Batch::new();
        b.block(Mat::Wood, 0x735447, [0.; 3], [1.; 3], 0.);
        let mut count = 0;
        for (i, tint) in [0xffffff, 0x758277].into_iter().enumerate() {
            b.grove(7, [i as f32, 0., 1.], 0.5, [1.; 3], tint, |local| {
                count += 1;
                assert!(local.assembling());
                local.block(Mat::Leaf, 0x829642, [0.; 3], [1.; 3], 0.);
                local.block(Mat::Wood, 0x735447, [0.; 3], [1.; 3], 0.);
                local.block(Mat::Wood, 0x735447, [1.; 3], [1.; 3], 0.);
            });
        }
        assert_eq!(count, 1);
        assert_eq!(b.len(), 3);
        let mut lib = MeshLibrary::default();
        let parts = b.install(&mut lib).unwrap();
        assert_eq!((lib.live_count(), parts.len()), (3, 5));
        assert_eq!(parts[0].position, [0.; 3]);
        assert_eq!(parts[0].color, rgb(0x735447));
        assert_eq!(parts[1].mesh, parts[2].mesh);
        assert_ne!(parts[1].color, parts[2].color);
        assert_eq!(parts[1].color, rgb(0x829642));
    }
    #[cfg(feature = "sculpt")]
    #[test]
    fn exact_river_rows_have_no_shared_edge_cracks() {
        use evani_world_engram::uplands::{WATER, river};
        let mut batch = Batch::new();
        let m = batch.mesh(Mat::Water, 0x829eaa);
        for d in [222., 239.] {
            for depth in [d - 0.25, d, d + 0.25] {
                let (x, width) = river(depth);
                let half = width + 1.;
                let l = m.vertices.len() as u32;
                m.vertices.push([x - half, WATER, -depth, 0., 1., 0.]);
                m.vertices.push([x + half, WATER, -depth, 0., 1., 0.]);
                if depth > d - 0.25 {
                    m.indices.extend([l - 2, l - 1, l, l, l - 1, l + 1]);
                }
            }
        }
        let mut lib = MeshLibrary::default();
        let parts = batch.install(&mut lib).unwrap();
        for offset in [0., 0.6] {
            let eye = [offset, 17.64 + offset * 0.22, 0.];
            let mut rays = [[8.5, 0.04, -222.], [16.9, 0.04, -239.]]
                .map(|p| (sub(p, eye), f32::INFINITY, u32::MAX));
            probe_scene(&lib, &parts, [0., 16., 0.], eye, &mut rays);
            for (dir, t, mat) in rays {
                assert_eq!(mat, Mat::Water.slot(), "missing row on {dir:?}");
                assert!((t - 1.).abs() < 1.0e-6);
            }
        }
    }

    #[test]
    fn preflight_fails_before_consuming_slots() {
        let mut lib = MeshLibrary::default();
        for _ in 1..evani_render::mesh::MAX_CUSTOM_MESHES {
            lib.try_add(Mesh::default()).unwrap();
        }
        let count = lib.live_count();
        let mut b = Batch::new();
        b.block(Mat::Rock, 0x748087, [0.; 3], [1.; 3], 0.);
        b.prototype(
            1,
            Mat::Wood,
            0x8c5729,
            [0.; 3],
            0.,
            [1.; 3],
            evani_render::mesh::cube,
        );
        assert!(b.install(&mut lib).is_err());
        assert_eq!(lib.live_count(), count);
    }
}
