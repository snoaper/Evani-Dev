//! Ferns, ivy and moss occupy different niches: open ledges, wet vertical
//! joints and the rough upper surfaces of the rocks.
use super::*;

const IVY: &[u32] = &[0x47512a, 0x535e2c, 0x384a2a, 0x697330, 0x617039, 0x344526];
const BRACKEN: &[u32] = &[0x78812d, 0x839339, 0x768134, 0x8a9236, 0x94a245, 0x506923];
const MOSS: &[u32] = &[0x565826, 0x61642a, 0x727231, 0x7a7931, 0x687032];
const SHAFT: u32 = 0x5e582f;
const BARK: u32 = 0x453924;
const VEIN: u32 = 0x989d49;

fn blade(b: &mut Batch, c: u32, points: [P; 4]) {
    let [base, left, tip, right] = points;
    // Leaves are thin membranes. Orient the exposed face skyward, then let
    // the two-sided renderer handle viewing it through the underside.
    let [a, z] = if cross(sub(left, base), sub(right, base))[1] < 0. {
        [right, left]
    } else {
        [left, right]
    };
    b.quad(Mat::Leaf, c, base, a, tip, z);
}

/// The two halves of a three-lobed leaf meet at a folded midrib.
fn ivy_leaf(b: &mut Batch, c: u32, at: P, tip: P, side: P) {
    let d = sub(tip, at);
    let mid = lerp(at, tip, 0.523);
    let fold = mul(unit(cross(side, d)), 0.138 * length(d));
    for sign in [-1., 1.] {
        let v = mul(side, sign);
        let tiplet = add(lerp(at, tip, 0.275), v);
        let shoulder = add(add(at, mul(v, 0.536)), fold);
        let end = add(add(mid, mul(v, 0.463)), mul(fold, 0.77));
        for [a, z, q] in [
            [at, shoulder, mid],
            [shoulder, tiplet, mid],
            [tiplet, end, mid],
            [mid, end, tip],
        ] {
            let [a, q] = if sign > 0. { [a, q] } else { [q, a] };
            b.tri(Mat::Leaf, c, a, z, q);
        }
    }
}

fn vine(b: &mut Batch, rng: &mut Rng, origin: P, height: f32, leaf: f32, drift: f32) {
    let phase = rng.range(0., TAU);
    let axis = |t: f32| {
        let q = t * height;
        let x = drift * t
            + (0.034 * (q * 7. + phase).sin() + 0.038 * (q * 3.59 + phase).cos())
                * (t * 6.).min(1.);
        let z = 0.18 * (t * 6.).min(1.) + 0.027 * (q * 8.15).sin();
        add(origin, [x, -q, z])
    };
    let path: Vec<_> = (0..=7)
        .map(|i| {
            let t = i as f32 / 7.;
            (axis(t), leaf * 0.077 * (1. - 0.86 * t))
        })
        .collect();
    b.tube(Mat::Wood, BARK, &path, 5);
    let n = (height / (0.587 * leaf)).ceil() as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let size = leaf * rng.range(0.647, 1.235) * (1. - 0.457 * t);
        let angle = i as f32 * 2.39 + phase + rng.range(-0.493, 0.481);
        let (s, c) = angle.sin_cos();
        let incline = rng.range(-0.984, -0.241);
        let d = mul(unit([c, incline, s]), size);
        let root = axis(t);
        let base = add(root, mul(d, 0.23));
        let end = add(add(base, d), [0., -size * 0.251, 0.]);
        let col = rng.pick(IVY);
        b.rod(Mat::Wood, SHAFT, root, base, 0.019 * size, 4);
        ivy_leaf(b, col, base, end, mul([s, 0.344, -c], size * 0.578));
    }
}

fn fern(b: &mut Batch, rng: &mut Rng, origin: P, r: f32) {
    let phase = rng.range(0., TAU);
    let n = if r > 0.52 { 15 } else { 9 };
    for k in 0..n {
        let (s, c) = (k as f32 * 2.399 + phase + rng.range(-0.239, 0.284)).sin_cos();
        let span = r * rng.range(0.641, 1.133);
        let rise = r * rng.range(1.039, 1.748);
        let sag = r * rng.range(0.627, 1.607);
        let axis = |t: f32| add(origin, [c * span * t, rise * t - sag * t * t, s * span * t]);
        let path: Vec<_> = (0..=7)
            .map(|i| {
                let t = i as f32 / 7.;
                (axis(t), r * (0.012 - 0.009 * t))
            })
            .collect();
        b.tube(Mat::Leaf, VEIN, &path, 5);
        let pairs = if r > 0.5 { 17 } else { 11 };
        let primary = rng.pick(BRACKEN);
        for j in 0..pairs {
            for sign in [-1., 1.] {
                let t = 0.134 + 0.821 * (j as f32 + 0.19 * sign) / pairs as f32;
                let width = span
                    * (0.079 + 0.067 * (t * PI).sin())
                    * (1. - 0.683 * t * t)
                    * rng.range(0.931, 1.147);
                let centre = axis(t);
                let flank = mul([s, 0., -c], width * sign);
                let along = unit(sub(axis(t + 0.05), centre));
                let tip = add(
                    add(centre, flank),
                    add(mul(along, width * (0.5 + t)), [0., -0.268 * width, 0.]),
                );
                let mid = add(lerp(centre, tip, 0.38), [0., 0.144 * width, 0.]);
                let rib = mul(along, width * 0.196);
                let color = if rng.unit() > 0.189 {
                    primary
                } else {
                    rng.pick(BRACKEN)
                };
                for direction in [-1., 1.] {
                    let outer = add(add(mid, mul(rib, direction)), [0., -0.076 * width, 0.]);
                    blade(b, color, [centre, outer, tip, mid]);
                }
            }
        }
        let tip = axis(1.);
        blade(
            b,
            primary,
            [
                axis(0.96),
                add(tip, [0.015 * s, 0., -0.015 * c]),
                axis(1.087),
                add(tip, [-0.015 * s, 0., 0.015 * c]),
            ],
        );
    }
}

