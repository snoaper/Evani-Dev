//! Continuous grazed turf. Each specimen is a stand of single, paired
//! and folded blades, not a few shoots around a shared stalk. Its irregular
//! perimeter overlaps adjacent stands. Each stand uses two leaf pigments.
use super::botany::{Form, blade, bough, leaf};
use super::*;

const FORMS: usize = 18;
const DIAMETER: f32 = 0.44;
const SPACING: f32 = 0.287;
const ROW: f32 = SPACING * 0.866_025_4;
const CELLS: i32 = 10;
const MAX_REACH: f32 = 26.;
const LEVELS: usize = 3;

/// Two interleaved cohorts have the same location and overall density.
/// A half-turn in the random phase changes at most one cohort per step.
/// The thresholds are stable in world space even if rendering is rebased.
#[derive(Clone, Copy)]
pub(super) struct Gates {
    near: [f32; 2],
    mid: [f32; 2],
    reach: f32,
}
impl Gates {
    pub(super) fn new(site_key: u32) -> Self {
        let phase = |salt| (botany::hash(site_key ^ salt) >> 8) as f32 / 16777216.;
        let pair = |a: f32| [a, (a + 0.5).fract()];
        let near = pair(phase(0x5154_7d2a)).map(|u| 3. + 1.8 * u);
        let mid = pair(phase(0xca87_01e3)).map(|u| 6.73 + 2.86 * u);
        let u = phase(0x592e_b341);
        let reach = 15.32 + (MAX_REACH - 15.32) * u * u;
        Self { near, mid, reach }
    }
    pub(super) fn profile(self, d: f32) -> Option<([usize; 2], f32)> {
        if !d.is_finite() || d >= self.reach {
            return None;
        }
        let growth = ease(self.reach, (self.reach * 0.61).max(12.), d);
        if growth < 0.005 {
            return None;
        }
        let levels =
            std::array::from_fn(|i| usize::from(d > self.near[i]) + usize::from(d > self.mid[i]));
        Some((levels, growth))
    }
}

pub(super) struct LivingStand {
    root: Root,
    gates: Gates,
}

/// An intermediate or distant shoot keeps its original stem, bend, roll,
/// growing direction, tip and pigment. The wider chord represents the
/// projected area of its siblings. There is no view-facing basis.
fn bundle(m: &mut Mesh, base: P, tip: P, bow: P, radius: f32, twist: f32) {
    let axis = sub(tip, base);
    let tangent = unit(axis);
    let side = unit(cross(tangent, UP));
    let first = m.vertices.len() as u32;
    let mut normal = UP;
    for (f, width) in [(0., 0.61), (0.483, 1.)] {
        let centre = add(lerp(base, tip, f), mul(bow, 4. * f * (1. - f)));
        let forward = unit(add(axis, mul(bow, 4. - 8. * f)));
        let (s, c) = (twist * (f - 0.18)).sin_cos();
        let outward = unit(add(mul(side, c), mul(cross(tangent, side), s)));
        normal = botany::sheath_normal(cross(outward, forward), f);
        let wing = mul(outward, radius * width);
        vertex(m, sub(centre, wing), unit(add(normal, mul(outward, 0.12))));
        vertex(m, add(centre, wing), unit(sub(normal, mul(outward, 0.10))));
    }
    let i = first;
    vertex(m, tip, normal);
    m.indices
        .extend([i, i + 1, i + 2, i + 2, i + 1, i + 3, i + 2, i + 3, i + 4]);
}

