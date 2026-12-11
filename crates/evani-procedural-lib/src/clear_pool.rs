// evani-block mod: feature = "material-water-clear-pool"
// evani-block material: material-water-clear-pool 21700
// evani-block seed: clear_pool::SEED
// evani-block heap: clear_pool::piece(seed)
//! A shallow pool sample with a slate bed, an irregular wet margin and a
//! continuous refracting surface. The same parts feed the studio and stats.

use std::f32::consts::{PI, TAU};

use evani_core::rng::Pcg32;
use evani_procedural::Part;
use evani_procedural::noise::{smoothstep, value2};
use evani_procedural::surface::{Surface, srgb_to_linear};
use evani_render::mesh::Mesh;

type Point = [f32; 3];

pub const SEED: u32 = 217;
const WATER: f32 = 0.103;
const WIDTH: f32 = 1.52;
const LENGTH: f32 = 1.04;
const SEGMENTS: usize = 144;

const GRAVEL: usize = 0;
const BANK: usize = 3;
const SLATE: usize = 6;
const SHADE: usize = 10;
const INK: usize = 12;
const SCRATCH: usize = 13;
const LEAF: usize = 14;
const RIB: usize = 17;

const PALETTE: [[u8; 3]; 18] = [
    [42, 49, 55], [47, 55, 62], [56, 64, 71],
    [48, 47, 43], [62, 60, 53], [78, 75, 65],
    [87, 97, 105], [101, 109, 119], [113, 120, 131], [132, 133, 142],
    [32, 36, 42], [49, 54, 61], [43, 46, 53], [155, 156, 163],
    [54, 61, 58], [92, 102, 98], [142, 152, 153], [163, 170, 170],
];

fn point(angle: f32, radius: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let shore = 1.0 + 0.077 * (3.0 * angle + 0.4).sin()
        + 0.061 * (5.0 * angle - 0.8).cos()
        + 0.036 * (8.0 * angle + 1.1).sin()
        + 0.016 * (13.0 * angle - 0.6).cos();
    [WIDTH * c * shore * radius, LENGTH * s * shore * radius]
}

fn at([x, z]: [f32; 2], y: f32) -> Point {
    [x, y, z]
}

fn base_height(radius: f32, xz: [f32; 2], seed: u32) -> f32 {
    let curve = 0.015 + 0.077 * smoothstep(0.42, 1.0, radius);
    curve + 0.009 * (value2(xz[0] * 8.0, xz[1] * 8.0, seed) - 0.5)
}

fn bank_height(angle: f32, radius: f32, seed: u32) -> f32 {
    let rise = smoothstep(1.0, 1.035, radius);
    let fall = smoothstep(1.01, 1.173, radius);
    let [x, z] = point(angle, radius);
    let broken = value2(x * 13.0, z * 13.0, seed);
    (base_height(1.0, point(angle, 1.0), seed) + rise * (0.010 + broken * 0.033)) * (1.0 - fall)
        + (0.006 + broken * 0.019) * fall * (1.0 - smoothstep(1.124, 1.173, radius))
}

fn triangle(mesh: &mut Mesh, a: Point, b: Point, c: Point) {
    let u: Point = std::array::from_fn(|k| b[k] - a[k]);
    let v: Point = std::array::from_fn(|k| c[k] - a[k]);
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let mag = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if mag <= 1e-10 {
        return;
    }
    let i = mesh.vertices.len() as u32;
    let [nx, ny, nz] = n.map(|v| v / mag);
    mesh.vertices.extend([a, b, c].map(|[x, y, z]| [x, y, z, nx, ny, nz]));
    mesh.indices.extend([i, i + 1, i + 2]);
}

fn quad(mesh: &mut Mesh, a: Point, b: Point, c: Point, d: Point) {
    triangle(mesh, a, b, c);
    triangle(mesh, a, c, d);
}

