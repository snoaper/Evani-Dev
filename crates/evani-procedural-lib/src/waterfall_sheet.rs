// evani-block mod: feature = "material-waterfall-sheet"
// evani-block material: material-waterfall-sheet 21600
// evani-block seed: waterfall_sheet::SEED
// evani-block heap: waterfall_sheet::sheet(seed, 1.0)
//! The Gothic waterfall sheet, falling toward +Z and landing at Y = 0.
//! A continuous curtain carries the painted streamlines. The impact curls,
//! ripples and spray are part of the same block.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use evani_procedural::Part;
use evani_procedural::geo::{merge, smooth_normals};
use evani_procedural::noise::{hash2, perlin2, smoothstep};
use evani_procedural::surface::srgb_to_linear;
use evani_render::mesh::Mesh;

pub const KEY: &str = "material-waterfall-sheet";
pub const SEED: u32 = 216;
pub const HEIGHT: f32 = 5.2;
const HALF_WIDTH: f32 = 2.45;
const CURTAIN_TONES: usize = 40;
const POOL_TONES: usize = 24;
const FOAM_TONES: usize = 18;
const SPRAY_TONES: usize = 6;

const SLATE: [[u8; 3]; 7] = [
    [61, 69, 84],
    [75, 85, 100],
    [91, 103, 120],
    [110, 124, 144],
    [138, 153, 175],
    [182, 198, 218],
    [234, 241, 252],
];
const RUNOUT: [[u8; 3]; 4] = [[60, 69, 83], [73, 83, 97], [88, 96, 111], [112, 115, 126]];
const FOAM: [[u8; 3]; 4] = [
    [119, 134, 156],
    [149, 164, 186],
    [188, 203, 224],
    [231, 240, 251],
];
const SILVER: [[u8; 3]; 3] = [[118, 133, 157], [165, 181, 202], [218, 231, 247]];

/// Make the curtain and its runout at the requested mesh density.
pub fn sheet(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.35, 1.0);
    let mut falling = vec![Mesh::default(); CURTAIN_TONES];
    let mut runout = vec![Mesh::default(); POOL_TONES];
    let mut foam = vec![Mesh::default(); FOAM_TONES];
    let mut droplets = vec![Mesh::default(); SPRAY_TONES];
    curtain(&mut falling, seed, density);
    pool(&mut runout, &mut droplets, seed, density);
    whitewater(&mut foam, seed, density);
    spray(&mut droplets, seed, density);
    let mut parts = Vec::new();
    for (meshes, colors) in [
        (falling, &SLATE[..]),
        (runout, &RUNOUT[..]),
        (foam, &FOAM[..]),
        (droplets, &SILVER[..]),
    ] {
        let tones = meshes.len();
        for (i, mesh) in meshes
            .into_iter()
            .enumerate()
            .filter(|(_, mesh)| !mesh.indices.is_empty())
        {
            let shade = i as f32 * (colors.len() - 1) as f32 / (tones - 1) as f32;
            let lo = colors[shade as usize];
            let hi = colors[(shade as usize + 1).min(colors.len() - 1)];
            let rgb = std::array::from_fn(|k| {
                let c = lo[k] as f32 + (hi[k] as f32 - lo[k] as f32) * shade.fract();
                srgb_to_linear(c.round() as u8)
            });
            parts.push(Part::new(mesh, rgb).material("glass"));
        }
    }
    parts
}

fn tone_index(shade: f32, tones: usize) -> usize {
    (shade.clamp(0.0, 1.0) * (tones - 1) as f32).round() as usize
}

fn random(seed: u32, item: usize, stream: i32) -> f32 {
    hash2(item as i32, stream, seed)
}

/// The lip starts almost horizontal, then the sheet accelerates and narrows.
/// The smooth cross-flow corrugation also defines the pen strokes' paths.
fn sheet_point(u: f32, t: f32, seed: u32) -> [f32; 3] {
    let fall = (1.0 - (1.0 - t).powf(1.48)).max(0.0);
    let turn = FRAC_PI_2 * smoothstep(0.0, 0.19, t);
    let edge = (2.0 * u - 1.0).abs().powi(5);
    let lace = smoothstep(0.07, 0.46, t) * (0.023 + 0.048 * edge);
    let ruffle = perlin2(u * 29.0, t * 20.0, seed.wrapping_add(3));
    let x = (2.0 * u - 1.0) * (HALF_WIDTH - 0.08 * fall)
        + lace * (ruffle + 0.25 * (t * 116.0 + u * 19.0).sin());
    let y = HEIGHT * (1.0 - t.powf(1.62))
        + (0.18 * (2.0 * u - 1.0) + 0.065 * (u * 9.0 + 1.0).sin() - 0.06 * edge) * (1.0 - fall)
        + 0.025;
    let fold = perlin2(u * 13.0 + 2.3 * t, t * 3.9, seed.wrapping_add(16)) * 0.18
        + perlin2(u * 38.0 + 4.0 * t, t * 9.0, seed.wrapping_add(8)) * 0.055;
    let z = -1.32 + 0.74 * turn.sin() + 0.99 * fall + fold * (0.25 + 0.75 * turn.sin());
    [x, y, z]
}

