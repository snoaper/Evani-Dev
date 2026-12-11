//! Stepped graphite-grey loam and fractured slate for the Gothic scar.

use evani_procedural::Part;
use evani_procedural::geo::{self, MeshBuilder};
use evani_procedural::noise::{self, smoothstep};
use evani_procedural::shapes as sh;
use evani_procedural::surface::{self, Surface, presets};

pub const STYLE: &str = "WK16";
const SEED: u32 = 0x5ca7_0235;
const HALF: f32 = 1.5;
const CELLS: u32 = 86;
const PALETTE: [[f32; 3]; 7] = [
    [0.008, 0.008, 0.013], // ink and recessed joints
    [0.019, 0.020, 0.032], // shaded underside
    [0.040, 0.042, 0.058], // graphite sides
    [0.064, 0.067, 0.084], // lit sides
    [0.105, 0.107, 0.129], // weathered shoulders
    [0.159, 0.164, 0.191], // fresh slate caps
    [0.231, 0.234, 0.263], // small highlights
];
type Point = [f32; 3];
type PaintBins = [MeshBuilder; PALETTE.len()];

struct Shelf {
    x: f32,
    front: f32,
    width: f32,
    depth: f32,
    roof: f32,
    angle: f32,
    blocks: u32,
    courses: u32,
}

// Broad raised ground on the left, broken cross-beds on the right, and
// two overlapping rear shelves that support the grass-covered crest.
const SHELVES: [Shelf; 9] = [
    Shelf { x: -1.02, front: 1.18, width: 0.88, depth: 0.35, roof: 0.49, angle: -0.19, blocks: 4, courses: 2 },
    Shelf { x: -1.03, front: 0.59, width: 0.86, depth: 0.47, roof: 0.77, angle: 0.07, blocks: 4, courses: 3 },
    Shelf { x: -0.91, front: -0.35, width: 1.11, depth: 0.54, roof: 1.32, angle: 0.20, blocks: 4, courses: 3 },
    Shelf { x: -0.78, front: -1.00, width: 1.39, depth: 0.46, roof: 1.57, angle: 0.14, blocks: 5, courses: 3 },
    Shelf { x: 0.66, front: -1.15, width: 1.60, depth: 0.36, roof: 1.73, angle: 0.09, blocks: 6, courses: 3 },
    Shelf { x: 0.82, front: -0.58, width: 1.12, depth: 0.43, roof: 1.18, angle: -0.25, blocks: 5, courses: 3 },
    Shelf { x: 0.83, front: 0.11, width: 1.10, depth: 0.33, roof: 0.80, angle: -0.30, blocks: 5, courses: 3 },
    Shelf { x: 1.02, front: 0.91, width: 0.72, depth: 0.31, roof: 0.45, angle: -0.13, blocks: 4, courses: 2 },
    Shelf { x: -0.26, front: 0.30, width: 0.49, depth: 0.22, roof: 0.57, angle: -0.22, blocks: 3, courses: 2 },
];

fn sample(key: u32, lane: u32, lo: f32, hi: f32) -> f32 {
    sh::range(evani_procedural::seed::shifted(SEED), key, lane, lo, hi)
}

fn flow(x: f32, z: f32) -> f32 {
    x + 0.19 * (1.43 * z).sin() + 0.11 * z + 0.045
}

fn base_height(x: f32, z: f32) -> f32 {
    let up = ((HALF - z) / (2.0 * HALF)).clamp(0.0, 1.0);
    let across = (x + HALF) / (2.0 * HALF);
    let fall = (1.23 + 0.25 * across) * smoothstep(0.0, 1.0, up.powf(1.48));
    let s = flow(x, z);
    let gutter = (-(s / 0.55).powi(2)).exp();
    let rills = noise::value2(s * 17.0, z * 1.6, evani_procedural::seed::shifted(SEED)).abs();
    0.25 + fall - (0.18 * gutter + 0.045 * rills) * smoothstep(0.02, 0.55, up)
        + 0.039 * noise::fbm(x * 5.2, z * 4.1, evani_procedural::seed::shifted(SEED) ^ 27, 4, 2.0, 0.52)
}