fn basin(meshes: &mut [Mesh], seed: u32) {
    let centre = [0.0, base_height(0.0, [0.0; 2], seed), 0.0];
    let bed = |a, r| {
        let xz = point(a, r);
        at(xz, base_height(r, xz, seed))
    };
    let edge = |a: f32, r: f32| {
        let spread = smoothstep(1.0, 1.173, r);
        let broken = 0.010 * (a * 23.0).sin() + 0.014 * (a * 9.0 + 1.3).cos();
        at(point(a, r + spread * broken), bank_height(a, r, seed))
    };
    for i in 0..SEGMENTS {
        let a = TAU * i as f32 / SEGMENTS as f32;
        let b = TAU * (i + 1) as f32 / SEGMENTS as f32;
        triangle(&mut meshes[GRAVEL], centre, bed(b, 0.32), bed(a, 0.32));
        for [r0, r1] in [[0.32, 0.57], [0.57, 0.77], [0.77, 0.91], [0.91, 1.0]] {
            let [x, z] = point(a, r1);
            let tone = (value2(x * 21.0, z * 21.0, seed + 2) * 3.0) as usize;
            quad(&mut meshes[GRAVEL + tone.min(2)], bed(a, r0), bed(b, r0), bed(b, r1), bed(a, r1));
        }
        for [r0, r1] in [[1.0, 1.024], [1.024, 1.054], [1.054, 1.088], [1.088, 1.126], [1.126, 1.173]] {
            let [x, z] = point(a, r1);
            let tone = (value2(x * 18.0, z * 18.0, seed + 7) * 3.0) as usize;
            quad(&mut meshes[BANK + tone.min(2)], edge(a, r0), edge(b, r0), edge(b, r1), edge(a, r1));
        }
    }
}

/// Per-stone outlines and split facets give the dark joints and chisel marks
/// their own silhouettes even when the studio's outline pass is disabled.
fn stone(meshes: &mut [Mesh], rng: &mut Pcg32, centre: Point, size: [f32; 3], crown: bool, wet: bool) {
    let count = if crown { 12 } else { 7 };
    let heading = rng.range_f32(-0.75, 0.75);
    let (sin, cos) = heading.sin_cos();
    let [rx, h, rz] = size;
    let [x, y, z] = centre;
    let top = [x - 0.09 * rx, y + h * 0.95, z + 0.11 * rz];
    let (mut base, mut mid, mut cap) = ([centre; 12], [centre; 12], [centre; 12]);
    for (k, ((b, m), c)) in base.iter_mut().zip(mid.iter_mut()).zip(cap.iter_mut()).enumerate().take(count) {
        let a = TAU * k as f32 / count as f32 + rng.range_f32(-0.12, 0.12);
        let outline = rng.range_f32(0.79, 1.16);
        let dx = a.cos() * rx * outline;
        let dz = a.sin() * rz * outline;
        let dxz = [dx * cos - dz * sin, dx * sin + dz * cos];
        let bevel = rng.range_f32(0.67, 0.94);
        let shoulder = rng.range_f32(0.68, 0.94);
        *b = [x + 0.80 * dxz[0], y - h * 0.24, z + 0.80 * dxz[1]];
        *m = [x + dxz[0], y + h * rng.range_f32(0.25, 0.43), z + dxz[1]];
        *c = [x + dxz[0] * bevel - 0.09 * rx, y + h * shoulder, z + dxz[1] * bevel + 0.11 * rz];
    }
    let rings = [base, mid, cap];
    let bright = SLATE + rng.below(if wet { 3 } else { 4 }) as usize;
    for k in 0..count {
        let j = (k + 1) % count;
        quad(&mut meshes[SHADE + rng.below(2) as usize], rings[0][k], rings[1][k], rings[1][j], rings[0][j]);
        quad(&mut meshes[bright.saturating_sub(usize::from(rng.chance(0.52)))], rings[1][k], rings[2][k], rings[2][j], rings[1][j]);
        triangle(&mut meshes[bright], top, rings[2][j], rings[2][k]);
    }
    if crown {
        slate_grain(meshes, top, &rings[2][..count], [sin, cos], [rx, rz], bright, wet);
    }
}

