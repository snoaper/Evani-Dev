// evani-block mod: feature = "material-dirt-road-with-ruts"
// evani-block material: material-dirt-road-with-ruts 22700
// evani-block seed: rutted_road::SEED
// evani-block heap: rutted_road::piece(seed, 1.0)
//! A sample of packed road soil cut through two wheel ruts. The road is a
//! height field with a closed, broken edge. The soil paint and geometry are
//! usable together in a game or separately on a larger stretch of road.

use evani_procedural::Part;
use evani_procedural::noise::{hash2, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

const HALF_WIDTH: f32 = 1.18;
const HALF_LENGTH: f32 = 2.02;
const LEVEL: f32 = 0.226;
const CRUST: usize = 0;
const BED: usize = 5;
const CUT: usize = 7;
const PEBBLE: usize = 10;
const INK: usize = 13;
const PALETTE: [[u8; 3]; 16] = [
    [90, 92, 102],
    [99, 101, 111],
    [107, 109, 119],
    [117, 119, 130],
    [129, 131, 142],
    [87, 90, 102],
    [97, 100, 111],
    [69, 71, 80],
    [76, 78, 87],
    [84, 86, 95],
    [92, 94, 103],
    [116, 117, 126],
    [146, 148, 157],
    [35, 38, 46],
    [61, 64, 73],
    [148, 150, 161],
];

pub const SEED: u32 = 227;

fn noise(x: f32, z: f32, seed: u32) -> f32 {
    value2(x, z, seed) * 2.0 - 1.0
}

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Signed distance across each rut in units of its local half-width. The
/// wheel paths share the slow bend, and their banks crumble independently.
fn rut(x: f32, z: f32, seed: u32) -> f32 {
    let bend = 0.076 * (1.75 * z + 0.6).sin() + 0.032 * noise(9.0, z * 2.4, seed);
    let right = x > bend;
    let side = if right { 1.0 } else { -1.0 };
    let wander = 0.045 * noise(side * 4.0, z * 1.9, seed + 2);
    let width = 0.215
        + 0.047 * noise(side * 9.0, z * 3.6, seed + 4)
        + 0.023 * noise(side * 7.0, z * 12.0, seed + 5);
    (x - bend - side * 0.55 - wander) / width
}

/// A jittered cellular field gives exposed earth softly uneven plates and
/// small recessed seams. Its influence tapers out in the worn track beds.
fn plates(x: f32, z: f32, seed: u32) -> (f32, f32) {
    let u = 9.5 * x + 0.27 * noise(x * 29.0, z * 29.0, seed + 6);
    let v = 8.0 * z + 0.27 * noise(x * 26.0, z * 25.0, seed + 7);
    let (ix, iz) = (u.floor() as i32, v.floor() as i32);
    let (mut closest, mut second, mut colour) = (f32::MAX, f32::MAX, 0.0);
    for j in iz - 1..=iz + 1 {
        for i in ix - 1..=ix + 1 {
            let dx = i as f32 + 0.12 + 0.76 * hash2(i, j, seed + 8) - u;
            let dz = j as f32 + 0.12 + 0.76 * hash2(i, j, seed + 9) - v;
            let d = dx * dx + dz * dz;
            if d < closest {
                second = closest;
                closest = d;
                colour = hash2(i, j, seed + 10);
            } else {
                second = second.min(d);
            }
        }
    }
    (1.0 - ramp(0.007, 0.086, second - closest), colour)
}

fn height(x: f32, z: f32, seed: u32) -> f32 {
    let r = rut(x, z, seed);
    let bank = if r > 0.0 {
        ramp(0.48, 1.01, r)
    } else {
        ramp(0.65, 1.10, -r)
    };
    let lip = ramp(0.81, 1.0, r.abs()) * (1.0 - ramp(1.05, 1.43, r.abs()));
    let (seam, plate) = plates(x, z, seed);
    let grain = noise(x * 41.0, z * 40.0, seed + 11);
    let bedding = noise(x * 45.0, z * 5.0, seed + 15);
    let drain = 0.132 + 0.024 * noise(x * 5.0, z * 4.0, seed + 12);
    LEVEL - drain * (1.0 - bank)
        + 0.019 * noise(x * 5.0, z * 4.5, seed + 13)
        + 0.034 * lip * (0.72 + 0.28 * noise(x * 19.0, z * 26.0, seed + 14))
        + bank * (0.010 * (plate - 0.5) + 0.008 * grain - 0.007 * seam)
        + (1.0 - bank) * 0.007 * bedding
}

fn vertex(mesh: &mut Mesh, p: [f32; 3], n: [f32; 3]) -> u32 {
    let index = mesh.vertices.len() as u32;
    mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
    index
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn normal(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-10);
    n.map(|v| v / len)
}

fn face(mesh: &mut Mesh, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
    let n = normal(sub(b, a), sub(c, a));
    let i = vertex(mesh, a, n);
    vertex(mesh, b, n);
    vertex(mesh, c, n);
    mesh.indices.extend([i, i + 1, i + 2]);
}

type Meshes = [Mesh; PALETTE.len()];

struct Grid {
    nx: usize,
    nz: usize,
    points: Vec<[f32; 3]>,
}

impl Grid {
    fn new(density: f32, seed: u32) -> Self {
        let nx = (128.0 * density) as usize;
        let nz = (172.0 * density) as usize;
        let mut points = Vec::with_capacity((nx + 1) * (nz + 1));
        for j in 0..=nz {
            let z = (2.0 * j as f32 / nz as f32 - 1.0) * HALF_LENGTH;
            for i in 0..=nx {
                let x = (2.0 * i as f32 / nx as f32 - 1.0) * HALF_WIDTH;
                let dx = x.signum()
                    * (0.022 * noise(x * 9.0, z * 40.0, seed + 16) - 0.023)
                    * ramp(HALF_WIDTH - 0.075, HALF_WIDTH, x.abs());
                let dz = z.signum()
                    * (0.026 * noise(x * 41.0, z * 9.0, seed + 17) - 0.026)
                    * ramp(HALF_LENGTH - 0.085, HALF_LENGTH, z.abs());
                let y = height(x + dx, z + dz, seed);
                points.push([x + dx, y, z + dz]);
            }
        }
        Self { nx, nz, points }
    }

    fn point(&self, x: usize, z: usize) -> [f32; 3] {
        self.points[z * (self.nx + 1) + x]
    }

    fn normal(&self, x: usize, z: usize) -> [f32; 3] {
        let dx = sub(
            self.point((x + 1).min(self.nx), z),
            self.point(x.saturating_sub(1), z),
        );
        let dz = sub(
            self.point(x, (z + 1).min(self.nz)),
            self.point(x, z.saturating_sub(1)),
        );
        normal(dz, dx)
    }

    /// Evaluate the exact triangles for pen strokes and stones. Their
    /// attachment area stops short of the perturbed cut edges.
    fn y(&self, x: f32, z: f32) -> f32 {
        let gx = (x / HALF_WIDTH + 1.0) * 0.5 * self.nx as f32;
        let gz = (z / HALF_LENGTH + 1.0) * 0.5 * self.nz as f32;
        let (i, j) = (gx as usize, gz as usize);
        let (u, v) = (gx.fract(), gz.fract());
        let b = self.point(i, j + 1)[1];
        let c = self.point(i + 1, j)[1];
        if u + v < 1.0 {
            self.point(i, j)[1] * (1.0 - u - v) + b * v + c * u
        } else {
            self.point(i + 1, j + 1)[1] * (u + v - 1.0) + b * (1.0 - u) + c * (1.0 - v)
        }
    }

    fn crown(&self, meshes: &mut Meshes, seed: u32) {
        for j in 0..self.nz {
            for i in 0..self.nx {
                let corners = [(i, j), (i, j + 1), (i + 1, j), (i + 1, j + 1)];
                let [a, _, _, d] = corners.map(|(x, z)| self.point(x, z));
                let (x, z) = ((a[0] + d[0]) * 0.5, (a[2] + d[2]) * 0.5);
                let r = rut(x, z, seed).abs();
                let (seam, plate) = plates(x, z, seed);
                let wash = value2(x * 7.0, z * 6.0, seed + 18);
                let tone = if r < 0.69 {
                    BED + usize::from(wash > 0.48)
                } else if seam > 0.92 && wash < 0.59 {
                    CUT + 2
                } else {
                    let lip = ramp(0.84, 1.04, r) * (1.0 - ramp(1.11, 1.31, r));
                    CRUST
                        + ((0.67 * wash + 0.33 * plate + 0.38 * lip) * 4.5).clamp(0.0, 4.0) as usize
                };
                let mesh = &mut meshes[tone];
                let indices =
                    corners.map(|(x, z)| vertex(mesh, self.point(x, z), self.normal(x, z)));
                let [a, b, c, d] = indices;
                mesh.indices.extend([a, b, c, c, b, d]);
            }
        }
    }

    fn cut(&self, meshes: &mut Meshes, seed: u32) {
        let rim: Vec<_> = (0..self.nz)
            .map(|j| self.point(0, j))
            .chain((0..self.nx).map(|i| self.point(i, self.nz)))
            .chain((1..=self.nz).rev().map(|j| self.point(self.nx, j)))
            .chain((1..=self.nx).rev().map(|i| self.point(i, 0)))
            .collect();
        let section = |i: usize, p: [f32; 3]| {
            let inset = 0.012 + 0.039 * value2(i as f32 * 0.36, 0.2, seed + 20);
            let tuck = |k: f32, y: f32| [p[0] * (1.0 - k), y, p[2] * (1.0 - k)];
            [
                p,
                tuck(inset * 0.15, p[1] * 0.76),
                tuck(inset * (0.2 + hash2(i as i32, 3, seed + 21)), p[1] * 0.31),
                tuck(inset * 0.55, 0.001),
            ]
        };
        for (i, &p) in rim.iter().enumerate() {
            let next = (i + 1) % rim.len();
            let (a, b) = (section(i, p), section(next, rim[next]));
            for level in 0..3 {
                let tone = CUT + (hash2((i / 2) as i32, level as i32, seed + 23) * 3.0) as usize;
                face(&mut meshes[tone], b[level], a[level], a[level + 1]);
                face(&mut meshes[tone], b[level], a[level + 1], b[level + 1]);
            }
            face(&mut meshes[CUT], a[3], [0.0, 0.001, 0.0], b[3]);
        }
    }
}

fn pebble(meshes: &mut Meshes, center: [f32; 3], radius: f32, id: i32, seed: u32) {
    let [x, y, z] = center;
    let rand = |channel| hash2(id, channel, seed + 35);
    let rise = radius * (0.37 + 0.48 * rand(4));
    let skew = 0.62 + 0.58 * rand(6);
    let turn = rand(7) * std::f32::consts::TAU;
    let ring = |scale: f32, dy: f32, offset: f32| -> [[f32; 3]; 6] {
        std::array::from_fn(|i| {
            let a = turn + i as f32 * std::f32::consts::TAU / 6.0 + offset;
            let r = scale * radius * (0.68 + 0.59 * rand(8 + i as i32));
            [
                x + a.cos() * r + offset * radius,
                y + dy * (0.75 + 0.45 * rand(20 + i as i32)),
                z + a.sin() * r * skew,
            ]
        })
    };
    let bottom = ring(0.79, -rise * 0.83, -0.05);
    let edge = ring(1.0, rise * 0.23, 0.0);
    let cap = ring(0.59, rise, 0.11);
    for i in 0..6 {
        let j = (i + 1) % 6;
        let side = &mut meshes[PEBBLE + usize::from(rand(30 + i as i32) > 0.62)];
        face(side, bottom[i], edge[i], edge[j]);
        face(side, bottom[i], edge[j], bottom[j]);
        face(side, edge[i], cap[i], cap[j]);
        face(side, edge[i], cap[j], edge[j]);
        face(&mut meshes[PEBBLE], bottom[i], bottom[j], [x, y - rise, z]);
    }
    let top = &mut meshes[PEBBLE + 1 + usize::from(rand(3) > 0.54)];
    for i in 1..5 {
        face(top, cap[0], cap[i + 1], cap[i]);
    }
}

fn details(grid: &Grid, meshes: &mut Meshes, seed: u32, density: f32) {
    for i in 0..(930.0 * density) as i32 {
        let rand = |c| hash2(i, c, seed + 24);
        let near_cut = rand(0) < 0.25;
        let x = if near_cut {
            (-1.0f32).powi(i & 1) * (0.92 + 0.16 * rand(1))
        } else {
            (2.0 * rand(1) - 1.0) * 1.07
        };
        let z = (2.0 * rand(2) - 1.0) * (HALF_LENGTH - 0.12);
        let r = rut(x, z, seed).abs();
        let size = rand(3);
        if r < 0.65 && size > 0.22 {
            continue;
        }
        let radius = 0.007
            + 0.042 * size.powi(3)
            + if near_cut {
                0.065 * rand(4).powi(8)
            } else {
                0.0
            };
        pebble(meshes, [x, grid.y(x, z), z], radius, i, seed);
    }
    for i in 0..(3000.0 * density) as i32 {
        let rand = |c| hash2(i, c, seed + 25);
        let x = (2.0 * rand(0) - 1.0) * 0.98;
        let z = (2.0 * rand(1) - 1.0) * (HALF_LENGTH - 0.22);
        let r = rut(x, z, seed).abs();
        let wash = value2(x * 9.0, z * 6.0, seed + 26);
        if rand(2) > 0.28 + 0.60 * wash {
            continue;
        }
        let along_rut = r < 1.04;
        let length = 0.009 + rand(3).powi(2) * if along_rut { 0.060 } else { 0.034 };
        let tilt = if along_rut { 0.14 } else { -0.67 } + 0.39 * (rand(4) - 0.5);
        let width = 0.0007 + 0.0025 * rand(5).powi(2);
        let along = [tilt * length, length];
        let p = |x, z| [x, grid.y(x, z) + 0.0013, z];
        // Split each stroke at its widest point so it tapers and conforms to
        // the road instead of floating above the breaks in the crust.
        let a = p(x - along[0] * 0.5, z - along[1] * 0.5);
        let b = p(x + width, z);
        let c = p(x + along[0] * 0.5, z + along[1] * 0.5);
        let d = p(x - width, z);
        let tone = INK
            + if r > 0.81 && r < 1.14 && rand(6) > 0.42 {
                2
            } else {
                usize::from(rand(6) > 0.54)
            };
        face(&mut meshes[tone], a, d, b);
        face(&mut meshes[tone], d, c, b);
    }
}

fn paint(tone: usize, seed: u32) -> Surface {
    let colour = PALETTE[tone].map(srgb_to_linear);
    let plated = tone < BED || (CUT..PEBBLE).contains(&tone);
    // Same ground recipe as the catalogue's road. The sample has physical
    // ruts and doesn't need the recipe's UV furrows laid over them.
    let mut surface = presets::ASPHALT_CRACKED
        .set_colour(0, colour)
        .set_colour(1, colour)
        .set_colour(2, colour)
        .extras(if plated { 4 } else { 0 })
        .number(0, 0.93)
        .number(2, if tone < INK { 0.22 } else { 0.0 })
        .number(5, 0.0)
        .number(7, (9.0 - 1.0) / 49.0)
        .seed(seed)
        .scale(1.0);
    surface.roughness = 0.93;
    surface
}

/// The Gothic road paint for a game mesh, with the ground recipe's two
/// UV furrows for meshes that don't cut the tracks into their geometry.
pub fn surface(seed: u32) -> Surface {
    paint(CRUST + 2, seed)
        .extras(12)
        .number(8, (3.0 - 1.0) / 49.0)
}

/// The built sample, with lower LODs derived from the same soil profile.
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    let seed = seed % (u32::MAX - 64);
    let density = density.clamp(0.35, 1.0);
    let grid = Grid::new(density, seed);
    let mut meshes: Meshes = Default::default();
    grid.crown(&mut meshes, seed);
    grid.cut(&mut meshes, seed);
    details(&grid, &mut meshes, seed, density);
    meshes
        .into_iter()
        .enumerate()
        .filter(|(_, m)| !m.indices.is_empty())
        .map(|(i, m)| Part::surfaced(m, paint(i, seed)))
        .collect()
}
