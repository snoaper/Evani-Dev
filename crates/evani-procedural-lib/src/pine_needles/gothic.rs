//! A single pine shoot for Gothic Hand-Drawn (WK16). The dark margins
//! and pale lengthwise ribs are bands on the needle mesh, so the marks
//! stay attached when the shoot is turned or lit in a game.

use super::{
    Bin, FLOOR, Frame, LENGTH, Rng, Shoot, Spine, TONES, Tone, above, add, bark, col,
    cross, cut_end, dot, hash, needles as pine_paint, norm, scale, spindle, stem, sub, wood,
};
use evani_procedural::Part;
use evani_procedural::surface::Surface;
use std::f32::consts::TAU;

pub const STYLE: &str = "WK16";
pub const SEED: u32 = 230;

fn palette(paint: Surface, colors: [[u8; 3]; 3]) -> Surface {
    colors.into_iter().enumerate().fold(paint, |s, (i, c)| col(s, i, c))
}

fn blade_paint(seed: u32) -> Surface {
    pine_paint(seed).extras(0).number(0, 0.3).number(3, 0.16)
}

/// The catalogue needle paint in the shoot's slate-blue midtone.
pub fn needles(seed: u32) -> Surface {
    palette(blade_paint(seed), [[68, 77, 91], [43, 50, 64], [96, 105, 117]])
}

fn surfaces(seed: u32) -> [Surface; TONES] {
    let blade = blade_paint(seed);
    let ink = [18, 22, 32];
    [
        needles(seed),
        palette(blade, [[112, 121, 134], [73, 81, 95], [151, 158, 169]]),
        palette(blade, [[38, 44, 56], [25, 30, 42], [64, 71, 84]]),
        palette(blade.number(0, 0.0), [ink; 3]),
        palette(blade, [[173, 180, 193], [93, 108, 132], [215, 224, 234]]),
        palette(bark(seed), [[41, 46, 57], [19, 23, 33], [76, 84, 98]]),
        palette(bark(seed ^ 0x71).number(1, 0.39), [[91, 98, 109], [34, 39, 50], [155, 163, 177]]),
        palette(wood(seed).number(1, 0.042), [[179, 186, 200], [50, 56, 71], [136, 146, 160]]),
    ]
}

// Gothic uses the shared twig's young-needle bin for ink instead.
const INK: Tone = Tone::Young;

// Width across the blade, height above its midplane, and the paint on the
// face to the next point. Both sides have a ridge and a dark outer margin.
const PROFILE: [(f32, f32, Tone); 12] = [
    (-1.0, 0.0, INK),
    (-0.85, 0.18, Tone::Lit),
    (-0.48, 0.72, Tone::Band),
    (-0.30, 0.95, Tone::Needle),
    (0.21, 0.60, Tone::Shade),
    (0.28, 0.56, Tone::Needle),
    (0.85, 0.16, INK),
    (1.0, 0.0, INK),
    (0.84, -0.15, Tone::Needle),
    (0.15, -0.78, Tone::Lit),
    (-0.11, -0.72, Tone::Shade),
    (-0.83, -0.15, INK),
];

const STATIONS: [f32; 12] = [0.0, 0.05, 0.13, 0.21, 0.30, 0.4, 0.51, 0.62, 0.73, 0.83, 0.91, 0.97];

struct Blade {
    base: [f32; 3],
    tangent: [f32; 3],
    bend: [f32; 3],
    blade_up: [f32; 3],
    length: f32,
    width: f32,
    twist: f32,
    phase: f32,
}

impl Blade {
    fn center(&self, t: f32) -> [f32; 3] {
        add(self.base, scale(add(scale(self.tangent, t), scale(self.bend, t * t)), self.length))
    }