// Grain follows the stone's long axis. Keep the strokes inside each facet
// so the ink sits on the slope, including on the largest submerged slabs.
fn slate_grain(
    meshes: &mut [Mesh],
    top: Point,
    cap: &[Point],
    [sin, cos]: [f32; 2],
    [rx, rz]: [f32; 2],
    bright: usize,
    wet: bool,
) {
    let mut rng = Pcg32::seeded(u64::from(top[0].to_bits() ^ top[2].to_bits().rotate_left(11)));
    for k in 0..cap.len() {
        let a = cap[(k + 1) % cap.len()];
        let b = cap[k];
        let [ax, az] = [a[0] - top[0], a[2] - top[2]];
        let [bx, bz] = [b[0] - top[0], b[2] - top[2]];
        let det = ax * bz - az * bx;
        if det.abs() < 1e-8 {
            continue;
        }
        let project = |x, z| [(x * bz - z * bx) / det, (ax * z - az * x) / det];
        let along = project(cos, sin);
        let across = project(-sin, cos);
        let spot = |[u, v]: [f32; 2]| {
            std::array::from_fn(|i| top[i] * (1.0 - u - v) + a[i] * u + b[i] * v
                + if i == 1 { 0.00065 } else { 0.0 })
        };
        let marks = if wet { 10 } else { 16 };
        for _ in 0..marks {
            let t = rng.range_f32(0.24, 0.94);
            let s = rng.range_f32(0.08, 0.92);
            let start = [t * s, t * (1.0 - s)];
            let length = rx * rng.range_f32(0.065, 0.34);
            let width = rz * rng.range_f32(0.009, 0.038);
            let chord = |l, w| std::array::from_fn(|i| start[i] + along[i] * length * l + across[i] * width * w);
            let corners = [chord(-0.5, 0.0), chord(0.5, 0.4), chord(0.32, 1.0), chord(-0.38, 0.8)];
            if corners.iter().any(|&[u, v]| u < 0.004 || v < 0.004 || u + v > 0.996) {
                continue;
            }
            let tone = if !wet && rng.chance(0.12) { SCRATCH }
                else if rng.chance(0.18) { INK }
                else { bright.saturating_sub(1 + rng.below(2) as usize).max(SLATE) };
            let [a, b, c, d] = corners.map(spot);
            quad(&mut meshes[tone], d, c, b, a);
        }
    }
}

fn pebbles(meshes: &mut [Mesh], seed: u32, rng: &mut Pcg32) {
    let mut stones = Vec::<([f32; 2], f32)>::new();
    for i in 0..2_180 {
        let large = i < 104;
        let fine = i >= 1_780;
        let a = rng.range_f32(0.0, TAU);
        let r = rng.range_f32(0.015, if large { 0.88 } else { 0.991 }).sqrt();
        let p = point(a, r);
        let y = base_height(r, p, seed);
        let rx = if large { rng.range_f32(0.070, 0.196) }
            else if fine { rng.range_f32(0.007, 0.021) }
            else { rng.range_f32(0.015, 0.052) };
        let h = (rx * rng.range_f32(0.22, 0.59)).min((WATER - y - 0.003).max(0.003));
        if stones.iter().any(|&(q, other)| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.68 * (rx + other)) {
            continue;
        }
        let rz = rx * rng.range_f32(0.51, 0.88);
        stone(meshes, rng, at(p, y), [rx, h, rz], large, true);
        stones.push((p, rx));
    }

    // The sample's perimeter breaks into groups, with the largest slabs
    // punctuating only a few points along the shore.
    for (a, r, w, h) in [
        (0.23, 1.04, 0.17, 0.13), (0.86, 1.04, 0.19, 0.16), (1.20, 1.06, 0.115, 0.076),
        (2.24, 1.043, 0.23, 0.17), (2.69, 1.06, 0.12, 0.085), (3.41, 1.047, 0.17, 0.135),
        (4.05, 1.035, 0.22, 0.15), (4.51, 1.08, 0.127, 0.1), (5.20, 1.046, 0.18, 0.12), (5.89, 1.047, 0.125, 0.09),
    ] {
        let p = point(a, r);
        stone(meshes, rng, at(p, bank_height(a, r, seed) - 0.02), [w, h, w * 0.69], true, false);
    }
    for i in 0..890 {
        let a = rng.range_f32(0.0, TAU);
        let r = rng.range_f32(1.009, 1.166);
        let p = point(a, r);
        let w = if i < 540 { rng.range_f32(0.015, 0.068) } else { rng.range_f32(0.007, 0.022) };
        let h = w * rng.range_f32(0.22, 0.61);
        let rz = w * rng.range_f32(0.6, 0.94);
        stone(meshes, rng, at(p, bank_height(a, r, seed) - 0.004), [w, h, rz], false, false);
    }
}