fn retained(level: usize, key: u32, clump: usize, index: usize, shoots: usize) -> Option<f32> {
    if level == 0 {
        return Some(1.);
    }
    // Keep at least one shoot of every original growing point until the
    // individual clumps fall below the second resolution band.
    let anchor = botany::hash(key ^ (clump as u32).wrapping_mul(0x91e7_4ba9)) as usize % shoots;
    if level == 1 {
        return (index == anchor || clump % 3 == 1 && index == (anchor + 1) % shoots)
            .then_some(2.54);
    }
    // Keep two of each three neighbouring stems in the outer stand.
    // The representatives also occur in both of the denser templates.
    let set = botany::hash(key ^ ((clump / 3) as u32).wrapping_mul(0x84e8_4bc1));
    (index == anchor && clump % 3 != set as usize % 3).then_some(5.28)
}

const COLORS: [[u32; 2]; 6] = [
    [0x5c703b, 0x758146],
    [0x65713c, 0x7d8546],
    [0x68733d, 0x858747],
    [0x73773d, 0x88854b],
    [0x70723b, 0x948949],
    [0x63763f, 0x82934f],
];

pub(super) struct Turf {
    pub(super) models: Vec<Parts>,
    contacts: Vec<contact::Footprint>,
}

/// Three petioles gather at a single growing point on the stolon.
fn clover(b: &mut Batch, r: &mut Rng, origin: P, tones: [u32; 2], emit: bool) {
    let side = radial(r.range(-PI, PI));
    let head = lift(add(origin, mul(side, 0.026)), r.range(0.054, 0.088));
    let joint = lift(lerp(origin, head, 0.52), 0.006);
    if emit {
        bough(
            b.mesh(Mat::Leaf, tones[0]),
            &[(origin, 0.0011), (joint, 0.00087), (head, 0.00057)],
            4,
            0.31,
        );
    }
    let angle = r.range(0., TAU);
    for j in 0..3 {
        let v = radial(angle + TAU * j as f32 / 3. + r.range(-0.15, 0.15));
        let reach = r.range(0.015, 0.026);
        let tip = lift(add(head, mul(v, reach)), r.range(-0.002, 0.009));
        if !emit {
            continue;
        }
        let edge = mul(cross(v, UP), 0.48 * reach);
        leaf(
            b.mesh(Mat::Leaf, tones[j % 2]),
            head,
            tip,
            [0., 0.0045, 0.],
            edge,
            Form::Petal,
            angle,
        );
    }
}

fn bentgrass(b: &mut Batch, r: &mut Rng, root: P, wind: P, tones: [u32; 2], fine: bool) {
    let high = r.range(0.126, 0.169);
    let base = lift(add(root, mul(wind, 0.033)), high);
    let middle = lift(lerp(root, base, 0.49), 0.006);
    let tip = lift(add(base, mul(wind, 0.021)), 0.044);
    let culm = b.mesh(Mat::Leaf, tones[1]);
    if fine {
        bough(
            culm,
            &[
                (root, 0.0013),
                (middle, 0.00086),
                (base, 0.00067),
                (tip, 0.00025),
            ],
            4,
            0.4,
        );
    } else {
        bundle(culm, root, base, [0., 0.005, 0.], 0.0016, 0.41);
        bundle(culm, base, tip, mul(wind, 0.002), 0.0052, -0.23);
    }
    let axis = unit(sub(tip, base));
    for n in 0..6 {
        let twist = r.range(-0.54, 0.66);
        if !fine {
            continue;
        }
        let start = lerp(base, tip, n as f32 / 6.);
        let away = radial(n as f32 * 2.39 + wind[0]);
        let end = add(add(start, mul(axis, 0.014)), mul(away, 0.0058));
        blade(culm, start, end, mul(away, 0.0011), 0.00184, twist, 3);
    }
}

