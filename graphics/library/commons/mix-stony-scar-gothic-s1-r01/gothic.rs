//! The Gothic scar assembles the folded slate and loam on a rilled bank.

use evani_procedural::geo::{self, MeshBuilder};
use evani_procedural::noise::{self, smoothstep};
use evani_procedural::shapes as sh;
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Value, Values};

pub const STYLE: &str = "WK16";
const SEED: u32 = 0x5ca7_0235;
const HALF: f32 = 1.5;
const CELLS: u32 = 92;
const INK: [f32; 3] = [0.020, 0.021, 0.029];
const STROKES_PER_INK_PART: usize = 550;

fn sample(i: u32, lane: u32, lo: f32, hi: f32) -> f32 {
    sh::range(SEED, i, lane, lo, hi)
}

fn run(x: f32, z: f32) -> f32 {
    x + 0.21 * (1.3 * z).sin() + 0.13 * z
}

pub fn height(x: f32, z: f32) -> f32 {
    let up = ((HALF - z) / (2.0 * HALF)).clamp(0.0, 1.0);
    let across = (x + HALF) / (2.0 * HALF);
    let shoulder = 1.36 + 0.16 * across + 0.064 * (across * 5.2).sin();
    let ramp = smoothstep(0.02, 0.99, up.powf(1.46));
    let r = run(x, z);
    let channel = (-((r + 0.04) / 0.57).powi(2)).exp();
    let rill = noise::value2(r * 16.0, z * 1.7, SEED).abs();
    let ragged = noise::fbm(x * 4.0, z * 5.0, SEED ^ 27, 4, 2.0, 0.53);
    let wash = 0.75 * smoothstep(0.04, 0.35, up) + 0.25;
    0.24 + shoulder * ramp - (0.23 * channel + 0.056 * rill) * wash + 0.066 * ragged
}

fn ground(x: f32, z: f32) -> [f32; 3] {
    [x, height(x, z), z]
}

fn coord(i: u32) -> f32 {
    -HALF + (2.0 * HALF) * i as f32 / CELLS as f32
}

fn top() -> MeshBuilder {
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
    mesh
}

fn triangle(mesh: &mut MeshBuilder, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = geo::normalize([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]);
    let a = mesh.vertex(a, n);
    let b = mesh.vertex(b, n);
    let c = mesh.vertex(c, n);
    mesh.tri(a, b, c);
}

/// Keep the cut faces straight overall, with small fractured plates at the edge.
fn walls(bins: &mut [MeshBuilder; 4]) {
    for edge in 0..4 {
        let seam = |p: f32, y: f32| {
            ((p + HALF) + y * 0.60 + 0.043 * noise::value2(p * 4.0, y * 7.0, SEED + edge)) * 6.2
                + 0.5
        };
        let point = |t: u32, row: u32| {
            let p = coord(t);
            let [x, z] = match edge {
                0 => [p, HALF],
                1 => [HALF, -p],
                2 => [-p, -HALF],
                _ => [-HALF, p],
            };
            let h = height(x, z);
            let y = h * row as f32 / 10.0;
            let inset = if t == 0 || t == CELLS || row == 0 || row == 10 {
                0.0
            } else {
                let f = seam(p, y).fract();
                let joint = f.min(1.0 - f);
                -0.039 * (1.0 - smoothstep(0.0, 0.26, joint))
                    + 0.011 * noise::value2(p * 13.0, y * 11.0, SEED + edge)
            };
            let dx = if edge % 2 == 1 { inset * x.signum() } else { 0.0 };
            let dz = if edge % 2 == 0 { inset * z.signum() } else { 0.0 };
            [x + dx, y, z + dz]
        };
        for t in 0..CELLS {
            for row in 0..10 {
                let [a, b, c, d] = [point(t, row), point(t + 1, row), point(t + 1, row + 1), point(t, row + 1)];
                let f = seam((coord(t) + coord(t + 1)) * 0.5, (a[1] + b[1] + c[1] + d[1]) * 0.25);
                let frac = f.fract();
                let tone = if frac.min(1.0 - frac) < 0.096 {
                    0
                } else {
                    1 + (sample(f.floor() as u32 + edge * 99, 18, 0.0, 2.999) as usize)
                };
                triangle(&mut bins[tone], a, b, c);
                triangle(&mut bins[tone], a, c, d);
            }
        }
    }
}

/// A studio-sized rock has much finer linework than a ledge embedded in
/// this patch needs. Preserve whole strokes and drop their unused vertices.
fn thin_ink(mesh: &geo::Mesh) -> geo::Mesh {
    let strokes = mesh.indices.len() / 6;
    let stride = strokes.div_ceil(STROKES_PER_INK_PART).max(1);
    let mut ink = MeshBuilder::new();
    for q in mesh.indices.chunks_exact(6).step_by(stride) {
        let mut v = [0; 4];
        for (dst, src) in v.iter_mut().zip([q[0], q[1], q[2], q[5]]) {
            let [x, y, z, nx, ny, nz] = mesh.vertices[src as usize];
            *dst = ink.vertex([x, y, z], [nx, ny, nz]);
        }
        ink.quad(v[0], v[1], v[2], v[3]);
    }
    ink.finish()
}