fn curtain(paint: &mut [Mesh], seed: u32, density: f32) {
    let cols = (112.0 * density) as usize;
    let rows = (101.0 * density) as usize;
    let body = grid(rows, cols, true, |u, v| sheet_point(u, v, seed));

    // The fold shadows bend and break independently across the width. Finer
    // channels carry the ink hatching, particularly as the sheet thins.
    let tone = |u: f32, t: f32| {
        let warp = 1.4 * t + 0.7 * perlin2(8.0 * u, 4.3 * t, seed.wrapping_add(11));
        let channels = perlin2(11.5 * u + warp, 2.7 * t, seed.wrapping_add(2));
        let folds = perlin2(28.0 * u + 2.3 * warp, 6.3 * t, seed.wrapping_add(4));
        let hair = perlin2(96.0 * u + 3.3 * warp, 17.0 * t, seed.wrapping_add(8));
        let lip = 0.42 * (-((t - 0.105) / 0.065).powi(2)).exp();
        let aeration = 0.27 * smoothstep(0.74, 1.0, t);
        tone_index(
            0.41 + 0.52 * channels + 0.20 * folds + 0.15 * hair + lip + aeration,
            CURTAIN_TONES,
        )
    };
    for (i, face) in body.indices.as_chunks::<6>().0.iter().enumerate() {
        let u = (i % cols) as f32 / cols as f32;
        let t = (i / cols) as f32 / rows as f32;
        let ink = tone(u, t);
        // The back of the sheet carries a darker wash. Give the sheet real
        // thickness so both faces work with two-sided drawing.
        append_cell(&mut paint[ink], &body, face, 0.0);
        append_cell(&mut paint[ink.saturating_sub(6)], &body, face, 0.024);
    }

    // Stagger the start, length, pressure and bend of each brush stroke.
    // Wide silver threads read first, followed by short needle-like glints.
    for i in 0..(495.0 * density) as usize {
        let long = i % 4 == 0;
        let u = 0.004 + random(seed, i, 0) * 0.992;
        let start = if i % 7 == 0 {
            0.008
        } else {
            random(seed, i, 1) * 0.97
        };
        let length = if long {
            0.15 + random(seed, i, 2) * 0.45
        } else {
            0.027 + random(seed, i, 2) * 0.22
        };
        let end = (start + length).min(1.0);
        let width = if long {
            0.002 + 0.009 * random(seed, i, 3)
        } else {
            0.0006 + 0.003 * random(seed, i, 3)
        };
        let bend = (random(seed, i, 4) - 0.49) * length * 0.15;
        let brighter = random(seed, i, 5);
        let ink = tone_index(0.54 + brighter * brighter * 0.46, CURTAIN_TONES);
        let ribbon = grid((14.0 * density) as usize, 1, true, |side, along| {
            let t = start + (end - start) * along;
            let path = u + bend * along + 0.007 * perlin2(8.0 * u, 7.0 * t, seed.wrapping_add(23));
            let edge = 0.035
                + (PI * along).sin().max(0.0).powf(0.65)
                    * (0.85 + 0.35 * perlin2(i as f32, 13.0 * t, seed.wrapping_add(17)));
            let path = path.clamp(width, 1.0 - width);
            let mut p = sheet_point(path + width * (side - 0.5) * edge, t, seed);
            // The stroke clears the tessellated water at the rolled lip too.
            p[1] += 0.009 * (1.0 - smoothstep(0.08, 0.2, t));
            p[2] += 0.006 + 0.000_02 * i as f32;
            p
        });
        merge(&mut paint[ink], &ribbon);
    }
}