pub(super) fn specimen(seed: u32, variant: u32, level: usize) -> Batch {
    let level = level.min(LEVELS - 1);
    let key = botany::hash(seed ^ variant.rotate_left(21));
    let mut b = Batch::new();
    let mut r = Rng(botany::hash(
        seed ^ variant.wrapping_mul(0x9e37_79b9) ^ 0x42a2_8c11,
    ));
    let tones = COLORS[variant as usize % COLORS.len()];
    let phase = r.range(0., TAU);
    let wind = radial(phase);
    let flow = r.range(0.009, 0.027);
    let crown = r.range(0.084, 0.112);
    let grazing = r.range(0.87, 1.14);
    let density = r.range(169., 198.) as usize;
    for i in 0..density {
        // Phyllotactic spacing with independent jitter: every patch fills
        // its centre and reaches its neighbours with spreading older leaves.
        let theta = phase + 2.399963 * i as f32;
        let radial_offset = ((i as f32 + 0.29) / density as f32).sqrt();
        let outline = 1. + 0.061 * (theta * 3. + phase).sin() + 0.039 * (theta * 7. - phase).sin();
        let side = radial(theta);
        let at = mul(side, DIAMETER * 0.5 * radial_offset * outline);
        let base = add(at, [r.range(-0.006, 0.006), -0.014, r.range(-0.006, 0.006)]);
        let group = r.range(-0.52, 0.6)
            + 0.27 * (at[0] * 22. + phase).sin()
            + 0.17 * (at[2] * 38. - phase).sin();
        let height = crown * (1. + 0.29 * group) * grazing;
        let curl = r.range(-PI, PI);
        let shoots = if i % 5 == 0 { 4 } else { 3 };
        for j in 0..shoots {
            let from = add(base, mul(side, r.range(-0.0038, 0.0038)));
            let mature = (j as f32 + r.range(0.01, 0.96)) / shoots as f32;
            let direction = radial(curl + 2.39 * j as f32 + r.range(-0.33, 0.33));
            let growth = height * (1.13 - 0.54 * mature) * r.range(0.89, 1.18);
            let reach = height * (0.16 + 0.75 * mature) * r.range(0.82, 1.13);
            let drift = add(
                mul(direction, reach),
                mul(wind, flow * (1. - mature * 0.43)),
            );
            let tip = lift(add(from, drift), growth);
            let bow = lift(
                mul(drift, -r.range(0.12, 0.256)),
                height * (0.045 + mature * 0.24),
            );
            let width = r.range(0.00171, 0.00329) * (0.91 + mature * 0.71);
            let light = r.unit() + 0.18 * group + 0.154 * mature;
            let mat = b.mesh(Mat::Leaf, tones[usize::from(light > 0.583)]);
            let twist = r.range(-0.91, 0.89);
            let Some(weight) = retained(level, key, i, j, shoots) else {
                continue;
            };
            if level > 0 {
                bundle(mat, from, tip, bow, width * weight, twist);
            } else if j == 3 {
                // Older, wider leaves hold a pronounced longitudinal fold.
                blade(mat, from, tip, bow, width, twist, 4);
            } else {
                sward::blade(mat, from, tip, bow, width, twist);
            }
        }
        if variant % 3 == 1 && i % 18 == 0 {
            // Evaluate the same growing points even when the smallest
            // flowers fall below a pixel. Later shoots retain their phase.
            clover(
                &mut b,
                &mut r,
                base,
                tones,
                level == 0 || level == 1 && i % 54 == 0,
            );
        }
        if variant % 4 == 2 && (i == 31 || i == 96) {
            bentgrass(&mut b, &mut r, base, wind, tones, level == 0);
        }
    }
    b
}

/// Signed offset from the ungrazed centre of the primary or branch lane.
/// The painted shoulders are noisy. Preserve a slightly irregular margin,
/// but never project that noise across the whole worn corridor.
fn rim(plan: &Country, x: f32, d: f32) -> f32 {
    let s = clearance(plan, x, d);
    let edge = if d < 29. {
        let rough = (tread(x, d) - 0.925) * 0.82;
        s + 0.36 * (rough - s).clamp(-0.12, 0.12)
    } else {
        s
    };
    edge + 0.021 * noise(x * 5.7, d * 5.32)
}