/// Individual slate pieces share a cleavage direction. Larger pieces emerge
/// from the shoulders and broken cross-beds. Chips thin out down their aprons.
const LEDGES: [[f32; 7]; 13] = [
    [-0.91, -1.00, 0.73, 0.53, 0.44, -0.26, 0.24],
    [-1.22, -0.51, 0.48, 0.36, 0.36, -0.34, 0.26],
    [-1.13, 0.22, 0.59, 0.38, 0.48, -0.34, 0.28],
    [-0.59, -0.81, 0.40, 0.46, 0.37, -0.26, 0.20],
    [-0.97, 1.03, 0.40, 0.28, 0.31, -0.41, 0.16],
    [0.59, -1.02, 0.60, 0.38, 0.44, -0.25, 0.24],
    [1.01, -0.66, 0.46, 0.38, 0.33, -0.39, 0.18],
    [0.55, -0.24, 0.65, 0.39, 0.38, -0.42, 0.21],
    [1.03, 0.09, 0.42, 0.31, 0.42, -0.15, 0.21],
    [0.86, 0.83, 0.43, 0.30, 0.29, -0.28, 0.10],
    [1.17, 1.11, 0.30, 0.25, 0.22, -0.37, 0.12],
    [-0.37, 1.21, 0.32, 0.26, 0.25, 0.45, 0.13],
    [-0.35, -0.32, 0.27, 0.24, 0.28, -0.36, 0.18],
];

fn bedrock(parts: &mut Vec<Part>) {
    let registry = crate::registry();
    let Some(asset) = registry.get(super::ROCKS) else { return };
    for (i, [x, z, width, deep, high, yaw, sink]) in LEDGES.into_iter().enumerate() {
        let mut values = Values::defaults(asset.params()).with_density(0.18);
        values.set("count", Value::F32(1.0));
        values.set("size", Value::F32(0.4));
        values.set("wear", Value::F32(sample(i as u32, 11, 0.65, 1.4)));
        values.set("roughness", Value::F32(sample(i as u32, 12, 0.28, 0.63)));
        let Output::Parts(mut pieces) = asset.generate(&values, u64::from(SEED) + i as u64 * 433, STYLE) else { continue };
        let (lo, hi) = pieces.iter().map(|p| geo::bounds(&p.mesh)).fold(
            ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]),
            |(lo, hi), (a, b)| (std::array::from_fn(|k| lo[k].min(a[k])), std::array::from_fn(|k| hi[k].max(b[k]))),
        );
        for part in &mut pieces {
            let size = [width, high * 0.78, deep * 1.25];
            let scale = std::array::from_fn(|k| size[k] / (hi[k] - lo[k]));
            let offset = [-(lo[0] + hi[0]) * scale[0] * 0.5, -lo[1] * scale[1], -(lo[2] + hi[2]) * scale[2] * 0.5];
            geo::transform(&mut part.mesh, scale, offset);
            sh::rotate(&mut part.mesh, [0.0, 1.0, 0.0], yaw);
            sh::rotate(&mut part.mesh, [1.0, 0.0, 0.0], -0.11);
            geo::transform(&mut part.mesh, [1.0; 3], [x, height(x, z) - sink * 0.72, z]);
            if let Some(paint) = part.surface {
                let tint = paint.base_rgb().map(|channel| channel * 0.64);
                part.surface = Some(paint.scale(width * 0.38).tint(tint));
            } else {
                let [r, g, b, _] = part.color;
                part.mesh = thin_ink(&part.mesh);
                part.surface = Some(paint([r, g, b]));
            }
        }
        parts.extend(pieces);
    }
}

