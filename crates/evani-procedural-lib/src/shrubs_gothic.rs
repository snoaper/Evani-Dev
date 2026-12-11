//! Gothic Hand-Drawn shrubs: a splayed woody crown above low foliage and
//! pendant flowers. Blade folds, ink edges and veins are part of the mesh.

use evani_procedural::geo::{self, MeshBuilder, normalize};
use evani_procedural::{
    AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, REALISM, Values, shapes as sh,
};

type V3 = [f32; 3];
const GOTHIC: &str = "WK16";
const UP: V3 = [0.0, 1.0, 0.0];
const GOLDEN_ANGLE: f32 = 2.399_963;

pub(super) struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }
    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }
    fn styles(&self) -> &[&'static str] {
        &[REALISM, GOTHIC]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset {
                info: self.0.info,
                params: self.0.params,
                make,
            }
            .generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

fn add(a: V3, b: V3) -> V3 {
    core::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: V3, b: V3) -> V3 {
    core::array::from_fn(|i| a[i] - b[i])
}
fn scale(v: V3, s: f32) -> V3 {
    v.map(|c| c * s)
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn mix(a: V3, b: V3, t: f32) -> V3 {
    add(a, scale(sub(b, a), t))
}
fn radial(angle: f32, rise: f32) -> V3 {
    [angle.cos(), rise, angle.sin()]
}

// Insert a short curved run between knots while keeping each joint in place.
fn round_forks(knots: &[V3], steps: usize) -> Vec<V3> {
    let mut path = Vec::with_capacity((knots.len() - 1) * steps + 1);
    for (i, pair) in knots.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        let entry = scale(sub(b, knots[i.saturating_sub(1)]), 0.45);
        let exit = scale(sub(knots[(i + 2).min(knots.len() - 1)], a), 0.45);
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let s = 1.0 - t;
            let bend = add(scale(entry, t * s * s), scale(exit, -s * t * t));
            path.push(add(mix(a, b, t * t * (3.0 - 2.0 * t)), bend));
        }
    }
    path.extend(knots.last().copied());
    path
}

#[derive(Clone, Copy)]
#[repr(usize)]
enum Tone {
    Ink,
    Bark,
    BarkLight,
    Silver,
    Slate,
    Shadow,
    Vein,
    Grass,
    GrassShade,
    Bell,
    BellShade,
    Petal,
}

const PALETTE: [V3; 12] = [
    [0.012, 0.014, 0.021],
    [0.080, 0.080, 0.097],
    [0.194, 0.197, 0.224],
    [0.720, 0.716, 0.780],
    [0.404, 0.419, 0.474],
    [0.121, 0.139, 0.185],
    [0.123, 0.134, 0.180],
    [0.288, 0.310, 0.367],
    [0.140, 0.155, 0.196],
    [0.392, 0.663, 0.862],
    [0.131, 0.265, 0.391],
    [0.548, 0.746, 0.883],
];

struct Patch {
    mesh: [MeshBuilder; PALETTE.len()],
    seed: u32,
    detail: f32,
}

impl Patch {
    fn tube(&mut self, tone: Tone, path: &[V3], radius: impl Fn(f32) -> f32, sides: u32) {
        geo::merge(
            &mut self.mesh[tone as usize].mesh,
            &sh::tube(path, radius, sides),
        );
    }

    fn face(&mut self, tone: Tone, points: [V3; 4], normal: V3) {
        let b = &mut self.mesh[tone as usize];
        let v = points.map(|p| b.vertex(p, normal));
        b.quad(v[0], v[1], v[2], v[3]);
    }

    fn line(&mut self, tone: Tone, a: V3, b: V3, across: V3, normal: V3) {
        self.face(
            tone,
            [
                sub(a, across),
                add(a, across),
                add(b, across),
                sub(b, across),
            ],
            normal,
        );
    }

