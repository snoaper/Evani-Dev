//! An upright pine bark fragment with torn, overlapping scales in ink-grey tones.

use super::{Out, Rng, Sub, paint, presets};
use evani_procedural::{Part, noise::value2, surface::Surface};

pub const SEED: u32 = 229;

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

fn noise(x: f32, y: f32, seed: u32) -> f32 {
    value2(x, y, seed) * 2.0 - 1.0
}

/// Coordinates follow the trunk's arc and lean. Front and back share one
/// broken perimeter, so the laminations continue all the way around the slab.
fn slab(x: f32, y: f32, depth: f32, seed: u32) -> [f32; 3] {
    let rim = (2.0 * x).abs().powi(6);
    let fray = noise(x * 39.0, y * 44.0, seed);
    let px = x * (0.91 + 0.14 * y)
        + 0.21 * (y - 0.5)
        + rim * (0.027 * noise(x * 9.0, y * 11.0, seed) + 0.013 * fray);
    let base = 0.023 + 0.017 * noise(x * 19.0, 5.0, seed);
    let crown = 0.99 + 0.16 * x + 0.045 * noise(x * 8.0, 3.0, seed) + 0.015 * fray;
    let py = base + (crown - base) * y;
    let pz = 0.017 - 0.30 * x * x
        + 0.040 * y
        + 0.020 * noise(x * 9.0, y * 3.0, seed)
        + 0.009 * noise(x * 60.0, y * 15.0, seed);
    [1.06 * px, py, pz + depth]
}

fn shell(seed: u32, parts: &mut [Out]) {
    const ACROSS: usize = 48;
    const ALONG: usize = 56;
    let mut skins = [Sub::default(), Sub::default()];
    panel(&mut skins[0], 0.0, Z, seed, ACROSS, ALONG);
    panel(&mut skins[1], -0.084, Z.map(|n| -n), seed, ACROSS, ALONG);
    parts[0].add(&skins[0]);
    parts[1].add(&skins[1]);

    // Each exposed ply has its own recessed root and broken outer lip.
    let mut rim = Sub::default();
    for (origin, step, count, normal) in [
        (
            [-0.5, 0.0],
            [1.0 / ACROSS as f32, 0.0],
            ACROSS,
            Y.map(|n| -n),
        ),
        ([-0.5, 1.0], [1.0 / ACROSS as f32, 0.0], ACROSS, Y),
        ([-0.5, 0.0], [0.0, 1.0 / ALONG as f32], ALONG, X.map(|n| -n)),
        ([0.5, 0.0], [0.0, 1.0 / ALONG as f32], ALONG, X),
    ] {
        for ply in 0..5 {
            let start = rim.p.len() as u32;
            for i in 0..=count {
                let i = i as f32;
                let [x, y] = [origin[0] + step[0] * i, origin[1] + step[1] * i];
                for (offset, bevel) in [(0.0, -0.0025), (0.52, 0.0025), (1.0, -0.0025)] {
                    let t = (ply as f32 + offset) / 5.0;
                    let mut p = slab(x, y, -0.084 * t, seed);
                    let edge = (i.min(count as f32 - i) * 0.5).min(1.0);
                    let depth_edge = (t.min(1.0 - t) * 10.0).min(1.0);
                    for k in 0..2 {
                        p[k] += normal[k]
                            * edge
                            * depth_edge
                            * (bevel + noise(x * 53.0, y * 26.0 + t, seed) * 0.003);
                    }
                    rim.v(p, [t * 0.084, i / count as f32]);
                }
            }
            for i in 0..count as u32 {
                let a = start + i * 3;
                rim.quad(a, a + 3, a + 4, a + 1, normal);
                rim.quad(a + 1, a + 4, a + 5, a + 2, normal);
            }
        }
    }
    parts[2].add(&rim);
}

fn panel(mesh: &mut Sub, depth: f32, normal: [f32; 3], seed: u32, cols: usize, rows: usize) {
    for j in 0..=rows {
        for i in 0..=cols {
            let (x, y) = (i as f32 / cols as f32 - 0.5, j as f32 / rows as f32);
            mesh.v(slab(x, y, depth, seed), [x, y]);
        }
    }
    let stride = cols as u32 + 1;
    for j in 0..rows as u32 {
        for i in 0..cols as u32 {
            let a = j * stride + i;
            mesh.quad(a, a + 1, a + stride + 1, a + stride, normal);
        }
    }
}

#[derive(Clone, Copy)]
struct Scale {
    left: f32,
    right: f32,
    root: f32,
    tip: f32,
    skew: f32,
    lift: f32,
    seed: u32,
}

impl Scale {
    fn point(self, u: f32, v: f32, layer: f32, seed: u32) -> ([f32; 3], [f32; 2]) {
        let edge = (2.0 * u - 1.0).abs().powi(4);
        let taper = 0.97 - 0.21 * (2.0 * v - 1.0).powi(6) - 0.09 * layer;
        let width = self.right - self.left;
        let x = (self.left + self.right) * 0.5
            + width * (u - 0.5) * taper
            + self.skew * (v - 0.5)
            + 0.016 * noise(3.2 * v, self.left * 13.0, self.seed)
            + edge * 0.011 * noise(u * 7.0, v * 20.0, self.seed);
        let ends = (2.0 * v - 1.0).abs().powi(6);
        let length = self.root - self.tip;
        let tear = noise(u * 13.0, v + layer, self.seed);
        let y = self.root - length * (v * (1.0 - 0.15 * layer) + 0.036 * layer)
            + ends * (0.027 * noise(u * 4.0, v, self.seed) + 0.011 * tear);
        let grain =
            u + 0.063 * noise(u * 4.0, v * 2.0, self.seed) + 0.044 * (v * 5.0 + u * 3.0).sin();
        let ridges = 0.0028 * noise(grain * 17.0, v * 4.0, self.seed)
            + 0.0021 * noise(grain * 46.0, v * 9.0, self.seed);
        let depth = 0.004
            + layer * 0.014
            + v.powf(1.8) * (self.lift + layer * 0.013)
            + 0.017 * (1.0 - (2.0 * u - 1.0).powi(2)) * (0.67 + 0.33 * v)
            + ridges
            + 0.004 * ends * tear;
        (slab(x, y, depth, seed), [width * grain, y])
    }

