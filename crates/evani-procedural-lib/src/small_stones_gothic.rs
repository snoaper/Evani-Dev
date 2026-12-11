// evani-block mod: feature = "rocks-small-stones"
//! A hand-drawn scatter of split slate, grounded at y = 0. The sloping
//! cleavage steps are part of the stones; the ink follows the broken faces.

use evani_procedural::geo::{self, MeshBuilder};
use evani_procedural::{Output, ParamSpec as P, Part, Values, shapes as sh};

type Point = [f32; 3];

pub const SIZE: f32 = 0.18;
const COLOR: Point = [0.28, 0.30, 0.39];
const PLAIN_COLOR: Point = [0.30, 0.29, 0.27];

pub const PARAMS: [P; 5] = [
    P::num("count", 14.0, 1.0, 80.0).step(1.0).describe("Stones, from the main slabs to the loose chips"),
    P::num("spread", 1.2, 0.1, 10.0).unit("m").describe("Radius they lie in (m)"),
    P::num("size", SIZE, 0.02, 1.0).unit("m").describe("Typical stone size (m)"),
    P::color("color", COLOR).describe("Slate colour"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: use the original plain scatter"),
];

struct Stone {
    at: [f32; 2],
    size: Point,
    yaw: f32,
    rise: f32,
    lean: f32,
}

// The rear splinter and lower companions leave a channel for fine chips
// through the foreground. All coordinates here are in units of SIZE.
const GROUP: [Stone; 7] = [
    Stone { at: [0.17, -0.37], size: [1.53, 1.45, 1.08], yaw: -0.16, rise: 0.48, lean: 0.32 },
    Stone { at: [-1.00, 0.11], size: [1.15, 0.86, 0.89], yaw: -0.48, rise: 0.12, lean: 0.10 },
    Stone { at: [0.93, 0.52], size: [1.20, 0.67, 0.87], yaw: -0.34, rise: -0.24, lean: 0.12 },
    Stone { at: [-0.45, 0.98], size: [1.07, 0.49, 0.65], yaw: 0.46, rise: 0.24, lean: 0.28 },
    Stone { at: [1.34, -0.54], size: [0.62, 0.71, 0.62], yaw: -0.28, rise: 0.27, lean: 0.08 },
    Stone { at: [0.42, 1.21], size: [0.41, 0.29, 0.37], yaw: 0.33, rise: 0.22, lean: 0.11 },
    Stone { at: [0.06, 1.37], size: [0.23, 0.14, 0.21], yaw: -0.31, rise: 0.18, lean: 0.09 },
];

const OUTLINE: [[f32; 2]; 8] = [
    [-0.50, -0.20], [-0.23, -0.50], [0.29, -0.46], [0.52, -0.19],
    [0.46, 0.29], [0.18, 0.50], [-0.34, 0.45], [-0.52, 0.17],
];
const PROFILE: [(f32, f32); 8] = [
    (0.0, 0.66), (0.17, 0.99), (0.40, 0.98), (0.46, 0.97),
    (0.66, 0.92), (0.72, 0.90), (0.89, 0.82), (1.0, 0.60),
];
const CHIP_PROFILE: [usize; 4] = [0, 1, 6, 7];

fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}

fn mul(a: Point, k: f32) -> Point {
    a.map(|v| v * k)
}