    fn paint(&self, bins: &mut [Bin; TONES]) {
        let rings = STATIONS.map(|t| {
            let tangent = norm(add(self.tangent, scale(self.bend, 2.0 * t)));
            let normal = norm(sub(self.blade_up, scale(tangent, dot(self.blade_up, tangent))));
            let (s, c) = (self.twist * t).sin_cos();
            let normal = add(scale(normal, c), scale(cross(tangent, normal), s));
            let across = cross(tangent, normal);
            let width = self.width * (0.64 + 0.85 * t).min(1.0) * (1.0 - t * t).powf(0.82);
            let center = self.center(t);
            PROFILE.map(|(x, y, _)| {
                let drift = (t * 27.0 + self.phase).sin() * (1.0 - x * x) * 0.034;
                let point = add(center, add(scale(across, (x + drift) * width), scale(normal, y * width * 0.37)));
                let facing = norm(add(scale(across, x * 0.6), scale(normal, y.signum())));
                (above(point, FLOOR), facing, (x + 1.0) * 0.5)
            })
        });
        for (face, &(_, _, tone)) in PROFILE.iter().enumerate() {
            let next = (face + 1) % PROFILE.len();
            let bin = &mut bins[tone as usize];
            let mut last: Option<[u32; 2]> = None;
            for (ring, t) in rings.iter().zip(STATIONS) {
                let v = self.phase + t * self.length / 0.065;
                let (p, n, u) = ring[face];
                let (q, m, w) = ring[next];
                let edge = [bin.vert(p, n, [u, v]), bin.vert(q, m, [w, v])];
                if let Some([a, b]) = last {
                    bin.quad(a, b, edge[1], edge[0]);
                }
                last = Some(edge);
            }
            if let Some([a, b]) = last {
                let tip = bin.vert(above(self.center(1.0), FLOOR), self.tangent, [0.5, self.phase + self.length / 0.065]);
                bin.tri(a, b, tip);
            }
        }
    }
}

struct Fan {
    station: f32,
    angle: f32,
    arc: [f32; 2],
    length: f32,
    bundles: usize,
}

// Azimuth is around the shoot, from up toward the front of the studio.
// The two sides have different spacing so the woody axis stays visible.
const FANS: [Fan; 9] = [
    Fan { station: 0.17, angle: -0.54, arc: [0.57, 2.04], length: 0.142, bundles: 6 },
    Fan { station: 0.23, angle: 1.86, arc: [0.72, 1.62], length: 0.111, bundles: 4 },
    Fan { station: 0.40, angle: -0.66, arc: [0.48, 1.88], length: 0.145, bundles: 7 },
    Fan { station: 0.46, angle: 1.73, arc: [0.57, 1.48], length: 0.125, bundles: 5 },
    Fan { station: 0.57, angle: -0.83, arc: [0.61, 1.29], length: 0.107, bundles: 3 },
    Fan { station: 0.65, angle: 1.73, arc: [0.59, 1.50], length: 0.116, bundles: 5 },
    Fan { station: 0.73, angle: -0.89, arc: [0.40, 1.56], length: 0.120, bundles: 6 },
    Fan { station: 0.81, angle: 1.63, arc: [0.40, 1.42], length: 0.111, bundles: 5 },
    Fan { station: 0.88, angle: -0.37, arc: [0.34, 0.95], length: 0.090, bundles: 4 },
];

fn radial(f: Frame, a: f32) -> [f32; 3] {
    add(scale(f.n, a.cos()), scale(f.b, a.sin()))
}

fn fan(bins: &mut [Bin; TONES], shoot: &Shoot, layout: &Fan, density: f32, rng: &mut Rng) {
    let length = shoot.spine.length();
    let count = (layout.bundles as f32 * density).round().max(2.0) as usize;
    for pair in 0..count {
        let t = pair as f32 / (count - 1) as f32;
        let f = shoot.spine.at(length * (layout.station + 0.055 * (0.5 - t)));
        let out = radial(f, layout.angle + rng.range(-0.45, 0.45));
        let a = layout.arc[0] + (layout.arc[1] - layout.arc[0]) * t + rng.range(-0.08, 0.08);
        let root = add(f.c, scale(out, f.r * 0.98));
        let axis = norm(add(scale(f.t, a.cos()), scale(out, a.sin())));
        let sheath = rng.range(0.005, 0.012);
        let phase = rng.range(0.0, 20.0);
        spindle(&mut bins[Tone::Scale as usize], root, axis, sheath, 0.0019, 8, 6, phase);
        let base = add(root, scale(axis, 0.71 * sheath));
        let split = norm(cross(f.t, out));
        for side in [-1.0, 1.0] {
            let a = a + side * rng.range(0.025, 0.065);
            let blade = Blade {
                base: add(base, scale(split, side * 0.0007)),
                tangent: norm(add(add(scale(f.t, a.cos()), scale(out, a.sin())), scale(split, side * rng.range(0.07, 0.20)))),
                bend: add(scale(f.t, rng.range(0.28, 0.51)), scale(out, -rng.range(0.12, 0.21))),
                blade_up: norm(add([0.0, 0.36, 1.0], scale(split, rng.range(-0.4, 0.4)))),
                length: layout.length * rng.range(0.73, 1.06),
                width: rng.range(0.0022, 0.0036),
                twist: rng.range(-0.45, 0.45),
                phase: rng.range(0.0, 20.0),
            };
            blade.paint(bins);
        }
    }
}