fn tuft(b: &mut Batch, rng: &mut Rng, p: P, size: f32) {
    for k in 0..13 {
        let (s, c) = rng.range(0., TAU).sin_cos();
        let r = size * rng.range(0.063, 0.732);
        let h = size * rng.range(0.31, 1.025);
        let root = add(p, [s * r * 0.36, -0.012, c * r * 0.36]);
        let tip = add(root, [s * r, h, c * r]);
        let bend = add(lerp(root, tip, 0.45), [0., 0.16 * size, 0.]);
        let d = mul([c, 0., -s], 0.059 * size);
        let color = rng.pick(if k % 3 == 0 { BRACKEN } else { MOSS });
        blade(b, color, [root, add(bend, d), tip, sub(bend, d)]);
    }
}

/// Grow over a sampled rock, sharing the same clipping planes and erosion
/// field. The lichen stays attached if the procedural seed changes.
pub(super) fn colonise(b: &mut Batch, rng: &mut Rng, form: impl Fn(P) -> P, size: P) {
    let color = rng.pick(MOSS);
    let (x, z) = (rng.range(-0.41, 0.335), rng.range(-0.079, 0.55));
    let phase = rng.range(0., TAU);
    let span = rng.range(0.451, 0.719);
    let offset = (size[1] * 0.03).clamp(0.004, 0.032);
    patch(b, Mat::Meadow, color, [19, 5], true, |u, v| {
        let a = u * TAU;
        let r = span
            * (0.051 + 0.949 * v)
            * (1. + 0.117 * (3. * a + phase).sin() + 0.143 * (7. * a).cos());
        let p = form([
            (x + r * a.cos()).clamp(-1., 1.),
            1.,
            (z + r * a.sin() * 0.665).clamp(-1., 1.),
        ]);
        add(p, [0., offset * (1. - 0.89 * v), 0.])
    });
    let count = if size[0] > 0.64 { 4 } else { 2 };
    for _ in 0..count {
        let p = form([
            x + rng.range(-0.196, 0.196),
            1.,
            z + rng.range(-0.134, 0.135),
        ]);
        let s = rng.range(0.124, 0.299) * size[0].min(1.38);
        tuft(b, rng, p, s);
    }
    if rng.unit() < 0.387 {
        let p = form([x, 1., 1.]);
        let h = rng.range(0.4, 1.571) * size[1].min(1.427);
        if h > 0.147 {
            vine(b, rng, p, h, 0.077, 0.139);
        }
    }
}

fn shrub(b: &mut Batch, rng: &mut Rng, p: P, r: f32) {
    for _ in 0..8 {
        let (s, c) = rng.range(0., TAU).sin_cos();
        let l = r * rng.range(0.467, 1.);
        let q = add(p, [s * l * 0.329, l * 0.546, c * l * 0.341]);
        let z = add(
            q,
            [s * l * 0.379, l * rng.range(0.046, 0.503), c * l * 0.33],
        );
        b.tube(
            Mat::Wood,
            BARK,
            &[(p, 0.024 * r), (q, 0.014 * r), (z, 0.004 * r)],
            6,
        );
        for k in 0..13 {
            let at = lerp(q, z, k as f32 / 13.);
            let (s, c) = (k as f32 * 2.391).sin_cos();
            let size = r * rng.range(0.084, 0.197);
            let d = mul([s, rng.range(-0.463, 0.613), c], size);
            let col = rng.pick(IVY);
            ivy_leaf(b, col, at, add(at, d), mul([c, 0.27, -s], 0.479 * size));
        }
    }
}

