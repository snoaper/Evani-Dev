//! A persistent low sward and a separate, staggered flush of seed spikes.
//! The seed field covers the landscape across management cell boundaries.
//! A stand is an irregular crescent of real blades with a low, woven base.
use super::*;

pub(super) const FORMS: usize = 12;
pub(super) const EXTENT: f32 = 84.;
const SIZE: f32 = 5.1;
const SPILL: f32 = 1.65;
const BLADES: [u32; 6] = [0x798042, 0x807d3f, 0x8b8546, 0x8d8041, 0x737940, 0x8a8849];

/// Short, supple blades in a low sheath. Shading normals interpolate
/// through the light scattered by neighbouring leaves. The geometric
/// shape still bows and twists independently through every station.
pub(super) fn blade(m: &mut Mesh, base: P, tip: P, bow: P, radius: f32, twist: f32) {
    let axis = sub(tip, base);
    let tangent = unit(axis);
    let side = unit(cross(tangent, UP));
    let mut last_n = UP;
    for (i, (f, width)) in [(0., 0.61), (0.425, 1.), (0.777, 0.64)]
        .into_iter()
        .enumerate()
    {
        let middle = add(lerp(base, tip, f), mul(bow, 4. * f * (1. - f)));
        let forward = unit(add(axis, mul(bow, 4. - 8. * f)));
        let (s, c) = (twist * (f - 0.18)).sin_cos();
        let outward = unit(add(mul(side, c), mul(cross(tangent, side), s)));
        let n = botany::sheath_normal(cross(outward, forward), f);
        let edge = mul(outward, radius * width);
        let j = vertex(m, sub(middle, edge), unit(add(n, mul(outward, 0.13))));
        vertex(m, add(middle, edge), unit(sub(n, mul(outward, 0.10))));
        if i != 0 {
            m.indices.extend([j - 2, j - 1, j, j, j - 1, j + 1]);
        }
        last_n = n;
    }
    let top = vertex(m, tip, last_n);
    m.indices.extend([top - 2, top - 1, top]);
}

/// The compact head of a meadow foxtail. Paired scales touch the rachis,
/// so a distant head reads as a single tapered plume rather than dots.
fn plume(m: &mut Mesh, r: &mut Rng, at: P, t: f32, dir: P) {
    let curl = mul(dir, t * r.range(0.18, 0.36));
    let mid = lift(add(at, mul(curl, 0.31)), t * 0.57);
    let upper = lift(add(at, curl), t);
    let tip = lift(add(upper, mul(dir, 0.026)), 0.057);
    botany::bough(
        m,
        &[(at, 0.0026), (mid, 0.002), (upper, 0.0014), (tip, 0.0007)],
        4,
        0.41,
    );
    let axis = unit(sub(tip, upper));
    let wave = r.range(0., TAU);
    for j in 0..8 {
        let from = lerp(upper, tip, j as f32 / 8.);
        let away = radial(wave + 2.39 * j as f32);
        let to = add(
            from,
            add(mul(axis, 0.021), mul(away, r.range(0.004, 0.009))),
        );
        blade(m, from, to, mul(away, 0.0014), 0.0025, r.range(-0.74, 0.91));
    }
}

pub(super) fn model(seed: u32, kind: usize) -> Batch {
    let mut r = Rng(botany::hash(seed ^ (kind as u32).wrapping_mul(0x9032_712d)));
    let mut stand = Batch::new();
    let m = stand.mesh(Mat::Leaf, BLADES[kind % BLADES.len()]);
    let axis = radial(r.range(0., TAU));
    let width = cross(axis, UP);
    let wind = mul(axis, r.range(0.024, 0.061));
    let breadth = r.range(0.127, 0.214);
    let length = r.range(0.205, 0.349);
    let size = r.range(0.118, 0.192);
    let stems = r.range(7., 12.) as usize;
    let phase = r.range(-PI, PI);
    for j in 0..stems {
        let t = (j as f32 + r.range(0.02, 0.97)) / stems as f32;
        let across = breadth * (phase + t * 5.2).sin() + r.range(-0.063, 0.063);
        let centre = add(mul(axis, (2. * t - 1.) * length), mul(width, across));
        let base = lift(centre, -0.021);
        let mature = size * r.range(0.76, 1.29);
        for k in 0..6 {
            let shoot = radial(phase + 2.39 * k as f32 + 1.79 * j as f32 + r.range(-0.18, 0.35));
            let out = mul(shoot, r.range(0.011, 0.071));
            let root = add(base, out);
            let age = (k as f32 + r.unit()) / 6.;
            let spread = add(mul(shoot, mature * (0.39 + 0.89 * age)), wind);
            let tip = lift(
                add(root, spread),
                mature * (1. - 0.81 * age * age) * r.range(0.83, 1.14),
            );
            let bow = lift(mul(spread, -0.20), mature * (0.114 + 0.21 * age));
            let half = r.range(0.0033, 0.0071);
            blade(m, root, tip, bow, half, r.range(-0.72, 0.75));
        }
        if j == 2 && kind % 3 == 1 {
            plume(m, &mut r, base, mature * 1.52, axis);
        }
    }
    stand
}

