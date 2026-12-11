// evani-block mod: feature = "trees-hedgerows"
//! A hedgerow with veteran trees, in Gothic Hand-Drawn (WK16).

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::presets;
use evani_procedural::{
    AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, REALISM, Values, shapes as sh,
};

pub const STYLE: &str = "WK16";
pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[REALISM, STYLE]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == STYLE {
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

type V3 = [f32; 3];
const UP: V3 = [0.0, 1.0, 0.0];
const CHARCOAL: V3 = [0.067, 0.073, 0.082];
const BARK: [V3; 4] = [
    [0.026, 0.029, 0.037],
    [0.070, 0.077, 0.094],
    [0.155, 0.163, 0.184],
    [0.260, 0.277, 0.303],
];
const LEAVES: [V3; 5] = [
    [0.044, 0.053, 0.070],
    [0.085, 0.104, 0.133],
    [0.202, 0.234, 0.282],
    [0.408, 0.457, 0.525],
    [0.695, 0.731, 0.797],
];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    a.map(|v| v * k)
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn mix(a: V3, b: V3, t: f32) -> V3 {
    add(a, mul(sub(b, a), t))
}

fn rand(seed: u32, n: u32) -> f32 {
    sh::range(seed, n, 143, 0.0, 1.0)
}

fn direction(angle: f32, rise: f32) -> V3 {
    [angle.cos(), rise, angle.sin()]
}

fn curve(points: [V3; 4], t: f32) -> V3 {
    let [a, b, c, d] = points;
    mix(
        mix(mix(a, b, t), mix(b, c, t), t),
        mix(mix(b, c, t), mix(c, d, t), t),
        t,
    )
}

#[derive(Default)]
struct Hedge {
    twig: Mesh,
    bark: [MeshBuilder; 4],
    leaf: [MeshBuilder; 5],
    stone: [Mesh; 3],
    bell: [MeshBuilder; 2],
}

fn twig(mesh: &mut Mesh, path: &[V3], radius: f32, sides: u32) {
    geo::merge(mesh, &sh::tube(path, |t| radius * (1.0 - 0.96 * t), sides));
}

/// A fluted branch with longitudinal bands of ink and exposed bark.
fn timber(bark: &mut [MeshBuilder; 4], points: [V3; 4], radius: f32, seed: u32, large: bool) {
    let sides = if large { 42 } else { 12 };
    let steps = if large { 16 } else { 6 };
    let vertex = |row: u32, col: u32| {
        let t = row as f32 / steps as f32;
        let p = curve(points, t);
        let axis = normalize(sub(
            curve(points, (t + 0.01).min(1.0)),
            curve(points, (t - 0.01).max(0.0)),
        ));
        let side = normalize(cross(axis, [0.0, 0.0, 1.0]));
        let across = cross(axis, side);
        let u = col as f32 / sides as f32 * sh::TAU;
        let a = u + 0.80 * t + 0.20 * (t * 13.0 + 1.4 * u).sin() * t.sin();
        let wave = (a * 5.0 + t * 7.0).sin();
        let cut = if col.is_multiple_of(3) { 0.83 } else { 1.0 };
        let flare = 1.0 + 0.42 * (1.0 - t).powi(8);
        let r = radius * (1.0 - 0.976 * t).powf(1.08) * (1.0 + 0.12 * wave) * cut * flare;
        let normal = add(mul(side, a.cos()), mul(across, a.sin()));
        (add(p, mul(normal, r)), normal)
    };
    for col in 0..sides {
        let next = (col + 1) % sides;
        for row in 0..steps {
            let lift = rand(seed ^ (row / 4), col * 19 + row / 2);
            let tone = if next % 3 == 0 {
                0
            } else {
                1 + (lift * 3.0) as usize
            };
            let b = &mut bark[tone];
            let [a, d, c, e] =
                [(row, col), (row, next), (row + 1, next), (row + 1, col)].map(|(r, s)| {
                    let (p, n) = vertex(r, s);
                    b.vertex(p, n)
                });
            b.quad(a, d, c, e);
        }
    }
}

enum Blade {
    Interior,
    Small,
    Lobed,
    Grass,
}

/// Two faces around a raised midrib. The silhouette is simpler on inner
/// foliage, where the leaves overlap, and broader on the exposed sprays.
fn blade(b: &mut MeshBuilder, base: V3, heading: V3, face: V3, length: f32, shape: Blade) {
    let along = normalize(heading);
    let side = normalize(cross(face, along));
    let normal = cross(along, side);
    let stations: &[(f32, f32)] = match shape {
        Blade::Interior => &[(0.29, 0.44), (0.69, 0.36)],
        Blade::Small => &[(0.22, 0.25), (0.43, 0.15), (0.57, 0.31), (0.78, 0.13)],
        Blade::Lobed => &[
            (0.12, 0.26),
            (0.29, 0.15),
            (0.36, 0.39),
            (0.56, 0.19),
            (0.64, 0.28),
            (0.81, 0.10),
        ],
        Blade::Grass => &[(0.24, 0.034), (0.52, 0.047), (0.77, 0.028)],
    };
    for sign in [1.0, -1.0] {
        let middle = b.vertex(
            add(
                add(base, mul(along, length * 0.46)),
                mul(normal, length * 0.046),
            ),
            mul(normal, sign),
        );
        let first = b.vertex(base, mul(normal, sign));
        for &(t, width) in stations {
            let p = add(base, mul(along, t * length));
            let edge = add(p, mul(normal, -length * 0.20 * t * t));
            b.vertex(
                add(edge, mul(side, -length * width)),
                mul(normalize(sub(normal, mul(side, 0.42))), sign),
            );
            b.vertex(
                add(edge, mul(side, length * width)),
                mul(normalize(add(normal, mul(side, 0.42))), sign),
            );
        }
        let tip = b.vertex(
            add(add(base, mul(along, length)), mul(normal, -length * 0.18)),
            mul(normal, sign),
        );
        let mut tri = |a, c, d| {
            if sign > 0.0 {
                b.tri(a, d, c);
            } else {
                b.tri(a, c, d);
            }
        };
        tri(first, middle, first + 1);
        tri(first, first + 2, middle);
        for row in 0..(stations.len() as u32 - 1) {
            let a = first + 1 + row * 2;
            tri(a, middle, a + 2);
            tri(a + 1, a + 3, middle);
        }
        tri(tip - 2, middle, tip);
        tri(tip - 1, tip, middle);
    }
}

fn spray(h: &mut Hedge, base: V3, size: f32, tone: usize, seed: u32, count: u32) {
    let heading = rand(seed, 0) * sh::TAU;
    let reach = mul(direction(heading, 0.24), size * 0.74);
    let end = add(base, reach);
    if tone >= 2 {
        twig(
            &mut h.twig,
            &[base, mix(base, end, 0.45), end],
            size * 0.023,
            3,
        );
    }
    for i in 0..count {
        let t = (i + 1) as f32 / count as f32;
        let angle =
            heading + (rand(seed, i + 30) - 0.5) * 0.55 + if i % 2 == 0 { 0.97 } else { -0.97 };
        let pitch = (rand(seed, i + 10) - 0.70) * 1.50;
        let face = add(
            UP,
            mul(
                direction(angle + 1.0, 0.0),
                (rand(seed, i + 20) - 0.5) * 1.83,
            ),
        );
        let leaf_tone = (tone + usize::from(rand(seed, i + 75) > 0.78)).min(4);
        let length = size * (0.89 + rand(seed, i + 50) * 0.54) * (1.15 - t * 0.37);
        blade(
            &mut h.leaf[leaf_tone],
            mix(base, end, t),
            direction(angle, pitch),
            face,
            length,
            if leaf_tone >= 3 {
                Blade::Lobed
            } else {
                Blade::Small
            },
        );
    }
}

fn veteran(h: &mut Hedge, at: V3, height: f32, radius: f32, lean: f32, density: f32, seed: u32) {
    let top = [
        at,
        add(at, [-lean * 0.87, height * 0.27, 0.19]),
        add(at, [lean * 0.49, height * 0.71, -0.20]),
        add(at, [lean, height, -0.29]),
    ];
    timber(&mut h.bark, top, radius, seed, true);
    for i in 0..7 {
        let angle = i as f32 * sh::TAU / 7.0 + rand(seed, i) * 0.55;
        let reach = radius * (2.1 + 1.8 * rand(seed, i + 20));
        let root = mul(direction(angle, 0.0), reach);
        let end = add(at, add(root, [0.0, 0.016, 0.0]));
        timber(
            &mut h.bark,
            [
                curve(top, 0.13),
                add(at, mul(root, 0.24)),
                add(end, [0.0, 0.045, 0.0]),
                end,
            ],
            radius * 0.48,
            seed ^ i,
            false,
        );
    }
    for i in 0..8 {
        let t = 0.37 + i as f32 * 0.084;
        let base = curve(top, t);
        let angle = i as f32 * 2.40 + 2.2 + 0.38 * rand(seed, 50 + i);
        let out = mul(direction(angle, 0.0), height * (0.47 - 0.2 * t));
        let branch = [
            base,
            add(base, add(mul(out, 0.30), [0.0, height * 0.13, 0.0])),
            add(base, add(mul(out, 0.74), [0.0, -height * 0.015, 0.0])),
            add(
                base,
                add(out, [0.0, height * (0.10 + rand(seed, i + 91) * 0.09), 0.0]),
            ),
        ];
        timber(
            &mut h.bark,
            branch,
            radius * (0.57 - 0.38 * t),
            seed ^ (i + 70),
            false,
        );
        for j in 0..4 {
            let from = curve(branch, 0.43 + j as f32 * 0.17);
            let a = angle + if j % 2 == 0 { 0.8 } else { -0.78 };
            let spread = height * (0.084 + rand(seed, i * 7 + j + 99) * 0.067);
            let tip = add(
                from,
                mul(direction(a, 0.55 + rand(seed, i + j) * 0.5), spread),
            );
            let elbow = add(mix(from, tip, 0.52), [0.0, -spread * 0.15, 0.0]);
            twig(&mut h.twig, &[from, elbow, tip], radius * 0.103, 5);
            let k = seed.wrapping_add(i * 83 + j * 17);
            let tone = if j >= 2 { 3 } else { 2 };
            spray(
                h,
                tip,
                0.13 + 0.083 * height,
                tone,
                k,
                (3.0 + density) as u32,
            );
            if density > 0.5 {
                spray(h, elbow, 0.10 + 0.070 * height, tone - 1, k ^ 8382, 3);
            }
        }
    }
}

fn thicket(h: &mut Hedge, at: V3, height: f32, spread: f32, density: f32, seed: u32, low: bool) {
    let stems = if low { 3 } else { (5.0 + 2.0 * density) as u32 };
    for i in 0..stems {
        let angle = i as f32 * 2.40 + rand(seed, i) * 0.85;
        let reach = spread * (0.36 + rand(seed, i + 13) * 0.69);
        let rise = height * (0.38 + rand(seed, i + 26) * 0.66);
        let crown = add(at, mul(direction(angle, rise / reach), reach));
        let knee = add(mix(at, crown, 0.61), [0.0, -rise * 0.14, 0.0]);
        twig(
            &mut h.twig,
            &[at, knee, crown],
            if low { 0.007 } else { 0.014 },
            4,
        );
        // Dark, overlapping shade leaves directly along the stems fill
        // the gaps between sprays without a solid canopy shell.
        if !low {
            for j in 0..7 {
                let t = 0.23 + j as f32 * 0.10;
                let base = if t < 0.60 {
                    mix(at, knee, t / 0.60)
                } else {
                    mix(knee, crown, (t - 0.60) / 0.40)
                };
                let a = angle + j as f32 * 2.40;
                let tilt = rand(seed ^ i, j + 12);
                let f = direction(a, 0.85);
                let d = direction(a + 0.66, 0.26 - 0.88 * tilt);
                let tint = usize::from(j > 2) + usize::from(tilt > 0.79);
                blade(
                    &mut h.leaf[tint],
                    base,
                    d,
                    f,
                    spread * (0.53 + 0.36 * tilt),
                    Blade::Interior,
                );
            }
        }
        for k in 0..if low { 2 } else { 3 } {
            let start = mix(knee, crown, 0.30 + k as f32 * 0.32);
            let pale = rand(seed, i * 41 + k + 17);
            let tone = if low || k == 2 {
                2 + usize::from(pale > 0.55)
            } else {
                usize::from(pale > 0.45)
            };
            let size = (0.12 + 0.20 * spread + 0.065 * pale) * if low { 0.79 } else { 1.0 };
            spray(h, start, size, tone, seed.wrapping_add(i * 29 + k * 113), 3);
        }
    }
}

fn bluebell(h: &mut Hedge, base: V3, height: f32, angle: f32) {
    let lean = direction(angle, 0.0);
    let lip = add(
        base,
        add([0.0, height * 0.86, 0.0], mul(lean, height * 0.40)),
    );
    let hook = [
        base,
        add(base, [0.0, height * 0.74, 0.0]),
        add(
            lip,
            add([0.0, height * 0.58, 0.0], mul(lean, -height * 0.20)),
        ),
        lip,
    ];
    let stem: [V3; 7] = std::array::from_fn(|i| curve(hook, i as f32 / 6.0));
    twig(&mut h.twig, &stem, height * 0.016, 4);
    let size = height * 0.20;
    let rings = [(0.0, 0.10), (0.25, 0.31), (0.68, 0.38), (1.0, 0.70)];
    for row in 0..rings.len() - 1 {
        let b = &mut h.bell[usize::from(row == 2)];
        for j in 0..15 {
            let [a, d, c, e] =
                [(row, j), (row, j + 1), (row + 1, j + 1), (row + 1, j)].map(|(r, k)| {
                    let (t, radius) = rings[r];
                    let a = (k % 15) as f32 * sh::TAU / 15.0;
                    let n = direction(a, 0.0);
                    let scallop = 1.0 + 0.25 * (5.0 * a).cos() * t * t;
                    let p = add(
                        lip,
                        add(
                            mul(n, radius * size * scallop),
                            [0.0, -t * size * scallop, 0.0],
                        ),
                    );
                    b.vertex(p, normalize(add(n, [0.0, -t * 0.32, 0.0])))
                });
            b.quad(a, d, c, e);
        }
    }
}

fn ground(h: &mut Hedge, growth: f32, density: f32, seed: u32) {
    let sites = (27.0 * growth) as u32;
    for i in 0..sites {
        let f = i as f32 / sites.saturating_sub(1).max(1) as f32;
        let x = -3.58 + 7.20 * f + (rand(seed, i) - 0.5) * 0.23;
        let z = 0.41 + 0.30 * rand(seed, i + 70);
        let base = [x, 0.0, z];
        let id = seed.wrapping_add(i * 1367);
        thicket(
            h,
            base,
            0.25 + 0.16 * rand(seed, i + 51),
            0.20,
            density * 0.36,
            id,
            true,
        );
        for j in 0..5 {
            let angle = j as f32 * 2.40 + rand(id, j);
            let len = 0.22 + 0.31 * rand(id, j + 95);
            blade(
                &mut h.leaf[j as usize % 3],
                base,
                direction(angle, 1.6),
                add(UP, direction(angle - 1.1, 0.0)),
                len,
                Blade::Grass,
            );
        }
        if i % 5 <= 1 {
            for j in 0..3 {
                let offset = mul(direction(j as f32 * 2.40, 0.0), 0.085);
                bluebell(
                    h,
                    add(base, offset),
                    0.29 + 0.24 * rand(id, j + 183),
                    rand(id, j) * sh::TAU,
                );
            }
        }
        if i % 6 == 0 {
            let mut rock = sh::icosphere(1);
            for (j, v) in rock.vertices.iter_mut().enumerate() {
                let k = 0.84 + 0.17 * rand(id, j as u32);
                v[..3].iter_mut().for_each(|p| *p *= k);
            }
            geo::transform(
                &mut rock,
                [0.21 + rand(id, 12) * 0.15, 0.17 + rand(id, 14) * 0.14, 0.18],
                [x, 0.035, z + 0.13],
            );
            geo::merge(&mut h.stone[i as usize / 6 % 3], &rock);
        }
    }
}

fn make(values: &Values, seed: u32) -> Output {
    let density = values.density().clamp(0.30, 1.0);
    let mut h = Hedge::default();
    for i in 0..12 {
        let f = i as f32 / 11.0;
        let x = -3.42 + 7.04 * f + (rand(seed, i) - 0.5) * 0.16;
        let z = -0.11 + 0.36 * rand(seed, i + 31) - 0.25 * f;
        let height = 1.13 + 0.41 * rand(seed, i + 73) + 0.18 * (f * 12.0).sin();
        thicket(
            &mut h,
            [x, 0.0, z],
            height,
            0.52 + 0.13 * rand(seed, i + 88),
            density,
            seed.wrapping_add(i * 561),
            false,
        );
    }
    for (i, (x, z, height, radius, lean)) in [
        (-2.97, 0.57, 2.78, 0.248, 0.83),
        (-0.64, 0.42, 1.68, 0.104, 0.45),
        (1.24, 0.27, 2.08, 0.142, 0.47),
        (2.97, 0.26, 1.32, 0.097, 0.32),
    ]
    .into_iter()
    .enumerate()
    {
        veteran(
            &mut h,
            [x, -0.014, z],
            height,
            radius,
            lean,
            density,
            seed.wrapping_add(1311 + i as u32 * 293),
        );
    }
    ground(&mut h, values.f("undergrowth"), density, seed ^ 3313);

    let scale = [
        values.f("length") / crate::hedgerows::LENGTH,
        values.f("height") / crate::hedgerows::HEIGHT,
        values.f("width") / crate::hedgerows::WIDTH,
    ];
    let mut output = Vec::new();
    let mut matte = |mut m: Mesh, colour| {
        if !m.indices.is_empty() {
            geo::transform(&mut m, scale, [0.0; 3]);
            output.push(Part::new(m, colour).material("stone"));
        }
    };
    matte(h.twig, CHARCOAL);
    for (mesh, tint) in h
        .bark
        .into_iter()
        .zip(BARK)
        .chain(h.leaf.into_iter().zip(LEAVES))
    {
        matte(mesh.finish(), tint);
    }
    for (mesh, tint) in h.stone.into_iter().zip([BARK[2], BARK[3], BARK[3]]) {
        matte(mesh, tint);
    }
    for (mesh, (tint, intensity)) in h
        .bell
        .into_iter()
        .zip([([0.24, 0.48, 0.83], 0.085), ([0.50, 0.76, 1.0], 0.12)])
    {
        let mut mesh = mesh.finish();
        if !mesh.indices.is_empty() {
            geo::transform(&mut mesh, scale, [0.0; 3]);
            let surface = presets::GLOW_BULB_WHITE
                .variant(0)
                .extras(0)
                .set_colour(0, tint)
                .number(0, intensity);
            output.push(Part::surfaced(mesh, surface));
        }
    }
    Output::Parts(output)
}