fn spot(plan: &Country, mut x: f32, mut d: f32, r: &mut Rng, climate: f32) -> Option<Root> {
    if !territory(x, d) {
        return None;
    }
    let mut edge = rim(plan, x, d);
    if edge < -0.219 {
        return None;
    }
    let mut bank = None;
    if edge < 0.37 {
        let du = clearance(plan, x + 0.072, d) - clearance(plan, x - 0.072, d);
        let dv = clearance(plan, x, d + 0.072) - clearance(plan, x, d - 0.072);
        let len = du.hypot(dv);
        if len > 0.0001 {
            let (u, v) = (du / len, dv / len);
            if edge < 0.057 {
                // Reassign the inner row to the trail shoulder. The short
                // grass forms a continuous irregular fringe on both sides.
                let reach = r.range(0.059, 0.112) - edge;
                x += u * reach;
                d += v * reach;
                edge = rim(plan, x, d);
            }
            bank = Some((u, v));
        }
    }
    if edge < 0.029 || !eligible(plan, x, d) || plan.water(x, d) {
        return None;
    }
    let h = plan.height(x, d);
    if h < WATER + 0.036 {
        return None;
    }
    let (n, slope) = ground_normal(plan, x, d, true);
    if slope > 1.92 {
        return None;
    }
    let moisture = noise(0.49 * x + climate, 0.38 * d - 2.6);
    let shade = 0.53 * noise(x * 0.123 + 4.72, d * 0.087 + climate)
        + 0.32 * moisture
        + 0.15 * noise(x * 1.22, d * 1.11);
    let vigor = (0.89 + 0.24 * shade + 0.11 * moisture).clamp(0.73, 1.17);
    let pigment = ((0.54 - 0.52 * shade + r.range(-0.28, 0.19)).clamp(0., 0.999) * 6.) as usize;
    let variety = r.range(0., 3.) as usize;
    let kind = variety * COLORS.len() + pigment;
    // Retain the former extent sample in the layout stream. New view
    // thresholds are independent of this site's tilt and local dimensions.
    r.unit();
    let mut root = Root::new(r, [x, h - 0.002, -d], n, kind, 1., MAX_REACH, false);
    let tangent = cross(UP, n);
    let tilt = if slope < 0.0001 {
        [0., 0., 0., 1.]
    } else {
        quat_axis_angle(unit(tangent), n[1].clamp(-1., 1.).acos())
    };
    let yaw = if let Some((u, v)) = bank {
        v.atan2(u) + r.range(-0.09, 0.09)
    } else if slope > 0.34 {
        (-n[2]).atan2(n[0]) + r.range(-0.33, 0.33)
    } else {
        r.range(-PI, PI)
    };
    let yaw = yaw + if r.unit() < 0.5 { 0. } else { PI };
    root.rotation = quat_mul(tilt, quat_axis_angle(UP, yaw));
    // Compensation along the fall line keeps adjacent plan footprints
    // overlapping on banks. Avoid magnifying the upright axis with it.
    let compensation = 1. / n[1].max(0.61);
    let spread = if bank.is_some() {
        compensation.sqrt()
    } else {
        compensation
    };
    // The root zone needs the same seating allowance on the fringe
    // as on the bank. Preserve enough blade above it to form a low lip.
    let crop = 0.712 + 0.288 * ease(0.038, 0.35, edge);
    root.scale = [
        (spread * r.range(0.96, 1.10)).min(edge * 4.15),
        vigor * r.range(0.88, 1.22) * crop,
        r.range(0.98, 1.099) * if bank.is_some() { spread } else { 1. },
    ];
    root.brightness = (0.961 + 0.082 * shade + 0.044 * moisture) * r.range(0.951, 1.054);
    Some(root)
}

impl Turf {
    pub(super) fn grow(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        let models = (0..LEVELS * FORMS)
            .map(|i| specimen(seed, (i % FORMS) as u32, i / FORMS).install(lib))
            .collect::<Result<Vec<_>, _>>()?;
        let contacts = models[..FORMS]
            .iter()
            .map(|m| contact::Footprint::measure(lib, m, -0.012))
            .collect();
        Ok(Self { models, contacts })
    }