fn append_cell(out: &mut Mesh, source: &Mesh, face: &[u32], back_offset: f32) {
    let base = out.vertices.len() as u32;
    for &i in &[face[0], face[1], face[2], face[5]] {
        let mut v = source.vertices[i as usize];
        if back_offset > 0.0 {
            for axis in 0..3 {
                v[axis] -= back_offset * v[axis + 3];
                v[axis + 3] = -v[axis + 3];
            }
        }
        out.vertices.push(v);
    }
    let indices = if back_offset > 0.0 {
        [0, 2, 1, 0, 3, 2]
    } else {
        [0, 1, 2, 0, 2, 3]
    };
    out.indices.extend(indices.map(|i| base + i));
}

/// Rows along the flow; columns across it. `front` winds for a curtain
/// moving down/forward. The opposite winding is used by horizontal pools.
fn grid(rows: usize, cols: usize, front: bool, point: impl Fn(f32, f32) -> [f32; 3]) -> Mesh {
    let mut mesh = Mesh::default();
    for row in 0..=rows {
        for col in 0..=cols {
            let [x, y, z] = point(col as f32 / cols as f32, row as f32 / rows as f32);
            mesh.vertices.push([x, y, z, 0.0, 1.0, 0.0]);
        }
    }
    let stride = (cols + 1) as u32;
    for row in 0..rows as u32 {
        for col in 0..cols as u32 {
            let a = row * stride + col;
            let (b, c, d) = (a + stride, a + stride + 1, a + 1);
            let face = if front {
                [a, b, c, a, c, d]
            } else {
                [a, d, c, a, c, b]
            };
            mesh.indices.extend(face);
        }
    }
    smooth_normals(&mut mesh);
    mesh
}

fn pool_point(r: f32, a: f32, seed: u32) -> [f32; 3] {
    let uneven = 1.0
        + r * (0.048 * (2.0 * a + 0.7).sin() + 0.028 * (5.0 * a).sin() + 0.012 * (11.0 * a).sin());
    let along = r * 3.82 * a.cos() * uneven;
    let across = r * 1.67 * a.sin() * uneven;
    let (s, c) = 15_f32.to_radians().sin_cos();
    let x = -0.16 + along * c + across * s;
    let z = 0.36 - along * s + across * c;
    let score = r * 9.7 + 0.52 * perlin2(x * 1.1, z * 1.8, seed.wrapping_add(32));
    let waves = (TAU * score).sin() * (1.0 - smoothstep(0.38, 1.0, r));
    [x, 0.018 + 0.039 * (1.0 - r) + 0.023 * waves, z]
}

fn pool(paint: &mut [Mesh], silver: &mut [Mesh], seed: u32, density: f32) {
    let rings = (23.0 * density) as usize;
    let sectors = (110.0 * density) as usize;
    let base = grid(rings, sectors, false, |u, v| {
        pool_point(0.005 + 0.995 * v, TAU * u, seed)
    });
    for (i, face) in base.indices.as_chunks::<6>().0.iter().enumerate() {
        let r = (i / sectors) as f32 / rings as f32;
        let a = TAU * (i % sectors) as f32 / sectors as f32;
        let d = perlin2(a.cos() * 4.5 * r, a.sin() * 5.9 * r, seed.wrapping_add(37));
        let ripple = (TAU * (r * 9.7 + 0.68 * d)).cos();
        let wash = 0.25 + 0.16 * d + 0.13 * ripple;
        let fade = smoothstep(0.66, 0.98, r);
        let ink = tone_index(wash * (1.0 - fade) + fade, POOL_TONES);
        append_cell(&mut paint[ink], &base, face, 0.0);
    }
    for i in 0..(94.0 * density) as usize {
        let r = 0.11 + 0.91 * random(seed, i, 12);
        let angle = TAU * random(seed, i, 13);
        let span = (0.15 + 1.2 * random(seed, i, 14)) * (1.18 - r);
        let width = 0.002 + 0.016 * random(seed, i, 15) * (1.05 - r);
        let ink = tone_index(random(seed, i, 16) * (1.1 - r) + 0.12, SPRAY_TONES);
        let arc = grid((19.0 * density) as usize, 1, false, |u, t| {
            let a = angle - span * t;
            let wobble = 0.011 * perlin2(a * 6.0, i as f32, seed.wrapping_add(29));
            let taper = (PI * t).sin().max(0.02);
            let mut p = pool_point(r + wobble + width * (u - 0.5) * taper, a, seed);
            p[1] += 0.010 + 0.000_08 * i as f32;
            p
        });
        merge(&mut silver[ink], &arc);
    }
}