    fn wood(&mut self, path: &[V3], radius: f32) {
        let taper = |t: f32| radius * (1.0 - 0.95 * t).powf(1.15);
        let rounded;
        let path = if path.len() > 2 {
            rounded = round_forks(path, if self.detail > 0.65 { 4 } else { 2 });
            &rounded
        } else {
            path
        };
        self.tube(Tone::Bark, path, taper, 8);
        if radius > 0.019 && self.detail > 0.65 {
            // Streaks follow the taper along the curvature, breaking at knots.
            for strand in 0..8 {
                let angle = strand as f32 * sh::TAU / 8.0;
                let mut grain = Vec::with_capacity(path.len());
                for (i, &p) in path.iter().enumerate() {
                    let t = i as f32 / (path.len() - 1) as f32;
                    let along = normalize(sub(
                        path[(i + 1).min(path.len() - 1)],
                        path[i.saturating_sub(1)],
                    ));
                    let side = normalize(cross(along, [0.0, 0.0, 1.0]));
                    let face = cross(along, side);
                    let twist = angle + (t * 22.0 + angle).sin() * 0.22;
                    let out = add(scale(side, twist.cos()), scale(face, twist.sin()));
                    grain.push(add(p, scale(out, taper(t) * 0.97)));
                }
                let tone = if strand % 2 == 0 {
                    Tone::BarkLight
                } else {
                    Tone::Ink
                };
                self.tube(tone, &grain, |t| taper(t) * 0.071, 3);
            }
        }
    }

    fn leaf(&mut self, root: V3, along: V3, length: f32, tone: Tone, id: u32) {
        let axis = normalize(along);
        let across = normalize(cross(axis, UP));
        let normal = cross(across, axis);
        let profile = [
            0.025, 0.30, 0.43, 0.37, 0.52, 0.43, 0.49, 0.33, 0.34, 0.14, 0.014,
        ];
        let point = |t: f32, s: f32| {
            let fold = t * (1.0 - t) * (0.25 - s.abs() * 0.37) - 0.29 * t.powi(3);
            add(
                root,
                scale(
                    add(add(scale(axis, t), scale(across, s)), scale(normal, fold)),
                    length,
                ),
            )
        };
        // Tiny flower petals read as a single folded shape at this scale.
        let detailed_leaf = self.detail > 0.65 && !matches!(tone, Tone::Petal);
        let steps = if detailed_leaf { 10 } else { 5 };
        for side in [-1.0, 1.0] {
            let offset = sh::range(self.seed, id, 11, 0.86, 1.08) * side;
            let half = if side < 0.0 && matches!(tone, Tone::Silver) {
                Tone::Slate
            } else {
                tone
            };
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let u = (i + 1) as f32 / steps as f32;
                let w = profile[i * 10 / steps] * 0.61 * offset;
                let z = profile[(i + 1) * 10 / steps] * 0.61 * offset;
                let inner = |t, w: f32| point(t, (w.abs() - 0.011).max(w.abs() * 0.4).copysign(w));
                self.face(
                    half,
                    [point(t, 0.0), inner(t, w), inner(u, z), point(u, 0.0)],
                    normal,
                );
                self.face(
                    Tone::Ink,
                    [inner(t, w), point(t, w), point(u, z), inner(u, z)],
                    normal,
                );
            }
            if detailed_leaf {
                let lift = scale(normal, length * 0.012);
                for i in 1..5 {
                    let t = i as f32 * 0.153;
                    let a = add(point(t, 0.0), lift);
                    let b = add(point(t + 0.17, 0.13 * offset * (1.05 - t)), lift);
                    self.line(Tone::Vein, a, b, scale(axis, length * 0.0035), normal);
                }
            }
        }
        let lift = scale(normal, length * 0.007);
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let u = (i + 1) as f32 / steps as f32;
            self.line(
                Tone::Vein,
                add(point(t, 0.0), lift),
                add(point(u, 0.0), lift),
                scale(across, length * 0.007),
                normal,
            );
        }
    }

    fn spray(&mut self, at: V3, angle: f32, size: f32, shaded: bool, id: u32) {
        let count = if self.detail > 0.65 { 5 } else { 4 };
        for i in 0..count {
            let a = angle + (i as f32 - 2.0) * 0.77 + sh::range(self.seed, id, i + 21, -0.15, 0.15);
            let d = radial(a, 0.47 - (i as f32 - 2.0).abs() * 0.26);
            let stem = add(at, scale(d, size * 0.28));
            self.wood(&[at, stem], size * 0.014);
            let length = size * sh::range(self.seed, id, i + 31, 0.74, 1.18);
            let tone = if shaded {
                Tone::Shadow
            } else if i == 0 || i == 4 {
                Tone::Slate
            } else {
                Tone::Silver
            };
            self.leaf(stem, d, length, tone, id + i);
        }
    }
}