pub(super) fn banks(b: &mut Batch, rng: &mut Rng) {
    // Separate stream: extra bracken follows the damp rim without moving
    // existing shrubs, their roots or the clear run-up along the centre.
    let mut roots = Rng(rng.0.rotate_left(17) ^ 0xa35ac9f5);
    for &(x, y, z, span) in &[
        (-3.61, 0.014, 1.35, 0.78),
        (-2.87, 0.012, 1.47, 0.57),
        (-1.88, 0.022, 1.36, 0.38),
        (-1.67, 0.012, -1.13, 0.32),
        (-4.2, 0.28, 1.68, 0.81),
        (-4.37, 0.15, -1.46, 0.64),
        (4.72, 2.02, -4.58, 1.09),
        (4.86, 2.01, -4.74, 0.87),
    ] {
        fern(b, &mut roots, [x, y, z], span);
        if span > 0.68 {
            shrub(b, &mut roots, [x, y, z], span * 0.88);
        }
    }
    for k in 0..29 {
        let x = roots.range(-3.43, -1.42);
        let y = roots.range(-0.15, -0.064);
        let h = roots.range(0.29, 1.02);
        let drift = roots.range(-0.18, 0.12);
        vine(
            b,
            &mut roots,
            [x, y, 1.584 + (k as f32 * 1.6).cos() * 0.039],
            h,
            0.072,
            drift,
        );
    }
    // Several separate root systems fringe the exposed edge; leave the worn
    // centre strip open from both directions.
    for _ in 0..68 {
        let x = rng.range(-5.178, -1.317);
        let z = if rng.unit() > 0.12 {
            rng.range(1.122, 1.533)
        } else {
            rng.range(-1.891, -1.187)
        };
        let h = rng.range(0.047, 0.149);
        tuft(b, rng, [x, 0., z], h);
    }
    for (p, r) in [
        ([-3.986, 0.28, 1.708], 0.783),
        ([-3.612, 0.024, 1.363], 0.529),
        ([-4.291, 0.279, 1.694], 0.607),
        ([-2.566, 0.019, -1.285], 0.476),
        ([-2.799, 0.013, 1.327], 0.247),
        ([-1.584, 0.007, 1.361], 0.133),
        ([-5.475, 0.067, -1.339], 0.528),
        ([4.706, 1.985, -4.591], 0.732),
        ([4.968, 2.035, -4.751], 0.544),
        ([3.713, -2.631, -6.783], 0.481),
    ] {
        fern(b, rng, p, r);
    }
    for (origin, height, size, drift) in [
        ([-1.28, -0.056, 1.517], 0.971, 0.064, -0.238),
        ([-1.36, -0.035, 1.551], 0.399, 0.068, -0.067),
        ([-1.422, -0.071, 1.617], 1.273, 0.051, -0.083),
        ([-2.028, -0.135, 1.718], 1.531, 0.107, -0.187),
        ([-2.223, -0.137, 1.753], 0.873, 0.091, 0.029),
        ([-2.621, -0.124, 1.614], 0.577, 0.091, -0.042),
        ([-3.997, 0.222, 1.923], 1.318, 0.181, 0.113),
        ([-3.561, 0.065, 1.783], 1.514, 0.173, -0.267),
        ([-3.692, -0.063, 1.772], 0.683, 0.133, 0.119),
        ([-3.404, 0.031, 1.604], 0.994, 0.067, -0.112),
        ([1.487, -0.087, 1.581], 0.579, 0.052, -0.013),
        ([2.112, -0.127, 1.497], 1.268, 0.091, 0.309),
        ([2.232, -0.114, 1.535], 2.026, 0.108, 0.493),
        ([2.611, -0.119, 1.482], 1.545, 0.108, 0.419),
        ([2.488, -0.113, 1.471], 1.117, 0.067, -0.128),
        ([2.662, -0.172, 1.462], 0.933, 0.079, -0.149),
        ([3.294, -0.106, 1.479], 1.642, 0.123, 0.114),
        ([3.716, -0.103, 1.447], 1.61, 0.137, -0.173),
        ([-3.49, 3.737, -2.08], 0.991, 0.051, 0.041),
        ([-3.338, 3.741, -2.15], 0.861, 0.061, -0.024),
        ([-3.821, 3.762, -2.133], 1.116, 0.068, 0.018),
        ([3.512, 2.851, -1.573], 0.697, 0.057, -0.083),
        ([4.671, 2.914, -1.499], 1.235, 0.066, 0.085),
        ([4.884, 2.876, -1.491], 1.632, 0.084, -0.146),
    ] {
        vine(b, rng, origin, height, size, drift);
    }

    for (base, tip) in [
        ([-6.644, 2.648, -1.771], [-4.217, 3.982, -1.952]),
        ([-5.136, 3.593, -1.921], [-4.078, 4.114, -1.811]),
        ([6.641, 3.227, -3.992], [3.954, 4.316, -2.153]),
        ([5.889, 3.367, -3.521], [4.273, 3.634, -2.462]),
    ] {
        let stem = |s: f32| {
            let bend = (s * PI).sin();
            add(
                lerp(base, tip, s),
                [0.086 * (s * TAU).sin(), 0.169 * bend, 0.07 * bend],
            )
        };
        let limb: Vec<_> = (0..=8)
            .map(|k| {
                let t = k as f32 * 0.125;
                (stem(t), 0.123 - 0.096 * t)
            })
            .collect();
        b.tube(Mat::Wood, BARK, &limb, 8);
        for k in 1..=4 {
            let at = stem(k as f32 * 0.25);
            let scale = rng.range(0.419, 0.74);
            shrub(b, rng, at, scale);
            let h = rng.range(0.321, 1.015);
            vine(b, rng, at, h, 0.082, -0.147);
        }
    }
}