pub fn height(x: f32, z: f32) -> f32 {
    let base = base_height(x, z);
    let mut surface = base;
    for shelf in &SHELVES {
        let u = (x - shelf.x) / shelf.width;
        if u.abs() > 0.59 {
            continue;
        }
        let back = shelf.front + u * shelf.angle - z;
        let cover = (1.0 - smoothstep(0.43, 0.59, u.abs()))
            * smoothstep(0.055, 0.19, back)
            * (1.0 - smoothstep(shelf.depth + 0.06, shelf.depth + 0.33, back));
        surface = surface.max(base + cover * (shelf.roof - 0.04 - base));
    }
    surface
}

fn ground(x: f32, z: f32) -> Point {
    [x, height(x, z), z]
}

fn coord(i: u32) -> f32 {
    -HALF + (2.0 * HALF) * i as f32 / CELLS as f32
}

fn terrain() -> geo::Mesh {
    let mut mesh = MeshBuilder::new();
    for z in 0..=CELLS {
        for x in 0..=CELLS {
            mesh.vertex(ground(coord(x), coord(z)), [0.0, 1.0, 0.0]);
        }
    }
    let row = CELLS + 1;
    for z in 0..CELLS {
        for x in 0..CELLS {
            let a = z * row + x;
            mesh.quad(a, a + row, a + row + 1, a + 1);
        }
    }
    geo::smooth_normals(&mut mesh.mesh);
    mesh.finish()
}