// Paths radiate from a compact root crown. The low left sweep and rising
// right fork leave clear gaps above a secondary front crown.
const FRAME: [[V3; 5]; 5] = [
    [
        [0.02, 0.0, 0.08],
        [-0.16, 0.39, 0.08],
        [-0.47, 0.58, 0.09],
        [-0.91, 0.69, 0.11],
        [-1.39, 0.91, 0.15],
    ],
    [
        [0.03, 0.0, 0.05],
        [-0.12, 0.45, 0.08],
        [-0.04, 0.78, -0.03],
        [0.19, 1.02, -0.16],
        [0.54, 1.39, -0.32],
    ],
    [
        [-0.11, 0.33, 0.08],
        [-0.11, 0.52, 0.01],
        [-0.32, 0.87, -0.10],
        [-0.28, 1.12, -0.24],
        [-0.15, 1.37, -0.26],
    ],
    [
        [0.12, 0.0, 0.15],
        [0.27, 0.30, 0.44],
        [0.53, 0.40, 0.52],
        [0.68, 0.48, 0.48],
        [0.78, 0.61, 0.42],
    ],
    [
        [0.81, 0.0, 0.31],
        [1.01, 0.21, 0.39],
        [1.22, 0.29, 0.22],
        [1.37, 0.40, 0.18],
        [1.44, 0.47, 0.07],
    ],
];

fn crown(p: &mut Patch, count: u32) {
    for i in 0..count {
        let a = i as f32 * GOLDEN_ANGLE;
        let path = FRAME.get(i as usize).copied().unwrap_or_else(|| {
            core::array::from_fn(|j| scale(radial(a, 0.48 + 0.14 * j as f32), 0.18 * j as f32))
        });
        let radius = [0.092, 0.077, 0.040, 0.046, 0.031]
            .get(i as usize)
            .copied()
            .unwrap_or(0.023);
        p.wood(&path, radius);
        let size = if i < 3 { 0.325 } else { 0.258 };
        let heading = sub(path[4], path[3]);
        let angle = heading[2].atan2(heading[0]);
        p.spray(path[4], angle + 0.25, size, false, i * 19);
        for j in 1..5 {
            let at = mix(path[j - 1], path[j], 0.75);
            let turn = angle + j as f32 * GOLDEN_ANGLE;
            let lift = if j > 1 { 0.53 } else { 0.22 };
            let reach = if i < 3 { 0.31 } else { 0.19 };
            let end = add(at, scale(radial(turn, lift), reach));
            let bend = add(mix(at, end, 0.58), [0.0, -0.037, 0.0]);
            p.wood(&[at, bend, end], radius * 0.41 * (1.13 - 0.13 * j as f32));
            p.spray(
                end,
                turn,
                size * (0.69 + j as f32 * 0.072),
                j == 1,
                i * 31 + j as u32,
            );
            if p.detail > 0.65 && i < 5 && j >= 2 {
                let lower = add(end, scale(radial(turn + 0.8, -0.5), 0.12));
                p.wood(&[end, lower], 0.007);
                p.spray(lower, turn + 1.1, size * 0.65, true, i * 53 + j as u32);
            }
        }
    }
}

fn tuft(p: &mut Patch, base: V3, size: f32, id: u32) {
    let blades = if p.detail > 0.65 { 7 } else { 4 };
    for i in 0..blades {
        let angle = i as f32 * GOLDEN_ANGLE + sh::rnd(p.seed, id, 4) * sh::TAU;
        let height = size * sh::range(p.seed, id, i + 36, 0.72, 1.28);
        let outward = radial(angle, 0.0);
        let across = radial(angle + core::f32::consts::FRAC_PI_2, 0.0);
        let normal = normalize(add(UP, outward));
        let edge = |t: f32, side: f32| {
            let width = height * (1.0 - t).max(0.012).powf(0.75) * 0.068;
            let lean = scale(outward, height * (0.064 * t + 0.74 * t * t));
            let rise = height * (1.73 * t - 0.86 * t * t);
            add(
                add(add(base, lean), [0.0, rise, 0.0]),
                scale(across, width * side),
            )
        };
        for j in 0..8 {
            let t = j as f32 / 8.0;
            let u = (j + 1) as f32 / 8.0;
            p.face(
                Tone::Grass,
                [edge(t, -0.87), edge(t, 0.0), edge(u, 0.0), edge(u, -0.87)],
                normal,
            );
            p.face(
                Tone::GrassShade,
                [edge(t, 0.0), edge(t, 0.87), edge(u, 0.87), edge(u, 0.0)],
                normal,
            );
            for side in [-1.0, 1.0] {
                p.face(
                    Tone::Ink,
                    [
                        edge(t, side * 0.87),
                        edge(t, side),
                        edge(u, side),
                        edge(u, side * 0.87),
                    ],
                    normal,
                );
            }
        }
    }
}

