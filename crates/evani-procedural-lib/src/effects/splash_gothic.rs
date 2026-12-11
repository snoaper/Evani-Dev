//! A frozen crown splash in ink, slate wash and silver foam. The pool,
//! perforated water sheets and detached spray are procedural geometry.

use evani_procedural::{FnAsset, Output, Part, ProcAsset, Values, geo, noise, shapes as sh};
use geo::{Mesh, MeshBuilder};

pub(super) struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[evani_procedural::ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, "WK16"]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == "WK16" {
            FnAsset { make: splash, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

const INK: usize = 0;
const DEEP: usize = 1;
const SLATE: usize = 2;
const WASH: usize = 3;
const SILVER: usize = 4;
const FOAM: usize = 5;
const BLUE: usize = 6;
const TONES: [[f32; 3]; 7] = [
    [0.010, 0.015, 0.024],
    [0.027, 0.036, 0.051],
    [0.062, 0.078, 0.103],
    [0.144, 0.181, 0.232],
    [0.39, 0.47, 0.58],
    [0.81, 0.85, 0.92],
    [0.14, 0.36, 0.59],
];

type Paint = [Mesh; TONES.len()];
type Point = [f32; 3];

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Split a smoothed mesh into ink tones after computing normals, so paint
/// boundaries leave the curvature and lighting continuous.
fn paint(mesh: Mesh, tones: &[usize], out: &mut Paint, two_sided: bool) {
    let mut mapped = vec![[u32::MAX; TONES.len()]; mesh.vertices.len()];
    for (tri, &tone) in mesh.indices.as_chunks::<3>().0.iter().zip(tones) {
        let part = &mut out[tone];
        let ids = [tri[0], tri[1], tri[2]].map(|id| {
            let i = id as usize;
            let dst = &mut mapped[i][tone];
            if *dst == u32::MAX {
                *dst = part.vertices.len() as u32;
                let [x, y, z, nx, ny, nz] = mesh.vertices[i];
                part.vertices.push(mesh.vertices[i]);
                if two_sided {
                    part.vertices.push([x, y, z, -nx, -ny, -nz]);
                }
            }
            *dst
        });
        part.indices.extend_from_slice(&ids);
        if two_sided {
            part.indices.extend_from_slice(&[ids[0] + 1, ids[2] + 1, ids[1] + 1]);
        }
    }
}

fn pool(out: &mut Paint, seed: u32, density: f32) {
    let n = (112.0 * density.sqrt()).round() as u32;
    let rings = (36.0 * density.sqrt()).round() as u32;
    let edge = |a: f32| {
        1.0 + 0.034 * (7.0 * a + 0.7).sin() + 0.026 * (13.0 * a).sin() + 0.016 * (25.0 * a + 0.8).cos()
    };
    let phase = |r: f32, a: f32| 35.0 * r + r * (0.95 * (4.0 * a + 2.5 * r).sin() + 0.45 * (9.0 * a - 3.0 * r).cos());
    let mut mesh = MeshBuilder::new();
    let mut colors = Vec::new();
    mesh.vertex([0.0, 0.021, 0.0], [0.0, 1.0, 0.0]);
    for j in 1..=rings {
        let r = j as f32 / rings as f32;
        for i in 0..n {
            let a = sh::TAU * i as f32 / n as f32;
            let d = r * edge(a);
            let y = (0.024 + 0.010 * phase(r, a).sin() + 0.008 * (19.0 * r - 3.0 * a).sin() * r)
                * (1.0 - 0.81 * smooth(0.85, 1.0, r));
            mesh.vertex([1.32 * d * a.cos(), y, 0.84 * d * a.sin()], [0.0, 1.0, 0.0]);
        }
    }
    for j in 0..rings {
        let r = (j as f32 + 0.5) / rings as f32;
        for i in 0..n {
            let a = sh::TAU * (i as f32 + 0.5) / n as f32;
            let wave = phase(r, a).sin();
            let breakup = noise::value2(a.cos() * 4.7 + r * 2.1, a.sin() * 4.7 + r * 7.0, seed);
            let tone = if j == rings - 1 && breakup > 0.41 { SILVER }
                else if wave > 0.78 && breakup > 0.68 { FOAM }
                else if wave > 0.71 && breakup > 0.55 { SILVER }
                else if wave > 0.80 && breakup < 0.29 { BLUE }
                else if wave > 0.38 && breakup > 0.34 { WASH }
                else if wave < -0.75 { INK }
                else if wave < -0.11 { DEEP }
                else { SLATE };
            let c = 1 + j * n + i;
            let d = 1 + j * n + (i + 1) % n;
            if j == 0 {
                mesh.tri(0, d, c);
                colors.push(tone);
            } else {
                mesh.quad(c - n, d - n, d, c);
                colors.extend_from_slice(&[tone; 2]);
            }
        }
    }
    let mut mesh = mesh.finish();
    geo::smooth_normals(&mut mesh);
    paint(mesh, &colors, out, true);
}

struct Crest {
    base: [f32; 2],
    sweep: [f32; 2],
    hook: f32,
    height: f32,
    width: f32,
    twist: f32,
}

const CRESTS: [Crest; 8] = [
    Crest { base: [0.55, -0.34], sweep: [0.64, -0.16], hook: -0.39, height: 1.66, width: 0.41, twist: 1.02 },
    Crest { base: [0.37, 0.05], sweep: [0.58, -0.12], hook: -0.43, height: 1.25, width: 0.43, twist: -0.41 },
    Crest { base: [0.58, 0.29], sweep: [0.48, 0.17], hook: 0.25, height: 0.62, width: 0.31, twist: 0.63 },
    Crest { base: [-0.39, -0.33], sweep: [0.12, -0.15], hook: 0.35, height: 0.97, width: 0.41, twist: -0.59 },
    Crest { base: [-0.53, 0.04], sweep: [-0.52, -0.10], hook: 0.24, height: 0.84, width: 0.37, twist: 0.61 },
    Crest { base: [-0.64, 0.30], sweep: [-0.36, 0.09], hook: 0.26, height: 0.64, width: 0.30, twist: -0.20 },
    Crest { base: [-0.35, 0.57], sweep: [-0.10, 0.13], hook: 0.24, height: 0.39, width: 0.31, twist: 0.43 },
    Crest { base: [0.05, -0.38], sweep: [0.05, -0.28], hook: 0.16, height: 0.51, width: 0.34, twist: -0.23 },
];

impl Crest {
    fn point(&self, u: f32, t: f32, seed: u32) -> Point {
        let fold = smooth(0.56, 1.0, t);
        let travel = t * t * (2.1 - 1.1 * t);
        let width = self.width * (1.0 - 0.88 * t.powf(0.82));
        let fan = (self.twist + 0.66 * t).clamp(-1.3, 1.4);
        let rib = 0.029 * ((u * 10.0 + t * 4.0).sin() + 0.38 * (u * 21.0 - t * 5.0).cos()) * t.sqrt();
        let ripple = (noise::value2(7.7 * u, 5.0 * t, seed) - 0.5) * 0.037 * t;
        [
            self.base[0] + self.sweep[0] * travel + self.hook * fold + u * width * fan.cos() + rib,
            0.016 + self.height * (2.08 * t).sin() * (1.0 - 0.28 * u * u * t)
                + rib * 0.46 + ripple,
            self.base[1] + self.sweep[1] * travel - 0.10 * fold + u * width * fan.sin()
                - 0.12 * u * u * t + rib * 0.8,
        ]
    }
}

fn sheet(out: &mut Paint, crest: &Crest, seed: u32, density: f32) {
    let cols = (42.0 * density.sqrt()).round() as u32;
    let rows = (48.0 * density.sqrt()).round() as u32;
    let stride = cols + 1;
    let mut mesh = MeshBuilder::new();
    let mut colors = Vec::new();
    // The asymmetric scallops make the top of each sheet open into fingers.
    let t_limit = |u: f32| {
        0.34 + 0.66 * (1.0 - u.abs()).powf(0.46)
            + 0.13 * (u * 12.0 + seed as f32 * 0.071).sin() * u.abs().powf(0.55)
    };
    let holes = [
        [-0.47, 0.47, 0.105, 0.102], [0.40, 0.62, 0.15, 0.118],
        [-0.25, 0.72, 0.083, 0.084], [0.64, 0.46, 0.116, 0.085],
        [-0.72, 0.32, 0.095, 0.048], [0.24, 0.85, 0.085, 0.046],
    ];
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        for i in 0..=cols {
            let u = (2 * i) as f32 / cols as f32 - 1.0;
            mesh.vertex(crest.point(u, t, seed), [0.0, 1.0, 0.0]);
        }
    }
    for j in 0..rows {
        let t = (j as f32 + 0.5) / rows as f32;
        for i in 0..cols {
            let u = (2 * i + 1) as f32 / cols as f32 - 1.0;
            let grain = noise::value2(u * 15.0 + t * 1.6, t * 7.0, seed ^ 123);
            let limit = t_limit(u);
            let hole = holes.iter().map(|&[x, y, w, h]| {
                let v = t - y - 0.04 * (seed as f32 * 0.057 + x * 8.0).sin();
                ((u - x - v * 0.6) / w).powi(2) + (v / h).powi(2)
            }).fold(f32::INFINITY, f32::min);
            if t > limit || hole < 0.81 + grain * 0.33 {
                continue;
            }
            let rim = (limit - t).min((hole - 1.0).max(0.0) * 0.072);
            let vein = (u * 27.0 + (t * 13.0 + u * 5.0).sin() * 1.6 + 4.0 * t).sin();
            let flank = (u + 0.38 * (t * 5.4).sin()).abs();
            let tone = if rim < 0.032 || (flank < 0.09 && grain > 0.67) { FOAM }
                else if rim < 0.063 || (vein > 0.80 && grain > 0.61) { SILVER }
                else if vein > 0.75 && grain > 0.47 && t < 0.49 && flank < 0.38 { BLUE }
                else if vein > 0.41 && grain > 0.33 { WASH }
                else if vein < -0.65 && grain < 0.42 { INK }
                else if vein < -0.14 || grain < 0.34 { DEEP }
                else { SLATE };
            let a = j * stride + i;
            mesh.quad(a, a + 1, a + stride + 1, a + stride);
            colors.extend_from_slice(&[tone; 2]);
        }
    }
    let mut mesh = mesh.finish();
    geo::smooth_normals(&mut mesh);
    paint(mesh, &colors, out, true);
}

fn spray(out: &mut Paint, seed: u32, count: u32) {
    for i in 0..count {
        let crest = &CRESTS[i as usize % CRESTS.len()];
        let wing = sh::range(seed, i, 1, -1.0, 1.0);
        let t = sh::range(seed, i, 2, 0.34, 0.98);
        let [x, y, z] = crest.point(wing * 0.45, t, seed);
        let reach = sh::range(seed, i, 3, 0.08, 0.42);
        let drift = (crest.sweep[0] * 2.7 + wing * 0.47).clamp(-1.0, 1.0);
        let size = 0.006 + 0.031 * sh::rnd(seed, i, 4).powf(2.2);
        let tilt = -drift * sh::range(seed, i, 5, 0.42, 0.94);
        let p = [x + drift * reach + wing * 0.06, y + reach * sh::range(seed, i, 6, 0.17, 0.86), z + wing * 0.24];
        let mut drop = sh::blob([size, size * (1.45 + reach), size], [0.0; 3], 0.12, seed ^ i, 1);
        sh::rotate(&mut drop, [0.0, 0.0, 1.0], tilt);
        geo::transform(&mut drop, [1.0; 3], p);
        let colors = drop.indices.as_chunks::<3>().0.iter().map(|ids| {
            let [nx, ny, nz] = std::array::from_fn(|k| ids.iter().map(|&j| drop.vertices[j as usize][k + 3]).sum::<f32>() / 3.0);
            if ny - 0.52 * nx > 0.52 && nz > 0.11 { FOAM }
            else if ny - 0.52 * nx > 0.23 && nz > 0.07 { SILVER }
            else if ny < -0.25 && nz > 0.47 { BLUE }
            else if nz < 0.19 { INK }
            else if nz > 0.56 { SLATE }
            else { DEEP }
        }).collect::<Vec<_>>();
        paint(drop, &colors, out, false);
    }
}

fn splash(v: &Values, seed: u32) -> Output {
    let mut paint: Paint = std::array::from_fn(|_| Mesh::default());
    let density = v.density().clamp(0.24, 1.0);
    pool(&mut paint, seed, density);
    for (i, crest) in CRESTS.iter().enumerate() {
        sheet(&mut paint, crest, 7 + (seed ^ (i as u32 * 39)) % 997, density);
    }
    let count = v.f("droplets") as u32;
    spray(&mut paint, seed, (count * 2 + 8).min(144));
    let tint = v.color("color");
    let original = [0.6, 0.75, 0.82];
    let size = v.f("size");
    Output::Parts(paint.into_iter().zip(TONES).filter(|(mesh, _)| !mesh.indices.is_empty()).map(|(mut mesh, color)| {
        geo::transform(&mut mesh, [size; 3], [0.0; 3]);
        let color = std::array::from_fn(|k| color[k] * (0.55 + 0.45 * tint[k] / original[k]));
        Part::new(mesh, color).material("stone")
    }).collect())
}