fn bark_scales(bins: &mut [Bin; TONES], shoot: &Shoot, rng: &mut Rng) {
    let length = shoot.spine.length();
    for row in 0..39 {
        let t = (row as f32 + 0.5) / 39.0;
        let f = shoot.spine.at(length * t);
        let terminal = t > 0.86;
        let count = if terminal { 5 } else { 7 };
        for i in 0..count {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / count as f32;
            let out = radial(f, a + rng.range(-0.15, 0.15));
            let across = cross(out, f.t);
            let len = rng.range(0.009, 0.018) * if terminal { 1.6 } else { 1.06 };
            let wide = f.r * rng.range(0.42, 0.63) + 0.0005;
            let root = add(f.c, scale(out, f.r * 0.96));
            let ridge_height = rng.range(0.65, 0.99);
            let ridge_offset = rng.range(-0.25, 0.15);
            let point = |along: f32, side: f32, lift: f32| {
                above(add(root, add(scale(f.t, along * len), add(scale(across, side * wide), scale(out, lift * wide)))), 0.0)
            };
            let vertices = [
                point(-0.45, 0.0, -0.12),
                point(-0.14, 0.92, 0.16),
                point(0.29, 0.59, 0.49),
                point(0.65, ridge_offset, if terminal { 1.42 } else { 0.84 }),
                point(0.27, -0.66, 0.38),
                point(-0.13, -1.0, 0.04),
                point(0.15, ridge_offset, if terminal { 1.25 } else { ridge_height }),
            ];
            let phase = rng.range(0.0, 20.0);
            for edge in 0..6 {
                let next = (edge + 1) % 6;
                let rel = sub(vertices[edge], vertices[6]);
                let mut normal = norm(cross(rel, sub(vertices[next], vertices[6])));
                if dot(normal, out) < 0.0 {
                    normal = scale(normal, -1.0);
                }
                let tone = if (1..=3).contains(&edge) { Tone::Scale } else { Tone::Bark };
                let bin = &mut bins[tone as usize];
                let a = bin.vert(vertices[edge], normal, [edge as f32 / 6.0, phase]);
                let b = bin.vert(vertices[next], normal, [next as f32 / 6.0, phase + 1.0]);
                let ridge = bin.vert(vertices[6], normal, [0.5, phase + 0.4]);
                bin.tri(a, b, ridge);
            }
        }
    }
}

/// A cut twig with paired needles, opened into fans along a single woody axis.
pub fn twig(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.2, 1.0);
    let mut rng = Rng(hash(seed ^ 0x709a_653b));
    let spine = Spine::from(128, |t| {
        let stem_radius = 0.0085 * (1.0 - 0.76 * t.powf(1.35));
        let bud = ((t - 0.90) / 0.10).clamp(0.0, 1.0);
        let bud_radius = 0.0075 * (4.0 * bud * (1.0 - bud)).powf(0.8);
        let r = stem_radius * (1.0 - 0.72 * bud) + bud_radius;
        let lift = 0.029 * bud * bud;
        // The butt bends out of the stem's plane, exposing the end grain.
        let butt_curve = 0.013 * (1.0 - t / 0.065).max(0.0).powi(2);
        ([LENGTH * 1.16 * (t - 0.5), 1.1 * stem_radius + 0.077 * t + lift, butt_curve + 0.012 * t * (1.0 - t)], r)
    });
    let shoot = Shoot::new(spine, 0.16, 0.0);
    let mut bins: [Bin; TONES] = Default::default();
    stem(&mut bins[Tone::Bark as usize], &shoot, density, seed);
    cut_end(&mut bins, &shoot, seed);
    for layout in &FANS {
        fan(&mut bins, &shoot, layout, density, &mut rng);
    }
    bark_scales(&mut bins, &shoot, &mut rng);
    bins.into_iter()
        .zip(surfaces(seed))
        .filter(|(bin, _)| !bin.m.indices.is_empty())
        .map(|(bin, paint)| {
            let mut part = Part::surfaced(bin.m, paint);
            part.uvs = bin.uv;
            part
        })
        .collect()
}