fn bell(p: &mut Patch, origin: V3, height: f32, reach: f32, size: f32) {
    let crook = origin[0].signum();
    let stalk: [V3; 17] = core::array::from_fn(|i| {
        let t = i as f32 / 16.0;
        add(
            origin,
            [
                crook * reach * t.powf(1.8),
                height * (2.43 * t - 1.48 * t * t),
                0.055 * t,
            ],
        )
    });
    p.tube(Tone::Ink, &stalk, |t| size * (0.10 - 0.048 * t), 6);
    let rib: [V3; 17] = stalk.map(|a| add(a, [-crook * size * 0.022, 0.0, size * 0.057]));
    p.tube(Tone::BarkLight, &rib, |t| size * (0.043 - 0.025 * t), 3);
    let base = stalk[16];
    let point = |level: usize, a: f32| {
        let (y, r) = [
            (0.0, 0.22),
            (0.22, 0.49),
            (0.55, 0.60),
            (0.81, 0.79),
            (0.98, 1.1),
        ][level];
        let lobe = ((a * 5.0).cos() + 1.0) * 0.5;
        let r = r * (0.91 + lobe * 0.23 * y * y);
        add(
            base,
            scale(
                [r * a.cos(), -(y + lobe * 0.22 * y.powi(6)), r * a.sin()],
                size,
            ),
        )
    };
    for i in 0..30 {
        let a = i as f32 * sh::TAU / 30.0;
        let b = (i + 1) as f32 * sh::TAU / 30.0;
        let n = normalize(radial((a + b) * 0.5, 0.25));
        for j in 0..4 {
            let tone = match i % 6 {
                0 | 5 => Tone::Petal,
                1 | 4 => Tone::Bell,
                _ => Tone::BellShade,
            };
            p.face(
                tone,
                [point(j, a), point(j, b), point(j + 1, b), point(j + 1, a)],
                n,
            );
        }
        let lip = [point(4, a), point(4, b)];
        p.tube(Tone::Ink, &lip, |_| size * 0.045, 3);
    }
}

fn bud(p: &mut Patch, root: V3, h: f32, bend: f32, size: f32) {
    let path: [V3; 9] = core::array::from_fn(|i| {
        let t = i as f32 / 8.0;
        add(
            root,
            [bend * t * t, h * (2.26 * t - 1.29 * t * t), 0.02 * t],
        )
    });
    p.tube(Tone::BarkLight, &path, |t| size * (0.18 - 0.10 * t), 4);
    let axis = [bend * 0.25, -size, 0.008];
    let capsule = [
        path[8],
        add(path[8], scale(axis, 0.28)),
        add(path[8], scale(axis, 0.74)),
        add(path[8], axis),
    ];
    p.tube(
        Tone::BellShade,
        &capsule,
        |t| size * (0.09 + 0.23 * (t * core::f32::consts::PI).sin()),
        7,
    );
    let rib = capsule.map(|a| add(a, [0.0, 0.0, size * 0.10]));
    p.tube(
        Tone::Bell,
        &rib,
        |t| size * (t * core::f32::consts::PI).sin() * 0.17,
        4,
    );
}