/// A row of irregular breakers with an open, undercut face. Small curled
/// tongues overlap the main foam line and its reflection in the runout.
fn whitewater(paint: &mut [Mesh], seed: u32, density: f32) {
    for i in 0..(80.0 * density) as usize {
        let large = i < 13;
        let x = if large {
            -2.35 + i as f32 * 0.39
        } else {
            5.3 * (random(seed, i, 22) - 0.5)
        };
        let z = 0.32
            + if large {
                0.35 * random(seed, i, 23)
            } else {
                1.32 * random(seed, i, 23) - 0.42
            };
        let width = if large {
            0.27 + 0.36 * random(seed, i, 24)
        } else {
            0.05 + 0.19 * random(seed, i, 24)
        };
        let height = if large {
            0.18 + 0.37 * random(seed, i, 25)
        } else {
            0.04 + 0.22 * random(seed, i, 25)
        };
        let heading = (random(seed, i, 26) - 0.45) * 1.9;
        let (s, c) = heading.sin_cos();
        let curl = |u: f32, t: f32| {
            let a = t * 4.55;
            let peak = (PI * u).sin().max(0.0).powf(0.62);
            let lace = 1.0 + 0.16 * perlin2(u * 6.7, t * 3.5, seed.wrapping_add(i as u32));
            let cross = width * ((2.0 * u - 1.0) * (1.0 - 0.28 * t) + 0.19 * t * t);
            let fwd = height * (0.83 * t - 0.42 * a.sin() * peak);
            [
                x + c * cross + s * fwd,
                0.034 + height * (0.5 - 0.5 * a.cos()) * peak * lace,
                z + c * fwd - s * cross,
            ]
        };
        let rows = (if large { 12.0 } else { 6.0 } * density) as usize;
        let cols = (if large { 15.0 } else { 7.0 } * density) as usize;
        let wave = grid(rows, cols, true, curl);
        for (j, face) in wave.indices.as_chunks::<6>().0.iter().enumerate() {
            let u = (j % cols) as f32 / cols as f32;
            let t = (j / cols) as f32 / rows as f32;
            let breakup = perlin2(u * 8.0, t * 7.0, seed.wrapping_add(2 * i as u32));
            let crest = smoothstep(0.16, 0.82, t + 0.27 * breakup);
            let ink = tone_index(crest, FOAM_TONES);
            append_cell(&mut paint[ink], &wave, face, 0.0);
            append_cell(&mut paint[ink], &wave, face, 0.004);
        }
    }
}

fn spray(paint: &mut [Mesh], seed: u32, density: f32) {
    for i in 0..(900.0 * density) as usize {
        let from_edge = i % 6 == 0;
        let t = random(seed, i, 32);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let radial = random(seed, i, 33);
        let x = if from_edge {
            side * (HALF_WIDTH + 0.04 + 0.69 * radial * t)
        } else {
            (radial - 0.5) * (5.0 + 1.1 * t)
        };
        let y = if from_edge {
            0.075 + 4.75 * t * t
        } else {
            0.055 + 1.12 * t.powi(3)
        };
        let z = 0.42 + 0.96 * random(seed, i, 34) - if from_edge { y * 0.14 } else { 0.0 };
        let r = 0.0025 + 0.015 * random(seed, i, 35).powi(3) * (1.0 - 0.51 * t);
        let drop = &mut paint[tone_index(random(seed, i, 36), SPRAY_TONES)];
        let b = drop.vertices.len() as u32;
        let dy = r * (1.25 + 0.9 * t);
        drop.vertices.extend([
            [x, y + dy, z, 0.0, 1.0, 0.0],
            [x, y - dy, z, 0.0, -1.0, 0.0],
            [x + r, y, z, 1.0, 0.0, 0.0],
            [x - r, y, z, -1.0, 0.0, 0.0],
            [x, y, z + r, 0.0, 0.0, 1.0],
            [x, y, z - r, 0.0, 0.0, -1.0],
        ]);
        drop.indices.extend(
            [
                0, 4, 2, 0, 3, 4, 0, 5, 3, 0, 2, 5, 1, 2, 4, 1, 4, 3, 1, 3, 5, 1, 5, 2,
            ]
            .map(|v| b + v),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_has_valid_ribbon_tips_and_fits_the_high_tier_budget() {
        let parts = sheet(SEED, 1.0);
        let triangles: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        assert!((1..=100_000).contains(&triangles));
        for part in &parts {
            assert!(part.mesh.vertices.iter().flatten().all(|v| v.is_finite()));
            assert!(
                part.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < part.mesh.vertices.len())
            );
        }
    }
}
