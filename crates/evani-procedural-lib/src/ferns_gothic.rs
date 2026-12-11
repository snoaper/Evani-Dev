// evani-block mod: feature = "vegetation-ferns"
//! Gothic hand-drawn fern: layered fronds, scalloped pinnae and fiddleheads.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, shapes as sh};
use std::f32::consts::{PI, TAU};

const GOTHIC: &str = "WK16";
const UP: Vec3 = [0.0, 1.0, 0.0];
type Vec3 = [f32; 3];

pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, GOTHIC]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset { make, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn mul(v: Vec3, k: f32) -> Vec3 {
    v.map(|x| x * k)
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    add(a, mul(sub(b, a), t))
}

#[derive(Clone, Copy)]
struct Frond {
    yaw: f32,
    reach: f32,
    crest: f32,
    tip: f32,
    roll: f32,
    width: f32,
    wash: usize,
}

impl Frond {
    const fn new(yaw: f32, reach: f32, crest: f32, tip: f32, roll: f32, width: f32, wash: usize) -> Self {
        Self { yaw, reach, crest, tip, roll, width, wash }
    }

    fn axis(self) -> Vec3 {
        [self.yaw.cos(), 0.0, self.yaw.sin()]
    }

    fn point(self, t: f32) -> Vec3 {
        let axis = self.axis();
        let reach = 0.05 + self.reach * t.powf(1.48);
        let lift = self.crest * (t * PI * 0.5).sin() + (self.tip - self.crest) * t.powi(4);
        add(add(mul(axis, reach), [0.0, 0.01 + lift, 0.0]), mul(cross(axis, UP), 0.11 * t.powi(3)))
    }
}

// Different generations fill one crown. The older blades bend toward the
// floor, the younger ones stand up, and the rear blades read in slate.
const CROWN: [Frond; 10] = [
    Frond::new(-0.15, 0.75, 1.61, 1.54, 1.03, 0.34, 0),
    Frond::new(2.93, 1.11, 1.38, 1.00, -1.02, 0.35, 0),
    Frond::new(0.24, 1.10, 1.13, 0.60, 1.07, 0.33, 0),
    Frond::new(2.42, 0.98, 0.99, 0.28, -0.91, 0.34, 0),
    Frond::new(0.77, 0.87, 0.84, 0.16, 0.97, 0.32, 0),
    Frond::new(-2.01, 0.88, 1.29, 1.10, 0.38, 0.25, 1),
    Frond::new(-2.99, 1.12, 0.95, 0.54, -0.72, 0.27, 1),
    Frond::new(-0.56, 1.04, 1.13, 0.92, 0.59, 0.25, 1),
    Frond::new(1.82, 0.63, 0.43, 0.14, -0.72, 0.26, 2),
    Frond::new(-1.27, 0.69, 0.95, 0.73, 0.47, 0.26, 2),
];

const YOUNG_FRONDS: [Frond; 6] = [
    Frond::new(2.87, 0.64, 0.55, 0.21, -0.75, 0.24, 2),
    Frond::new(0.34, 0.71, 0.56, 0.25, 0.80, 0.24, 2),
    Frond::new(1.09, 0.55, 0.32, 0.11, 0.58, 0.18, 1),
    Frond::new(2.05, 0.58, 0.41, 0.13, -0.67, 0.20, 2),
    Frond::new(-2.67, 0.78, 0.99, 0.58, -0.61, 0.24, 2),
    Frond::new(-0.88, 0.72, 0.94, 0.55, 0.65, 0.23, 2),
];

#[derive(Default)]
struct Fern {
    lamina: [MeshBuilder; 6],
    underside: MeshBuilder,
    ink: MeshBuilder,
    veins: MeshBuilder,
    stipes: Mesh,
    rachis: Mesh,
    coil: Mesh,
}

struct Pinna {
    base: Vec3,
    along: Vec3,
    sweep: Vec3,
    across: Vec3,
    normal: Vec3,
    width: f32,
    curl: f32,
}

impl Pinna {
    fn sample(&self, t: f32, side: f32, width: f32) -> Vec3 {
        let axis = add(mul(self.along, t), mul(self.sweep, t * t));
        let center = add(add(self.base, axis), mul(self.normal, self.curl * t * (1.0 - 1.65 * t)));
        let cup = -self.width * width * side.abs() * 0.17;
        add(add(center, mul(self.across, self.width * width * side)), mul(self.normal, cup))
    }

    fn profile(t: f32) -> f32 {
        (0.32 + 1.05 * (PI * t).sin().powf(0.72)) * (1.0 - t).powf(0.62)
    }

    fn draw(&self, fern: &mut Fern, wash: usize, rows: u32) {
        let mut last = [0; 6];
        for i in 0..rows {
            let t = i as f32 / rows as f32;
            let width = Self::profile(t);
            let tooth = [0.84, 1.09, 0.74][i as usize % 3];
            let left = self.sample(t, -1.0, width * tooth);
            let mid = self.sample(t, 0.0, width);
            let right = self.sample(t, 1.0, width * (tooth * 0.85 + 0.19));
            let down = mul(self.normal, -self.width * 0.06);
            let row = [
                fern.lamina[wash * 2].vertex(left, self.normal),
                fern.lamina[wash * 2].vertex(mid, self.normal),
                fern.lamina[wash * 2 + 1].vertex(mid, self.normal),
                fern.lamina[wash * 2 + 1].vertex(right, self.normal),
                fern.underside.vertex(add(left, down), mul(self.normal, -1.0)),
                fern.underside.vertex(add(right, down), mul(self.normal, -1.0)),
            ];
            if i > 0 {
                fern.lamina[wash * 2].quad(last[0], row[0], row[1], last[1]);
                fern.lamina[wash * 2 + 1].quad(last[2], row[2], row[3], last[3]);
                fern.underside.quad(last[4], last[5], row[5], row[4]);
            }
            last = row;
        }
        let tip = self.sample(1.0, 0.0, 0.0);
        let left_tip = fern.lamina[wash * 2].vertex(tip, self.normal);
        let right_tip = fern.lamina[wash * 2 + 1].vertex(tip, self.normal);
        let bottom_tip = fern.underside.vertex(tip, mul(self.normal, -1.0));
        fern.lamina[wash * 2].tri(last[0], left_tip, last[1]);
        fern.lamina[wash * 2 + 1].tri(last[2], right_tip, last[3]);
        fern.underside.tri(last[4], last[5], bottom_tip);

        // Fine veins are part of the mesh so close-up views keep their ink.
        if rows > 9 {
            for i in 0..6 {
                let t = 0.11 + 0.12 * i as f32;
                let end = t + 0.105;
                let mid = self.sample(t, 0.0, 0.0);
                for side in [-1.0, 1.0] {
                    let edge = self.sample(end, side * 0.70, Self::profile(end) * 0.72);
                    stroke(&mut fern.ink, mid, edge, self.normal, self.width * 0.015);
                }
                let next = self.sample(t + 0.12, 0.0, 0.0);
                stroke(&mut fern.veins, mid, next, self.normal, self.width * 0.037);
            }
        }
    }
}

fn stroke(mesh: &mut MeshBuilder, start: Vec3, end: Vec3, normal: Vec3, width: f32) {
    let offset = mul(normal, width * 1.25);
    let side = mul(normalize(cross(normal, sub(end, start))), width);
    let a = mesh.vertex(add(sub(start, side), offset), normal);
    let b = mesh.vertex(add(sub(end, mul(side, 0.25)), offset), normal);
    let c = mesh.vertex(add(add(end, mul(side, 0.25)), offset), normal);
    let d = mesh.vertex(add(add(start, side), offset), normal);
    mesh.quad(a, b, c, d);
}

fn frond(fern: &mut Fern, frame: Frond, seed: u32, rows: u32, pairs: u32) {
    let path: Vec<Vec3> = (0..=24).map(|i| frame.point(i as f32 / 24.0)).collect();
    let taper = |t: f32| (0.010 + 0.003 * frame.crest) * (1.0 - t).powf(0.72) + 0.0007;
    geo::merge(&mut fern.stipes, &sh::tube(&path, taper, 6));
    if frame.wash == 0 {
        let sheen: Vec<Vec3> = path.iter().enumerate().skip(5).map(|(i, &p)| {
            add(p, mul([-0.15, 0.40, 0.92], taper(i as f32 / 24.0) * 0.98))
        }).collect();
        geo::merge(&mut fern.rachis, &sh::tube(&sheen, |t| 0.0022 * (1.0 - t) + 0.0003, 4));
    }
    for i in 0..pairs * 2 {
        let t = 0.16 + 0.80 * i as f32 / (pairs * 2) as f32;
        let q = (t - 0.16) / 0.84;
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let root = frame.point(t);
        let tangent = normalize(sub(frame.point(t + 0.01), root));
        let level = normalize(cross(tangent, UP));
        let roll = frame.roll * (0.85 + 0.24 * q);
        let across = add(mul(level, roll.cos()), mul(cross(tangent, level), roll.sin()));
        let normal = normalize(cross(across, tangent));
        let length = frame.width * (0.27 + 1.36 * q.sqrt()) * (1.0 - q).powf(0.68) * sh::range(seed, i, 3, 0.91, 1.09);
        let along = mul(add(mul(across, side * 0.88), mul(tangent, 0.12 + 0.13 * q)), length);
        let pinna = Pinna {
            base: root,
            along,
            sweep: mul(tangent, length * (0.38 + 0.16 * q)),
            across: normalize(cross(normal, along)),
            normal,
            width: length * 0.25,
            curl: length * sh::range(seed, i, 5, 0.18, 0.38),
        };
        pinna.draw(fern, frame.wash, rows);
    }
    let base = frame.point(0.935);
    let along = sub(frame.point(1.025), base);
    let across = normalize(cross(UP, along));
    let normal = normalize(cross(along, across));
    Pinna { base, along, sweep: [0.0; 3], across, normal, width: frame.width * 0.066, curl: 0.025 }.draw(fern, frame.wash, rows);
}

fn fiddlehead(fern: &mut Fern, center: Vec3, radius: f32, angle: f32) {
    let across = [angle.cos(), 0.0, angle.sin()];
    let normal = cross(across, UP);
    let start = sub(center, mul(across, radius));
    let foot = [center[0] * 0.35, 0.012, center[2] * 0.35];
    let mut path: Vec<Vec3> = (0..18).map(|i| {
        let t = i as f32 / 18.0;
        let mut p = mix(foot, start, t.powf(0.68));
        p[1] = foot[1] + (start[1] - foot[1]) * t;
        sub(p, mul(across, radius * 0.83 * (PI * t).sin()))
    }).collect();
    let coil: Vec<Vec3> = (0..=38).map(|i| {
        let t = i as f32 / 38.0;
        let theta = PI - TAU * 1.39 * t;
        let r = radius * (1.0 - 0.96 * t);
        add(add(center, mul(across, r * theta.cos())), [0.0, r * theta.sin(), 0.0])
    }).collect();
    path.extend(&coil);
    geo::merge(&mut fern.stipes, &sh::tube(&path, |t| radius * (0.12 + 0.10 * t), 8));
    let raised: Vec<Vec3> = coil.iter().map(|p| add(*p, mul(normal, radius * 0.20))).collect();
    geo::merge(&mut fern.coil, &sh::tube(&raised, |t| radius * (0.11 - 0.05 * t), 6));
    for i in (0..31).step_by(2) {
        let p = raised[i];
        let arm = sub(p, center);
        let size = radius * (0.37 - 0.17 * i as f32 / 31.0);
        let root = add(p, mul(normal, radius * 0.09));
        let along = add(mul(normalize(arm), size * 0.62), mul(sub(raised[i + 1], p), 1.5));
        Pinna {
            base: root,
            along,
            sweep: [0.0; 3],
            across: normalize(cross(normal, along)),
            normal,
            width: size * 0.64,
            curl: size * 0.17,
        }.draw(fern, 1, 6);
        stroke(&mut fern.veins, root, add(root, mul(along, 0.72)), normal, size * 0.036);
    }
}

fn make(values: &Values, seed: u32) -> Output {
    let mut fern = Fern::default();
    let count = values.f("fronds").round() as usize;
    for i in 0..count {
        let n = i as u32;
        let frame = if let Some(frame) = CROWN.get(i) {
            *frame
        } else {
            let yaw = n as f32 * 2.399_963;
            Frond::new(yaw, sh::range(seed, n, 3, 0.45, 0.83), 0.55, 0.22, yaw.sin() * 0.5, 0.17, 2)
        };
        let variation = sh::range(seed, n, 1, -0.045, 0.045);
        let frame = Frond { yaw: frame.yaw + variation, crest: frame.crest * (1.0 + variation), ..frame };
        let (rows, pairs) = if i < 5 { (19, 13) } else if i < CROWN.len() { (13, 11) } else { (7, 8) };
        frond(&mut fern, frame, seed.wrapping_add(n), rows, pairs);
    }
    for (i, &frame) in YOUNG_FRONDS.iter().take(count.div_ceil(2)).enumerate() {
        frond(&mut fern, frame, seed.wrapping_add(100 + i as u32), 10, 9);
    }
    for (center, radius, yaw) in [
        ([0.07, 1.34, 0.14], 0.084, 0.12),
        ([-0.22, 0.98, 0.16], 0.055, -0.26),
        ([0.09, 0.84, 0.36], 0.047, 0.35),
        ([0.30, 0.63, 0.48], 0.059, 0.06),
        ([0.15, 0.48, 0.57], 0.034, -0.33),
    ] {
        fiddlehead(&mut fern, center, radius, yaw);
    }

    let palette = [
        [0.60, 0.62, 0.68], [0.45, 0.48, 0.55],
        [0.18, 0.22, 0.29], [0.12, 0.15, 0.21],
        [0.066, 0.083, 0.121], [0.033, 0.048, 0.075],
    ];
    let color = values.color("color");
    let scale = values.f("size") / 0.8;
    let mut parts = Vec::new();
    for (builder, tone) in fern.lamina.into_iter().zip(palette) {
        let mut mesh = builder.finish();
        geo::smooth_normals(&mut mesh);
        let tone = std::array::from_fn(|i| (tone[i] + 0.36 * (color[i] - [0.1, 0.27, 0.05][i])).clamp(0.009, 1.0));
        parts.push(Part::new(mesh, tone).material("stone"));
    }
    parts.extend([
        Part::new(fern.underside.finish(), [0.046, 0.060, 0.092]).material("stone"),
        Part::new(fern.ink.finish(), [0.040, 0.053, 0.077]).material("stone"),
        Part::new(fern.veins.finish(), [0.27, 0.31, 0.39]).material("stone"),
        Part::new(fern.stipes, [0.11, 0.14, 0.19]).material("stone"),
        Part::new(fern.rachis, [0.32, 0.36, 0.44]).material("stone"),
        Part::new(fern.coil, [0.38, 0.43, 0.54]).material("stone"),
    ]);
    for part in &mut parts {
        for vertex in &mut part.mesh.vertices {
            vertex[..3].iter_mut().for_each(|p| *p *= scale);
        }
    }
    Output::Parts(parts)
}