fn undergrowth(p: &mut Patch, amount: f32) {
    let detail = p.detail;
    for i in 0..(63.0 * amount * detail).round() as u32 {
        let angle = i as f32 * GOLDEN_ANGLE;
        let radius = sh::range(p.seed, i, 49, 0.18, 1.0).sqrt();
        let base = [
            1.52 * radius * angle.cos(),
            0.008,
            0.83 * radius * angle.sin(),
        ];
        let size = sh::range(p.seed, i, 50, 0.29, 0.75);
        if i % 3 == 0 {
            tuft(p, base, size, i);
        } else {
            let top = add(base, scale(radial(angle, 1.9), size * 0.16));
            p.wood(&[base, top], 0.009);
            p.spray(top, angle, size * 0.50, i % 3 == 2, i * 47);
        }
    }
    let front = [
        ([-0.41, 0.009, 0.65], 0.56),
        ([0.23, 0.009, 0.81], 0.59),
        ([0.75, 0.009, 0.47], 0.63),
        ([1.04, 0.009, -0.11], 0.74),
        ([0.52, 0.009, -0.35], 0.81),
    ];
    for (i, &(base, height)) in front
        .iter()
        .take((front.len() as f32 * amount).round() as usize)
        .enumerate()
    {
        tuft(p, base, height, 90 + i as u32);
    }
    let bells = [
        ([0.50, 0.0, 0.17], 1.15, 0.31, 0.095),
        ([0.75, 0.0, 0.41], 0.92, 0.18, 0.077),
        ([0.83, 0.0, -0.30], 0.91, 0.29, 0.066),
        ([1.04, 0.0, 0.39], 0.72, 0.18, 0.058),
        ([-0.86, 0.0, 0.55], 0.67, 0.24, 0.080),
        ([-1.16, 0.0, 0.45], 0.51, 0.14, 0.057),
        ([-0.68, 0.0, 0.65], 0.48, 0.12, 0.064),
        ([0.35, 0.0, 0.03], 0.78, 0.19, 0.058),
    ];
    for &(root, h, reach, size) in bells.iter().take((8.0 * amount).round() as usize) {
        bell(p, root, h, reach, size);
        bud(
            p,
            add(root, [-0.045, 0.0, 0.036]),
            h * 0.72,
            reach * 0.42 * root[0].signum(),
            size * 0.73,
        );
    }
    for i in 0..(21.0 * amount * detail).round() as u32 {
        let a = i as f32 * GOLDEN_ANGLE;
        let r = sh::range(p.seed, i, 53, 0.49, 0.95);
        let x = a.cos() * r * 1.51;
        let z = a.sin() * r * 0.7 + 0.21;
        let h = sh::range(p.seed, i, 54, 0.08, 0.18);
        let center = [x, h, z];
        p.wood(&[[x, 0.0, z], center], 0.003);
        for j in 0..5 {
            p.leaf(
                center,
                radial(a + j as f32 * sh::TAU / 5.0, 0.17),
                h * 0.31,
                Tone::Petal,
                i + j,
            );
        }
    }
}

fn tint(reference: V3, chosen: V3, original: V3) -> V3 {
    core::array::from_fn(|i| (reference[i] + (chosen[i] - original[i]) * 0.65).clamp(0.003, 1.0))
}

fn make(values: &Values, seed: u32) -> Output {
    let mut patch = Patch {
        mesh: Default::default(),
        seed,
        detail: values.density().clamp(0.28, 1.0),
    };
    crown(
        &mut patch,
        values.f("stems").round().clamp(1.0, 16.0) as u32,
    );
    undergrowth(&mut patch, values.f("undergrowth").clamp(0.0, 1.0));
    let h = values.f("height") / 1.6;
    let width = values.f("spread") / super::shrubs::SPREAD;
    let leaf = values.color("color");
    let wood = values.color("wood");
    let mut parts = Vec::with_capacity(PALETTE.len());
    for (i, builder) in patch.mesh.into_iter().enumerate() {
        let mut mesh = builder.finish();
        if mesh.indices.is_empty() {
            continue;
        }
        for p in &mut mesh.vertices {
            p[1] = p[1].max(0.001);
        }
        sh::fix_winding(&mut mesh);
        geo::transform(&mut mesh, [width, h, width], [0.0; 3]);
        let color = match i {
            1..=2 => tint(PALETTE[i], wood, super::shrubs::WOOD),
            3..=8 => tint(PALETTE[i], leaf, super::shrubs::LEAF),
            _ => PALETTE[i],
        };
        let part = match i {
            9 | 11 => Part::surfaced(
                mesh,
                evani_procedural::surface::presets::GLOW_BULB_WHITE
                    .variant(0)
                    .extras(0)
                    .set_colour(0, color)
                    .number(0, 0.10),
            ),
            _ => Part::new(mesh, color).material("stone"),
        };
        parts.push(part);
    }
    Output::Parts(parts)
}
