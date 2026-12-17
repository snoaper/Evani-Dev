//! Cambria hill town. The width and depth mark the outside walls at grade.
//! Each lot uses an independent seed so changes to joinery and stonework
//! preserve the placement of its neighbours and the layout of the terraces.
use crate::atelier::*;
use Mat::*;
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

mod belfry;
mod facade;
mod roof;
#[cfg(test)]
mod tests;

// The local quarry and timber colours are shared with the valley rocks and
// trees. Every lot in one batch also shares the same glazing and roof kilns.
const QUARRY: &[u32] = &[0x81796a, 0x988d77, 0xa59a84, 0xb0a38b, 0xc0ad90, 0x908679];
const OAK: &[u32] = &[0x382820, 0x48342a, 0x594637, 0x675341, 0x786754];
const LIME: &[u32] = &[0xdac6a0, 0xc0ad8e, 0xe0cdb1, 0xb9ac94, 0xc7a883];
const KILN: &[u32] = &[0x644337, 0x755446, 0x874c36, 0x985e47, 0xb06e47, 0x9a6044];
const SHUTTERS: &[u32] = &[0x4c5748, 0x60533e, 0x744235, 0x42534f];
const GLASS: &[u32] = &[0x42494a, 0x35403e, 0x57534a];
const IRON: u32 = 0x423e38;
const BRONZE: u32 = 0x997345;
const SHADE: u32 = 0x302b26;

/// Local X runs along the wall. Local positive Z always points outwards.
/// Retaining the basis makes opposing end walls meet exactly at the corners.
#[derive(Clone, Copy)]
struct Wall {
    origin: P,
    right: P,
    out: P,
}
impl Wall {
    fn new(origin: P, yaw: f32) -> Self {
        let (s, c) = yaw.sin_cos();
        Self {
            origin,
            right: [c, 0., -s],
            out: [s, 0., c],
        }
    }
    fn vector(self, x: f32, y: f32, z: f32) -> P {
        [
            self.right[0] * x + self.out[0] * z,
            y,
            self.right[2] * x + self.out[2] * z,
        ]
    }
    fn at(self, x: f32, y: f32, z: f32) -> P {
        add(self.origin, self.vector(x, y, z))
    }
    fn shift(self, x: f32, y: f32, z: f32) -> Self {
        Self {
            origin: self.at(x, y, z),
            ..self
        }
    }
    fn next(self) -> Self {
        Self {
            origin: self.origin,
            right: mul(self.out, -1.),
            out: self.right,
        }
    }
    fn turn(self, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Self {
            origin: self.origin,
            right: self.vector(c, 0., -s),
            out: self.vector(s, 0., c),
        }
    }
    fn face(self, b: &mut Batch, m: Mat, col: u32, rect: [f32; 4], z: f32) {
        let [l, a, r, d] = rect;
        b.quad(
            m,
            col,
            self.at(l, a, z),
            self.at(r, a, z),
            self.at(r, d, z),
            self.at(l, d, z),
        );
    }
    /// Fascia, sill or stile with sloping reveals. It abuts the surface at
    /// the back, so only the four cheeks and the front enter the mesh.
    fn trim(self, b: &mut Batch, m: Mat, col: u32, rect: [f32; 4], range: [f32; 2]) {
        let [l, a, r, d] = rect;
        let [back, front] = range;
        let chamfer = ((r - l).min(d - a) * 0.16).min(0.009);
        let mesh = b.mesh(m, col);
        let start = mesh.vertices.len() as u32;
        for (x, y, s, t) in [
            (l, a, -1., -1.),
            (r, a, 1., -1.),
            (r, d, 1., 1.),
            (l, d, -1., 1.),
        ] {
            let n = self.vector(s * FRAC_1_SQRT_2, t * FRAC_1_SQRT_2, 0.);
            vertex(mesh, self.at(x, y, back), unit(add(n, mul(self.out, 0.22))));
            vertex(
                mesh,
                self.at(x - s * chamfer, y - t * chamfer, front),
                unit(add(self.out, mul(n, 0.113))),
            );
        }
        for j in 0..4 {
            let i = start + j * 2;
            let k = start + ((j + 1) % 4) * 2;
            mesh.indices.extend([i, k, k + 1, i, k + 1, i + 1]);
        }
        mesh.indices.extend([
            start + 1,
            start + 3,
            start + 5,
            start + 1,
            start + 5,
            start + 7,
        ]);
    }
    fn brace(self, b: &mut Batch, col: u32, a: [f32; 2], c: [f32; 2], width: f32, z: f32) {
        b.beam(
            Wood,
            col,
            self.at(a[0], a[1], z),
            self.at(c[0], c[1], z),
            z * 2. + 0.012,
            width,
        );
    }
}

fn vertex(mesh: &mut Mesh, p: P, n: P) {
    mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
}

/// Independent construction streams are hashed before seeding the LCG so
/// sequential street numbers do not select the same finish or floor plan.
fn stream(seed: u32, part: u32) -> Rng {
    let mut x = seed ^ part.wrapping_mul(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    Rng(x ^ (x >> 16))
}

#[derive(Clone, Copy)]
struct Finish {
    lime: u32,
    oak: u32,
    paint: u32,
    kiln: usize,
    framed: bool,
    louvres: bool,
}
impl Finish {
    fn choose(r: &mut Rng) -> Self {
        Self {
            lime: r.pick(LIME),
            oak: r.pick(&OAK[1..4]),
            paint: r.pick(SHUTTERS),
            kiln: (r.unit() * 3.) as usize,
            framed: r.unit() < 0.42,
            louvres: r.unit() < 0.44,
        }
    }
    fn fired(self, r: &mut Rng) -> u32 {
        r.pick(&KILN[self.kiln..self.kiln + 4])
    }
}

/// Build from finished grade. The retaining courses descend by the actual
/// depth of the terrace, independent of the height of the rooms above.
pub(super) fn house(b: &mut Batch, seed: u32, centre: P, size: P, yaw: f32, foundation: f32) {
    let [width, height, depth] = size;
    let root = Wall::new(centre, yaw);
    let mut layout = stream(seed, 1);
    let finish = Finish::choose(&mut layout);
    let front_gable = layout.unit() < 0.29;
    let (length, span, roof_frame) = if front_gable {
        (depth, width, root.next())
    } else {
        (width, depth, root)
    };
    let rise = span * layout.range(0.243, 0.324);
    let plinth = layout.range(0.488, 0.71);
    let mut face = root;
    for side in 0..4 {
        let end = side % 2 == 1;
        let (w, d) = if end { (depth, width) } else { (width, depth) };
        let gabled = end != front_gable;
        let mut r = stream(seed, side + 11);
        let wall = face.shift(0., 0., d * 0.5);
        let spec = facade::Storeys {
            width: w,
            height,
            plinth,
            footing: foundation,
            entry: side == 0,
        };
        facade::wall(b, &mut r, wall, finish, spec);
        if gabled {
            roof::gable(b, &mut r, wall.shift(0., height, 0.), finish, span, rise);
        }
        face = face.next();
    }
    roof::build(
        b,
        &mut stream(seed, 23),
        roof_frame.shift(0., height, 0.),
        finish,
        [length, height, span],
        rise,
    );
}

pub(super) fn tower(b: &mut Batch, seed: u32, at: P) {
    belfry::build(b, seed, Wall::new(at, 0.));
}