fn debris(bins: &mut [MeshBuilder; 4]) {
    for i in 0..2300 {
        let [lx, lz, width, ..] = LEDGES[i as usize % LEDGES.len()];
        let (x, z) = if i % 3 == 0 {
            (sample(i, 0, -1.47, 1.47), sample(i, 1, -1.47, 1.47))
        } else {
            (lx + sample(i, 2, -width, width), lz + sample(i, 3, 0.10, 0.69))
        };
        let edge = HALF - x.abs().max(z.abs());
        if edge < 0.012 {
            continue;
        }
        let lane = smoothstep(0.2, 0.64, run(x, z).abs());
        let w = (0.006 + (0.042 + 0.028 * lane) * sample(i, 4, 0.0, 1.0).powi(9)).min(edge);
        let d = w * sample(i, 5, 0.54, 0.94);
        let h = w * sample(i, 6, 0.30, 0.70);
        let mut corners = [
            ground(x - w, z - d * 0.6),
            ground(x - w * 0.38, z + d),
            ground(x + w * 0.74, z + d * 0.65),
            ground(x + w * 0.64, z - d),
        ];
        for p in &mut corners {
            p[1] -= w * 0.10;
        }
        let a = [x - w * 0.21, height(x, z) + h, z + d * 0.06];
        let b = [x + w * 0.36, height(x, z) + h * 0.74, z - d * 0.23];
        let [p, q, r, s] = corners;
        triangle(&mut bins[2 + (i % 2) as usize], p, q, a);
        triangle(&mut bins[2], a, q, r);
        triangle(&mut bins[3], a, r, b);
        triangle(&mut bins[1], b, r, s);
        triangle(&mut bins[0], p, a, b);
        triangle(&mut bins[1], p, b, s);
    }
}

fn runoff_marks(bins: &mut [MeshBuilder; 4]) {
    for i in 0..3600 {
        let x = sample(i, 20, -1.47, 1.47);
        let z = sample(i, 21, -1.47, 1.37);
        let flow = run(x, z);
        let gutter = noise::value2(flow * 17.0, z * 1.8, SEED).abs();
        if sample(i, 22, 0.0, 1.0) > 0.22 + 0.64 * gutter {
            continue;
        }
        let len = sample(i, 23, 0.020, 0.122);
        let w = sample(i, 24, 0.0011, 0.0047);
        let drift = -len * (0.13 + 0.27 * (z * 1.3).cos()) + sample(i, 25, -0.013, 0.013);
        let p = |x, z| [x, height(x, z) + 0.0030, z];
        let shade = if i % 7 == 0 { 0 } else if i % 3 == 0 { 3 } else { 1 };
        triangle(&mut bins[shade], p(x - w, z), p(x + drift, z + len), p(x + w, z));
    }
}

fn verge(bins: &mut [MeshBuilder; 4]) {
    for i in 0..150 {
        let rear = i < 91;
        let z = if rear { sample(i, 28, -1.49, -1.26) } else { sample(i, 29, -1.42, 1.31) };
        let x = if rear {
            sample(i, 30, -1.47, 1.47)
        } else {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            side * sample(i, 30, 1.30, 1.48)
        };
        if !rear && noise::value2(z * 3.2, x, SEED + 82) < -0.19 {
            continue;
        }
        for j in 0..sample(i, 31, 5.0, 14.0) as u32 {
            let k = i * 19 + j;
            let x = x + sample(k, 32, -0.055, 0.055);
            let z = z + sample(k, 33, -0.034, 0.034);
            let [x, y, z] = ground(x, z);
            let h = sample(k, 34, 0.023, 0.104);
            let w = sample(k, 35, 0.0024, 0.0070);
            let bend = sample(k, 36, -0.088, 0.076);
            let lean = h * 0.90 + 0.032;
            let a = [x - w, y, z];
            let b = [x + w, y, z + w];
            let c = [x + bend * 0.49 + w * 0.42, y + h * 0.75, z + lean * 0.52];
            let d = [x + bend, y + h * 0.88, z + lean];
            triangle(&mut bins[1], a, b, c);
            triangle(&mut bins[1], c, b, a);
            let tone = if k % 3 == 0 { 3 } else { 2 };
            triangle(&mut bins[tone], a, c, d);
            triangle(&mut bins[tone], d, c, a);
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

/// Both the scene and the native counter use this default high-tier assembly.
pub fn lay() -> Vec<Part> {
    let earth = crate::soil::gothic::ground().extras(0).number(6, 0.43);
    let mut parts = vec![Part::surfaced(top().finish(), earth.tint([0.117, 0.116, 0.132]))];
    bedrock(&mut parts);
    let mut walls_mesh = std::array::from_fn(|_| MeshBuilder::new());
    walls(&mut walls_mesh);
    let mut small = std::array::from_fn(|_| MeshBuilder::new());
    debris(&mut small);
    runoff_marks(&mut small);
    verge(&mut small);
    let wall_paints = [[0.019, 0.020, 0.027], [0.046, 0.048, 0.062], [0.062, 0.064, 0.080], [0.076, 0.077, 0.094]];
    let small_paints = [INK, [0.071, 0.074, 0.093], [0.125, 0.130, 0.155], [0.199, 0.200, 0.225]];
    for (mesh, tint) in walls_mesh.into_iter().zip(wall_paints).chain(small.into_iter().zip(small_paints)) {
        parts.push(Part::surfaced(mesh.finish(), paint(tint)));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_rocks_are_present_in_the_scar() {
        let mut ledges = Vec::new();
        bedrock(&mut ledges);
        assert!(ledges.len() >= LEDGES.len());
        assert!(ledges.iter().all(|part| part.mesh.triangles() > 0));
    }
}