fn rushes(meshes: &mut [Mesh], seed: u32, rng: &mut Pcg32) {
    for (a, height) in [(0.01, 0.19), (0.59, 0.22), (1.09, 0.25), (2.12, 0.17), (2.84, 0.26), (3.69, 0.37), (4.03, 0.31), (4.34, 0.44), (4.82, 0.19), (5.44, 0.26), (6.0, 0.17)] {
        let p = point(a, 1.05);
        let y = bank_height(a, 1.05, seed);
        for i in 0..13 {
            let d = a + TAU * i as f32 / 13.0 + rng.range_f32(-0.22, 0.22);
            let (s, c) = d.sin_cos();
            let broad = i < 4;
            let reach = height * rng.range_f32(0.20, 0.88) * if broad { 0.70 } else { 1.0 };
            let h = height * rng.range_f32(0.32, 1.0) * if broad { 0.61 } else { 1.0 };
            let width = rng.range_f32(0.007, if broad { 0.042 } else { 0.016 });
            let leaf = |t: f32, side: f32| {
                let spread = 0.012 + reach * t.powf(1.7);
                let lobes = if broad { 1.0 + 0.38 * (TAU * 2.0 * t).cos() } else { 1.0 };
                let half = width * (0.38 + 0.95 * (t * PI).sin()) * (1.0 - t).sqrt() * lobes;
                let w = side * half;
                [p[0] + spread * c - w * s, y + h * (1.47 * t - 0.55 * t * t) + (1.0 - side.abs()) * half * 0.3, p[1] + spread * s + w * c]
            };
            let segments = if broad { 9 } else { 6 };
            for k in 0..segments {
                let t = k as f32 / segments as f32;
                let u = (k + 1) as f32 / segments as f32;
                let left = [leaf(t, -1.0), leaf(u, -1.0), leaf(u, 0.0), leaf(t, 0.0)];
                let right = [leaf(t, 0.0), leaf(u, 0.0), leaf(u, 1.0), leaf(t, 1.0)];
                for (points, tone) in [(left, LEAF + 1 + i % 2), (right, LEAF + i % 2)] {
                    let [v, w, x, z] = points;
                    quad(&mut meshes[tone], v, w, x, z);
                    quad(&mut meshes[tone], z, x, w, v);
                }
                let rib = |v, s| {
                    let [x, y, z] = leaf(v, s);
                    [x, y + 0.0008, z]
                };
                quad(&mut meshes[RIB], rib(t, -0.07), rib(u, -0.07), rib(u, 0.07), rib(t, 0.07));
            }
        }
    }
}

pub(crate) fn finish() -> Surface {
    Surface::hex("18070000c6dce9000000000000000000000000000000000000000000000000", 0.12, 0.0).scale(1.0).see_through()
}

fn water() -> Part {
    let mut mesh = Mesh::default();
    let mut uv = Vec::new();
    mesh.vertices.push([0.0, WATER, 0.0, 0.0, 1.0, 0.0]);
    uv.push([0.0, 0.0]);
    for r in [0.32, 0.68, 0.91, 0.975, 1.002] {
        for i in 0..SEGMENTS {
            let [x, z] = point(TAU * i as f32 / SEGMENTS as f32, r);
            mesh.vertices.push([x, WATER, z, 0.0, 1.0, 0.0]);
            uv.push([x, z]);
        }
    }
    for i in 0..SEGMENTS {
        let j = (i + 1) % SEGMENTS;
        let (a, b) = (1 + i as u32, 1 + j as u32);
        mesh.indices.extend([0, b, a]);
        for k in 0..4 {
            let n = SEGMENTS as u32;
            let (a, b) = (a + k * n, b + k * n);
            mesh.indices.extend([a, b, b + n, a, b + n, a + n]);
        }
    }
    Part::surfaced_uv(mesh, finish(), uv)
}

/// The complete pool sample, centred at ground level in metres.
pub fn piece(seed: u32) -> Vec<Part> {
    let mut meshes: [Mesh; PALETTE.len()] = std::array::from_fn(|_| Mesh::default());
    let mut rng = Pcg32::seeded(seed.into());
    basin(&mut meshes, seed);
    pebbles(&mut meshes, seed, &mut rng);
    rushes(&mut meshes, seed, &mut rng);
    let matte = Surface::hex("", 0.86, 0.0);
    let mut parts: Vec<_> = meshes.into_iter().zip(PALETTE)
        .filter(|(mesh, _)| !mesh.indices.is_empty())
        .map(|(mesh, rgb)| Part::surfaced(mesh, matte.set_colour(0, rgb.map(srgb_to_linear))))
        .collect();
    parts.push(water());
    parts
}