fn sub(a: Point, b: Point) -> Point {
    add(a, mul(b, -1.0))
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn triangle(mesh: &mut MeshBuilder, points: [Point; 3], n: Point) {
    let [a, b, c] = points.map(|p| mesh.vertex(p, n));
    mesh.tri(a, b, c);
}

fn ring(stone: &Stone, layer: usize, seed: u32) -> [Point; 8] {
    let (h, radius) = PROFILE[layer];
    let (sin, cos) = stone.yaw.sin_cos();
    std::array::from_fn(|i| {
        let id = i as u32;
        let [x, z] = OUTLINE[i];
        let swell = sh::range(seed, id, 11, 0.80, 1.19);
        let seam = (layer / 2) as u32;
        let fracture = sh::range(seed, id, 31 + seam, -0.24, 0.24);
        let cleft = sh::range(seed, id, 21 + seam, -0.12, 0.10);
        // A cleavage lip breaks away on part of the perimeter. The lip
        // fades along the neighbouring corners instead of circling the stone.
        let chip_centre = (sh::rnd(seed, seam, 40) * 8.0) as usize;
        let corner_gap = i.abs_diff(chip_centre);
        let chip = match corner_gap.min(8 - corner_gap) {
            0 => 0.19,
            1 => 0.10,
            2 => 0.035,
            _ => 0.0,
        };
        let lip = match layer {
            2 | 4 => chip * 0.35,
            3 | 5 => -chip,
            _ => 0.0,
        };
        let r = radius * swell + cleft * h + lip;
        let dx = stone.size[0] * (x * r + stone.lean * (h - 0.26) + fracture * h * 0.25);
        let dz = stone.size[2] * (z * r - 0.13 * h);
        let high_chip = if layer == 7 { sh::range(seed, id, 19, -0.085, 0.03) } else { 0.0 };
        let y = stone.size[1] * (h + h * (stone.rise * x - 0.24 * z) + fracture * h * (1.0 - h) + high_chip);
        [stone.at[0] + dx * cos + dz * sin, y, stone.at[1] - dx * sin + dz * cos]
    })
}

const INK: usize = 0;
const LIGHT_INK: usize = 1;
const FIRST_TONE: usize = 2;
const EDGE: usize = 7;
const TONES: [f32; 5] = [0.16, 0.29, 0.58, 0.94, 1.49];

#[derive(Default)]
struct Drawing {
    meshes: [MeshBuilder; 8],
}

impl Drawing {
    fn face(&mut self, pts: [Point; 3], id: u32, seed: u32, detail: f32, ledge: bool) {
        let [a, b, c] = pts;
        let (ab, ac) = (sub(b, a), sub(c, a));
        let raw = cross(ab, ac);
        let area = dot(raw, raw).sqrt() * 0.5;
        if area < 1e-8 {
            return;
        }
        let n = geo::normalize(raw);
        let light = dot(n, [-0.57, 0.72, 0.39]) + sh::range(seed, id, 2, -0.10, 0.10);
        let tone = if light < -0.10 { 0 } else if light < 0.21 { 1 } else if light < 0.50 { 2 } else if light < 0.76 { 3 } else { 4 };
        triangle(&mut self.meshes[FIRST_TONE + tone], pts, n);

        if detail <= 0.0 || n[1] < -0.70 {
            return;
        }
        // Project the same cleavage direction into each exposed face. Use
        // barycentric coordinates to keep the nib inside the actual facet.
        let grain = [0.47, 0.76, -0.37];
        let along = geo::normalize(sub(grain, mul(n, dot(grain, n))));
        let across = cross(n, along);
        let denom = area * 2.0;
        let delta_b = dot(cross(along, ac), n) / denom;
        let delta_c = dot(cross(ab, along), n) / denom;
        let weights = [-delta_b - delta_c, delta_b, delta_c];
        let count = (area * detail * if tone < 3 { 710.0 } else { 620.0 }).round() as u32;
        let lift = mul(n, 0.00055);
        for i in 0..count.min(270) {
            let key = id.wrapping_mul(307).wrapping_add(i);
            let u = sh::rnd(seed, key, 3).sqrt();
            let v = sh::rnd(seed, key, 4);
            let at = [1.0 - u, u * (1.0 - v), u * v];
            let reach = if i % 8 == 0 { 0.004 } else { sh::range(seed, key, 5, 0.016, 0.076) };
            let (mut before, mut after) = (reach, reach * 0.82);
            for (p, d) in at.into_iter().zip(weights) {
                if d > 0.0 {
                    before = before.min(p / d * 0.84);
                } else if d < 0.0 {
                    after = after.min(-p / d * 0.84);
                }
            }
            if before + after < 0.005 {
                continue;
            }
            let middle = add(add(a, add(mul(ab, at[1]), mul(ac, at[2]))), lift);
            let width = sh::range(seed, key, 6, 0.0009, 0.0033).min(at.into_iter().fold(1.0f32, f32::min) * area.sqrt() * 0.5);
            let highlight_every = if ledge { 4 } else { 11 };
            let ink = if tone >= 3 && i % highlight_every == 1 { EDGE } else if i % 5 == 0 { INK } else { LIGHT_INK };
            let tip_a = sub(middle, mul(along, before));
            let tip_b = add(middle, mul(along, after));
            let side_a = sub(middle, mul(across, width));
            let side_b = add(middle, mul(across, width * 0.68));
            triangle(&mut self.meshes[ink], [tip_a, side_a, tip_b], n);
            triangle(&mut self.meshes[ink], [tip_a, tip_b, side_b], n);
        }
    }

    fn stone(&mut self, st: &Stone, seed: u32, detail: f32) {
        let layers = if st.size[1] < 0.35 { &CHIP_PROFILE[..] } else { &[0, 1, 2, 3, 4, 5, 6, 7] };
        let rings: Vec<_> = layers.iter().map(|&j| ring(st, j, seed)).collect();
        for (j, pair) in rings.windows(2).enumerate() {
            for i in 0..8 {
                let k = (i + 1) % 8;
                let [a, b, c, d] = [pair[0][i], pair[1][i], pair[1][k], pair[0][k]];
                let id = (j * 16 + i * 2) as u32;
                let ledge = matches!(j, 2 | 4 | 6);
                self.face([a, b, c], id, seed, detail, ledge);
                self.face([a, c, d], id + 1, seed, detail, ledge);
            }
        }
        let top = &rings[rings.len() - 1];
        let crown = mul(top.iter().copied().fold([0.0; 3], add), 0.125);
        let crown = add(crown, [0.025 * st.size[0], 0.055 * st.size[1], -0.04 * st.size[2]]);
        for i in 0..8 {
            self.face([crown, top[(i + 1) % 8], top[i]], 130 + i as u32, seed, detail, true);
        }
        for i in 1..7 {
            self.face([rings[0][0], rings[0][i], rings[0][i + 1]], 145 + i as u32, seed, 0.0, false);
        }
    }
}

fn plain(v: &Values, seed: u32) -> Output {
    let count = v.f("count").round().max(1.0) as u32;
    let mut mesh = geo::Mesh::default();
    for (i, p) in sh::scatter_disc(count, v.f("spread"), seed).into_iter().enumerate() {
        let i = i as u32;
        let k = v.f("size") * sh::range(seed, i, 9, 0.6, 1.4);
        let rock = sh::rock([k, k * 0.6, k * 0.85], seed.wrapping_add(i * 17), 0.5, true);
        geo::merge(&mut mesh, &sh::place(&rock, 1.0, sh::rnd(seed, i, 3) * sh::TAU, 0.0, [p[0], 0.0, p[1]]));
    }
    Output::Parts(vec![Part::new(mesh, if v.color("color") == COLOR { PLAIN_COLOR } else { v.color("color") }).material("stone")])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(v, seed);
    }
    let count = v.f("count").round().clamp(1.0, 80.0) as usize;
    let detail = v.density().clamp(0.25, 1.0);
    let spread = v.f("spread") / 1.2;
    let size = v.f("size");
    let mut drawing = Drawing::default();
    for (i, st) in GROUP.iter().take(count).enumerate() {
        let at = st.at.map(|v| v * spread);
        drawing.stone(&Stone { at, ..*st }, seed.wrapping_add(i as u32 * 731 + 1), detail);
    }
    for i in 0..count.saturating_sub(GROUP.len()) as u32 * 4 {
        let a = sh::range(seed, i, 21, 0.0, sh::TAU);
        let radius = sh::range(seed, i, 22, 0.88, 1.78);
        let k = sh::range(seed, i, 23, 0.028, if i % 4 == 0 { 0.14 } else { 0.087 });
        let chip = Stone {
            at: [spread * radius * a.cos(), spread * (0.27 + radius * 0.73 * a.sin())],
            size: [k, k * sh::range(seed, i, 24, 0.30, 0.62), k * sh::range(seed, i, 25, 0.52, 0.98)],
            yaw: a * 1.8,
            rise: 0.28,
            lean: 0.15,
        };
        drawing.stone(&chip, seed.wrapping_add(i * 431 + 9001), 0.0);
    }
    let color = v.color("color");
    let colors = [
        [0.012, 0.014, 0.021], [0.041, 0.047, 0.064],
        mul(color, TONES[0]), mul(color, TONES[1]), mul(color, TONES[2]), mul(color, TONES[3]), mul(color, TONES[4]),
        [0.49, 0.53, 0.66],
    ];
    let parts = drawing.meshes.into_iter().zip(colors).filter_map(|(builder, tint)| {
        let mut mesh = builder.finish();
        if mesh.indices.is_empty() {
            return None;
        }
        geo::transform(&mut mesh, [size; 3], [0.0; 3]);
        Some(Part::new(mesh, tint).material("stone"))
    }).collect();
    Output::Parts(parts)
}