    fn draw(self, layer: f32, seed: u32, parts: &mut [Out], tone: usize) {
        const COLS: u32 = 16;
        const ROWS: u32 = 12;
        let mut face = Sub::default();
        let mut skirt = Sub::default();
        for j in 0..=ROWS {
            for i in 0..=COLS {
                let (p, uv) =
                    self.point(i as f32 / COLS as f32, j as f32 / ROWS as f32, layer, seed);
                face.v(p, uv);
            }
        }
        let stride = COLS + 1;
        for j in 0..ROWS {
            for i in 0..COLS {
                let a = j * stride + i;
                face.quad(a, a + 1, a + stride + 1, a + stride, Z);
            }
        }
        for (start, step, n, normal) in [
            (0, 1, COLS, Y),
            (ROWS * stride, 1, COLS, Y.map(|v| -v)),
            (0, stride, ROWS, X.map(|v| -v)),
            (COLS, stride, ROWS, X),
        ] {
            let first = skirt.p.len() as u32;
            for i in 0..=n {
                let k = (start + i * step) as usize;
                let p = face.p[k];
                let uv = face.uv[k];
                skirt.v(p, uv);
                skirt.v(
                    [p[0], p[1], p[2] - 0.005 - 0.003 * layer],
                    [uv[0], uv[1] + 0.009],
                );
            }
            for i in 0..n {
                let a = first + i * 2;
                skirt.quad(a, a + 2, a + 3, a + 1, normal);
            }
        }
        parts[3].add(&skirt);
        parts[tone].add(&face);
    }
}

fn slate(seed: u32, a: [u8; 3], b: [u8; 3], c: [u8; 3], variant: u8) -> Surface {
    paint(presets::BARK_PINE.seed(seed).variant(variant), a, b, c)
        .number(0, 0.97)
        .number(1, 0.35)
        .number(2, 0.60)
        .number(3, 0.04)
        .number(4, 0.97)
        .number(5, 0.0)
        .number(6, 0.0)
        .number(7, 0.64)
        .scale(0.10)
}

/// Pine bark paint for Gothic trunks and the exposed ridges of the swatch.
pub fn surface(seed: u32) -> Surface {
    slate(seed, [125, 125, 131], [62, 61, 69], [149, 150, 161], 1)
}

/// Cut fragment at the origin with its lower edge on the studio floor.
pub fn piece(seed: u32) -> Vec<Part> {
    let mut parts: [Out; 7] = std::array::from_fn(|_| Out::new());
    shell(seed, &mut parts);
    let mut rng = Rng(seed);
    let seams = [-0.52, -0.39, -0.215, -0.078, 0.056, 0.204, 0.348, 0.51];
    for (col, edges) in seams.windows(2).enumerate() {
        let mut tip = rng.range(-0.15, -0.017);
        while tip < 0.89 {
            let span = rng.range(0.15, 0.245);
            let root = (tip + span + 0.072_f32).min(1.019_f32);
            let plate = Scale {
                left: edges[0] + rng.range(-0.02, 0.02),
                right: edges[1] + rng.range(-0.02, 0.028),
                root,
                tip: tip.max(-0.012),
                skew: rng.range(0.014, 0.067),
                lift: rng.range(0.022, 0.055),
                seed: seed.wrapping_add((col * 109) as u32).wrapping_add(rng.0),
            };
            let shade = (rng.unit() * 3.0) as usize;
            plate.draw(0.0, seed, &mut parts, 4 + shade / 2);
            plate.draw(rng.range(0.43, 0.87), seed, &mut parts, 4 + shade);
            tip += span;
        }
    }
    let paints = [
        slate(seed, [59, 61, 72], [24, 26, 34], [77, 80, 90], 0),
        slate(seed, [75, 76, 86], [36, 38, 46], [95, 98, 109], 4),
        slate(seed, [77, 78, 89], [33, 35, 44], [100, 103, 116], 4),
        slate(seed, [53, 54, 65], [24, 26, 35], [77, 80, 94], 4),
        slate(seed, [105, 107, 118], [50, 51, 60], [128, 132, 145], 1),
        surface(seed),
        slate(seed, [137, 138, 148], [67, 68, 79], [167, 169, 180], 1),
    ];
    let floor = parts
        .iter()
        .flat_map(|part| &part.mesh.vertices)
        .map(|v| v[1])
        .fold(f32::INFINITY, f32::min);
    parts
        .into_iter()
        .zip(paints)
        .filter(|(part, _)| !part.mesh.indices.is_empty())
        .map(|(mut part, material)| {
            for v in &mut part.mesh.vertices {
                v[1] -= floor;
            }
            Part::surfaced_uv(part.mesh, material, part.uv)
        })
        .collect()
}