/// A continuously warped distribution with independently rotated phases.
/// There is no fixed number of plants on a row or at a boundary.
pub(super) fn cell(plan: &Country, i: i32, j: i32) -> Vec<Root> {
    let id = botany::hash(
        plan.seed
            ^ (i as u32).wrapping_mul(0x9d37_48a5).rotate_left(17)
            ^ (j as u32).wrapping_mul(0xa026_b6bd)
            ^ 0x93d7_b248,
    );
    let mut r = Rng(id);
    let (u, v) = (r.unit(), r.unit());
    let sign = if r.unit() < 0.5 { -1. } else { 1. };
    let count = r.range(51., 65.) as usize;
    let mut stands = Vec::new();
    for k in 0..count {
        let x = SIZE * (i as f32 + (u + 0.7548777 * k as f32 + r.range(-0.041, 0.041)).fract());
        let d = SIZE * (j as f32 + (v + 0.5698403 * k as f32 + r.range(-0.047, 0.047)).fract());
        let x = x + sign * noise(x * 0.49 - 7.37, d * 0.46) * 0.43 + r.range(-0.139, 0.139);
        let d = d + noise(x * 0.36, d * 0.43 + 3.16) * 0.52 + r.range(-0.125, 0.125);
        if !eligible(plan, x, d) {
            continue;
        }
        let margin = shoulder(plan, x, d);
        let edge = clearance(plan, x, d);
        if margin < 1.09 || edge < 0.121 {
            continue;
        }
        let height = plan.height(x, d);
        if height < WATER + 0.044 {
            continue;
        }
        let (n, slope) = ground_normal(plan, x, d, true);
        if slope > 1.82 {
            continue;
        }
        let habitat = 0.58 * noise(x * 0.163 + 11.09, d * 0.146)
            + 0.30 * noise(x * 0.47, d * 0.42)
            + 0.12 * noise(x * 1.13, d * 1.24);
        let shade = 0.68 * noise(x * 0.131, d * 0.18) + 0.32 * noise(x * 0.51, d * 0.87);
        let fertilized = 0.93 + 0.14 * habitat - 0.11 * ease(1.13, 1.71, slope);
        if r.unit() > fertilized || plan.terrace(x, d) && r.unit() < 0.21 {
            continue;
        }
        let mut growth = Rng(botany::hash(id ^ (k as u32).wrapping_mul(0x744c_a36f)));
        let edge_size = ease(0.11, 0.69, edge);
        let scale = (1.03 + 0.26 * habitat)
            * growth.range(0.76, 1.21)
            * (0.49 + 0.51 * edge_size)
            * (1. - 0.15 * ease(0.9, 1.75, slope));
        let phase = growth.range(0., 1.);
        let kind = if shade < -0.17 && phase < 0.66 {
            growth.range(2., 4.) as usize
        } else if shade > 0.18 && phase < 0.65 {
            growth.range(0., 2.) as usize
        } else {
            growth.range(0., FORMS as f32) as usize
        };
        let reach = growth.range(57., EXTENT);
        let mut plant = Root::new(
            &mut growth,
            [x, height - 0.0105, -d],
            n,
            14 + kind,
            scale,
            reach,
            false,
        );
        plant.scale[0] = plant.scale[0].min(edge * 1.65);
        plant.scale[2] = plant.scale[2].min(edge * 1.65);
        plant.brightness = (0.95 + 0.095 * shade + 0.039 * habitat) * growth.range(0.93, 1.046);
        stands.push(plant);
    }
    stands
}

/// Lower vegetation spans several rings beyond the finer moving seedheads.
/// Roots stay fixed across the full blend and cache cells are never drawn as
/// units. The halo covers even the most displaced parent sites.
pub(super) fn emit(
    cache: &mut GroundCache,
    verge: &Verge,
    out: &mut Parts,
    plan: &Country,
    origin: P,
    local: P,
) {
    let max_range = EXTENT + SIZE + SPILL;
    let cx = (local[0] / SIZE).floor() as i32;
    let cz = (-local[2] / SIZE).floor() as i32;
    let reach = (max_range / SIZE).ceil() as i32 + 1;
    cache
        .fields
        .retain(|&(i, j), _| (i - cx).abs() <= reach + 2 && (j - cz).abs() <= reach + 2);
    for i in cx - reach..=cx + reach {
        for j in cz - reach..=cz + reach {
            let x = (i as f32 + 0.5) * SIZE - local[0];
            let z = (j as f32 + 0.5) * SIZE + local[2];
            if x * x + z * z > max_range * max_range {
                continue;
            }
            if !territory((i as f32 + 0.5) * SIZE, (j as f32 + 0.5) * SIZE)
                && ((i as f32 - 1.) * SIZE > 112.
                    || (j as f32 + 2.) * SIZE < -16.
                    || ((i as f32 - 1.) * SIZE > 36. && (j as f32 + 2.) * SIZE < 150.))
            {
                continue;
            }
            let roots = cache.fields.entry((i, j)).or_insert_with(|| {
                let mut roots = cell(plan, i, j);
                for plant in &mut roots {
                    verge.grass_feet[plant.kind].anchor(plan, plant);
                }
                roots
            });
            for root in roots {
                root.emit(out, &verge.grass[root.kind], origin, local);
            }
        }
    }
}