fn normal([a, b, c]: [Point; 3]) -> Point {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    geo::normalize([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}

fn triangle(mesh: &mut MeshBuilder, points: [Point; 3]) {
    let n = normal(points);
    let [a, b, c] = points.map(|p| mesh.vertex(p, n));
    mesh.tri(a, b, c);
}

/// Keep ink hatches inside their host triangle and slightly above its face.
fn facet(bins: &mut PaintBins, points: [Point; 3], tone: usize, key: u32, marks: u32) {
    triangle(&mut bins[tone], points);
    let n = normal(points);
    let [a, b, c] = points;
    let point = |u: f32, v: f32| std::array::from_fn(|i| {
        a[i] * (1.0 - u - v) + b[i] * u + c[i] * v + n[i] * 0.0014
    });
    for i in 0..marks {
        let k = key.wrapping_mul(31).wrapping_add(i);
        let u = sample(k, 19, 0.06, 0.43);
        let v = sample(k, 20, 0.06, 0.78 - u);
        let length = sample(k, 21, 0.49, 0.97) * (0.95 - u - v);
        let w = sample(k, 22, 0.009, 0.032);
        let ink = if i % 6 == 0 { (tone + 1).min(6) } else { tone.saturating_sub(2) };
        triangle(&mut bins[ink], [point(u, v), point(u + w, v), point(u + length * 0.31, v + length * 0.65)]);
    }
}

struct Plate {
    x: f32,
    z: f32,
    width: f32,
    depth: f32,
    floor: f32,
    roof: f32,
    yaw: f32,
}

fn slate(bins: &mut PaintBins, p: Plate, key: u32, cap: usize, marks: u32) {
    let x = p.width * 0.5;
    let z = p.depth * 0.5;
    let [c0, c1, c2, c3] = std::array::from_fn(|i| sample(key, 40 + i as u32, 0.16, 0.51));
    let outline = [
        [-x + x * c0, z], [x - x * c1, z], [x, z - z * c1], [x, -z + z * c2],
        [x - x * c2, -z], [-x + x * c3, -z], [-x, -z + z * c3], [-x, z - z * c0],
    ];
    let (sin, cos) = p.yaw.sin_cos();
    let place = |lx: f32, lz: f32, y: f32| [p.x + lx * cos + lz * sin, y, p.z - lx * sin + lz * cos];
    let rim: [[f32; 2]; 8] = std::array::from_fn(|i| {
        let [lx, lz] = outline[i];
        let drift = (lz / z) * x * sample(key, 44, -0.31, 0.31);
        [lx + drift + x * sample(key, 52 + i as u32, -0.12, 0.12),
         lz + z * sample(key, 60 + i as u32, -0.14, 0.14)]
    });
    let dip = sample(key, 45, -0.13, 0.15);
    let shear = x * sample(key, 46, -0.46, 0.46);
    let roof = rim.map(|[lx, lz]| place(lx, lz, p.roof + lx * dip - lz * 0.079));
    let base = rim.map(|[lx, lz]| place(lx * 0.80 + shear, lz * 0.86, (p.floor + lx * dip * 0.70).max(0.0)));
    let center = place(0.0, 0.0, p.roof);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let shade = if i % 2 == 0 { cap.saturating_sub(2) } else { cap.saturating_sub(3) };
        let seed = key + i as u32 * 73;
        facet(bins, [base[i], base[j], roof[j]], shade, seed, marks);
        facet(bins, [base[i], roof[j], roof[i]], shade, seed + 29, marks);
        facet(bins, [center, roof[i], roof[j]], cap, seed + 47, marks / 2);
    }
}

fn shelves(bins: &mut PaintBins) {
    for (i, shelf) in SHELVES.iter().enumerate() {
        for row in 0..shelf.courses {
            let course = row as f32 / (shelf.courses - 1) as f32;
            let step = shelf.width / shelf.blocks as f32;
            let row_key = i as u32 * 701 + row * 111;
            let joint = |slot: u32| {
                let edge = (slot as f32 - shelf.blocks as f32 * 0.5) * step;
                let jitter = if slot == 0 || slot == shelf.blocks { 0.0 } else { sample(row_key + slot, 13, -0.21, 0.21) * step };
                edge + jitter
            };
            for block in 0..shelf.blocks {
                let key = row_key + block;
                let l = joint(block);
                let r = joint(block + 1);
                let u = (l + r) * 0.5;
                let x = shelf.x + u;
                let front = shelf.front + (u / shelf.width) * shelf.angle;
                let base = (base_height(x, front + 0.06) - 0.07).min(shelf.roof - 0.26);
                let layer = (shelf.roof - base) / shelf.courses as f32;
                let floor = base + layer * row as f32 + 0.008;
                let roof = floor + layer - 0.022 + sample(key, 16, -0.027, 0.021);
                let depth = shelf.depth * (0.82 + 0.18 * course);
                let setback = 0.055 * (1.0 - course) + sample(key, 14, -0.027, 0.034);
                let yaw = -shelf.angle / shelf.width + sample(key, 15, -0.11, 0.11);
                let width = r - l - sample(key, 17, 0.010, 0.031);
                let cap = if row + 1 == shelf.courses { 5 } else { 3 };
                slate(bins, Plate { x, z: front - depth * 0.5 - setback, width, depth, floor, roof, yaw }, key, cap, 7);
            }
        }
    }
}

fn edge_point(edge: usize, t: f32) -> [f32; 2] {
    match edge {
        0 => [t, HALF],
        1 => [HALF, -t],
        2 => [-t, -HALF],
        _ => [-HALF, t],
    }
}

/// Fit individual courses against a dark cut surface so gaps read as joints.
fn walls(bins: &mut PaintBins) {
    for edge in 0..4 {
        let yaw = edge as f32 * std::f32::consts::FRAC_PI_2;
        let (sin, cos) = yaw.sin_cos();
        let core = |t: f32| {
            let [x, z] = edge_point(edge, t);
            (x - 0.029 * sin, z - 0.029 * cos)
        };
        for i in 0..CELLS {
            let (ax, az) = core(coord(i));
            let (bx, bz) = core(coord(i + 1));
            let a = [ax, 0.0, az];
            let b = [bx, 0.0, bz];
            let c = ground(bx, bz);
            let d = ground(ax, az);
            triangle(&mut bins[1], [a, b, c]);
            triangle(&mut bins[1], [a, c, d]);
        }
        for row in 0..10 {
            let step = if edge == 0 { 0.242 } else { 0.188 };
            let mut cursor = if row % 2 == 0 { -HALF } else { -HALF - 0.13 };
            for i in 0..16 {
                let key = 8192 + edge as u32 * 2901 + row * 101 + i;
                let end = cursor + sample(key, 2, 0.19, 0.47);
                let l = cursor.max(-HALF);
                let r = end.min(HALF);
                cursor = end;
                if r - l > 0.043 {
                    let [x0, z0] = edge_point(edge, l + 0.02);
                    let [x1, z1] = edge_point(edge, r - 0.02);
                    let t = (l + r) * 0.5;
                    let [x, z] = edge_point(edge, t);
                    let seam = 0.057 * t + 0.029 * (t * 6.9 + edge as f32).sin();
                    let floor = if row == 0 { 0.0 } else { (row as f32 * step + seam).max(0.0) };
                    let limit = height(x0, z0).min(height(x1, z1));
                    let roof = ((row + 1) as f32 * step + seam + sample(key, 3, -0.016, 0.012)).min(limit + 0.021);
                    if roof - floor > 0.046 {
                        let depth = sample(key, 4, 0.083, 0.14);
                        let inset = depth * 0.34 + sample(key, 5, 0.003, 0.024);
                        let cap = if roof + 0.06 >= limit { 5 } else { 4 };
                        slate(bins, Plate {
                            x: x - inset * sin, z: z - inset * cos, width: r - l - 0.018,
                            depth, floor: floor + 0.006, roof, yaw: yaw + sample(key, 6, -0.10, 0.10),
                        }, key, cap, 4);
                    }
                }
                if r >= HALF { break }
            }
        }
    }
}

fn grit(bins: &mut PaintBins) {
    for i in 0..1930 {
        let shelf = &SHELVES[i as usize % SHELVES.len()];
        let (x, z) = if i % 4 == 0 {
            (sample(i, 0, -1.45, 1.45), sample(i, 1, -1.42, 1.43))
        } else {
            (shelf.x + sample(i, 2, -0.61, 0.61) * shelf.width, shelf.front + sample(i, 3, 0.016, 0.42))
        };
        let edge = HALF - x.abs().max(z.abs());
        if edge < 0.012 {
            continue;
        }
        let w = (0.009 + 0.054 * sample(i, 4, 0.0, 1.0).powi(5)).min(edge);
        let radius = w * sample(i, 5, 0.64, 0.96);
        let angle = sample(i, 6, -1.2, 1.5);
        let h = height(x, z);
        let peak = [x - 0.13 * w, h + w * sample(i, 7, 0.47, 0.88), z - 0.19 * w];
        let rim: [Point; 5] = std::array::from_fn(|j| {
            let a = angle - j as f32 * std::f32::consts::TAU / 5.0;
            let r = sample(i, j as u32 + 8, 0.73, 1.0);
            [x + a.cos() * w * r, h - w * 0.23, z + a.sin() * radius * r]
        });
        for j in 0..5 {
            let shade = if j < 2 { 5 } else { 2 + j % 3 };
            triangle(&mut bins[shade], [peak, rim[j], rim[(j + 1) % 5]]);
        }
    }
}

fn runoff_marks(bins: &mut PaintBins) {
    for i in 0..4400 {
        let x = sample(i, 20, -1.47, 1.47);
        let z = sample(i, 21, -1.47, 1.36);
        let f = flow(x, z);
        let groove = noise::value2(f * 18.0, z * 1.9, evani_procedural::seed::shifted(SEED)).abs();
        if sample(i, 22, 0.0, 1.0) > 0.24 + 0.69 * groove {
            continue;
        }
        let len = sample(i, 23, 0.014, 0.125);
        let w = sample(i, 24, 0.0015, 0.0060);
        let drift = -len * (0.11 + 0.27 * (z * 1.43).cos()) + sample(i, 25, -0.012, 0.012);
        let p = |x, z| [x, height(x, z) + 0.0025, z];
        let tone = if i % 10 == 0 { 6 } else if i % 3 == 0 { 2 } else { 4 };
        triangle(&mut bins[tone], [p(x - w, z), p(x + drift, z + len), p(x + w, z)]);
    }
}

fn blade_face(mesh: &mut MeshBuilder, [a, b, c]: [Point; 3]) {
    triangle(mesh, [a, b, c]);
    triangle(mesh, [c, b, a]);
}

fn verge(bins: &mut PaintBins) {
    for i in 0..244 {
        let crest = i < 158;
        let side = if i % 4 == 0 { 1.0 } else { -1.0 };
        let x = if crest { sample(i, 31, -1.47, 1.47) } else { side * sample(i, 31, 1.18, 1.48) };
        let z = if crest { sample(i, 30, -1.48, -1.15) } else { sample(i, 30, -1.24, 1.29) };
        if !crest && noise::value2(z * 3.2, x, evani_procedural::seed::shifted(SEED) + 82) < 0.11 {
            continue;
        }
        let count = sample(i, 32, 8.0, 19.0) as u32;
        for j in 0..count {
            let key = i * 19 + j;
            let x = x + sample(key, 33, -0.039, 0.039);
            let z = z + sample(key, 34, -0.030, 0.030);
            let y = height(x, z) + if crest { 0.012 } else { 0.001 };
            let h = sample(key, 35, 0.031, 0.137);
            let w = sample(key, 36, 0.0011, 0.0037);
            let sway = sample(key, 37, -0.070, 0.079);
            let lean = h * 0.74 + 0.024;
            let (sin, cos) = sample(key, 38, -1.35, 1.35).sin_cos();
            let a = [x - w * cos, y, z - w * sin];
            let b = [x + w * cos, y, z + w * sin];
            let mid = [x + sway * 0.40, y + h * 0.65, z + lean * 0.37];
            let c = [mid[0] + w * cos * 0.65, mid[1], mid[2] + w * sin * 0.65];
            let d = [mid[0] - w * cos * 0.65, mid[1], mid[2] - w * sin * 0.65];
            let tip = [x + sway, y + h * 0.89, z + lean];
            blade_face(&mut bins[1], [a, b, c]);
            blade_face(&mut bins[2], [a, c, d]);
            let tone = if key % 6 == 0 { 2 } else if key % 3 == 0 { 5 } else { 4 };
            blade_face(&mut bins[tone], [d, c, tip]);
        }
    }
}

fn paint(rgb: [f32; 3]) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .extras(0)
        .set_colour(0, rgb)
        .set_colour(1, rgb)
        .set_colour(2, rgb)
}

/// Both the scene and the native counter use this default High-tier assembly.
pub fn lay() -> Vec<Part> {
    let earth = crate::soil::gothic::ground().extras(0).number(6, 0.52);
    let mut parts = vec![Part::surfaced(terrain(), earth.tint([0.123, 0.122, 0.139]))];
    let mut bins = std::array::from_fn(|_| MeshBuilder::new());
    shelves(&mut bins);
    walls(&mut bins);
    grit(&mut bins);
    runoff_marks(&mut bins);
    verge(&mut bins);
    parts.extend(bins.into_iter().zip(PALETTE).map(|(mesh, rgb)| Part::surfaced(mesh.finish(), paint(rgb))));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terraces_have_broad_caps_and_dark_recesses() {
        let mut bins = std::array::from_fn(|_| MeshBuilder::new());
        shelves(&mut bins);
        assert!(bins[5].mesh.triangles() > 250);
        assert!(bins[0].mesh.triangles() > 250);
        assert!(height(-0.96, -0.62) > height(0.0, -0.62) + 0.29);
        assert!(lay().iter().map(|p| p.mesh.triangles()).sum::<u32>() <= 100_000);
    }
}