    fn patch(&self, plan: &Country, i: i32, j: i32) -> Vec<LivingStand> {
        let mut roots = Vec::with_capacity((CELLS * CELLS) as usize);
        let climate = (plan.seed % 157) as f32 * 0.187;
        for row in 0..CELLS {
            for col in 0..CELLS {
                let (u, v) = (i * CELLS + col, j * CELLS + row);
                let key = botany::hash(
                    plan.seed
                        ^ (u as u32).wrapping_mul(0x9e37_79b9).rotate_left(17)
                        ^ (v as u32).wrapping_mul(0x7ec5_b791)
                        ^ 0x8803_bd37,
                );
                let mut r = Rng(key);
                let a = SPACING * (u as f32 + 0.5 * (v & 1) as f32 + r.range(-0.091, 0.091));
                let c = ROW * (v as f32 + r.range(-0.11, 0.11));
                // Rotate and smoothly warp the seed field in world space.
                let x = 0.8 * a - 0.6 * c;
                let d = 0.6 * a + 0.8 * c;
                let x = x + 0.063 * noise(x * 0.71, d * 0.63 + climate);
                let d = d + 0.054 * noise(d * 0.75, x * 0.58 - climate);
                if let Some(mut root) = spot(plan, x, d, &mut r, climate) {
                    self.contacts[root.kind].anchor(plan, &mut root);
                    // The midpoints of the surveyed triangles can lie below
                    // the outer witnesses. Bury the basal sheath slightly
                    // across this small residual curvature.
                    root.at[1] -= 0.008;
                    let gates = Gates::new(key);
                    root.extent = gates.reach;
                    roots.push(LivingStand { root, gates });
                }
            }
        }
        roots
    }

    pub(super) fn emit(
        &self,
        cache: &mut GroundCache,
        out: &mut Parts,
        plan: &Country,
        origin: P,
        local: P,
    ) {
        let cx = (0.80 * local[0] - 0.60 * local[2]) / (SPACING * CELLS as f32);
        let cz = (-0.60 * local[0] - 0.80 * local[2]) / (ROW * CELLS as f32);
        let rx = ((MAX_REACH + 3.) / (SPACING * CELLS as f32)).ceil() as i32;
        let rz = ((MAX_REACH + 3.) / (ROW * CELLS as f32)).ceil() as i32;
        let (ix, iz) = (cx.floor() as i32, cz.floor() as i32);
        cache
            .turf
            .retain(|&(i, j), _| (i - ix).abs() <= rx + 2 && (j - iz).abs() <= rz + 2);
        for i in ix - rx..=ix + rx {
            for j in iz - rz..=iz + rz {
                let dx = (i as f32 + 0.5 - cx) * (SPACING * CELLS as f32);
                let dz = (j as f32 + 0.5 - cz) * (ROW * CELLS as f32);
                if dx * dx + dz * dz > (MAX_REACH + 2.52).powi(2) {
                    continue;
                }
                let roots = cache
                    .turf
                    .entry((i, j))
                    .or_insert_with(|| self.patch(plan, i, j));
                for stand in roots {
                    let root = &stand.root;
                    let dx = root.at[0] - local[0];
                    let dz = root.at[2] - local[2];
                    let dd = dx * dx + dz * dz;
                    if dd >= root.extent * root.extent {
                        continue;
                    }
                    let Some((levels, growth)) = stand.gates.profile(dd.sqrt()) else {
                        continue;
                    };
                    let mut selected = [self.models[levels[0] * FORMS + root.kind][0]; 2];
                    selected[1] = self.models[levels[1] * FORMS + root.kind][1];
                    root.grown(out, &selected, origin, growth);
                }
            }
        }
    }
}
