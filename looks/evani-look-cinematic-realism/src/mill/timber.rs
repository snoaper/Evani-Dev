//! Mortised oak, wrought iron and the two axially separated rings of the mill gear.
use super::*;

const OAK: &[u32] = &[0x684d39, 0x826348, 0x755540, 0x916d4e, 0x685347, 0x705440];
const DRY: &[u32] = &[0xa38262, 0x967555, 0x987b62, 0xb49269, 0x84684f];
const TAR: u32 = 0x3e3028;
const GRAIN: u32 = 0x48372b;
const WORN: u32 = 0xb99d79;
const IRON: u32 = 0x51483e;
const DARK: u32 = 0x302d28;
const EDGE: u32 = 0x96846e;
const BRASS: u32 = 0x95623c;
const RUST: u32 = 0x704730;

/// The broad face follows the normal of the sawn plank. On a standing or
/// diagonal beam this is +Z, on a board across the walk it is +Y.
fn hewn(b: &mut Batch, rng: &mut Rng, col: u32, ends: [P; 2], depth: f32, width: f32) {
    let [a, z] = ends;
    let axis = unit(sub(z, a));
    let out = if axis[2].abs() > 0.99 { UP } else { FRONT };
    let v = unit(cross(axis, out));
    let u = cross(v, axis);
    let at = |t: f32, x: f32, y: f32| add(lerp(a, z, t), add(mul(u, x), mul(v, y)));
    let (h, w) = (depth * 0.5, width * 0.5);
    let bevel = h.min(w) * 0.164;
    let n = (length(sub(z, a)) * 3.).ceil().clamp(3., 26.) as usize;
    let mut previous = [[0.; 3]; 8];
    let section = [
        [h, -w + bevel],
        [h, w - bevel],
        [h - bevel, w],
        [-h + bevel, w],
        [-h, w - bevel],
        [-h, -w + bevel],
        [-h + bevel, -w],
        [h - bevel, -w],
    ];
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let ring = section.map(|[x, y]| {
            let bite = if i == 0 || i == n {
                rng.range(0.16, 0.88)
            } else {
                rng.range(0.01, 0.44)
            };
            at(
                t,
                x - x.signum() * bite * bevel,
                y - y.signum() * bite * bevel,
            )
        });
        if i == 0 || i == n {
            for j in 0..8 {
                let k = (j + 1) % 8;
                let [j, k] = if i == 0 { [k, j] } else { [j, k] };
                b.tri(Mat::Wood, col, lerp(a, z, t), ring[j], ring[k]);
            }
        }
        if i > 0 {
            for j in 0..8 {
                let k = (j + 1) % 8;
                let c = if j % 2 == 1 && rng.unit() < 0.18 {
                    rng.pick(DRY)
                } else {
                    col
                };
                b.quad(Mat::Wood, c, previous[j], previous[k], ring[k], ring[j]);
            }
            // Short split grain follows the true warped, hewn face.
            let surface = |s: f32, t: f32| {
                add(
                    lerp(
                        lerp(previous[0], previous[1], s),
                        lerp(ring[0], ring[1], s),
                        t,
                    ),
                    mul(u, 0.0014),
                )
            };
            for _ in 0..(1. + width * 10.) as usize {
                let s = rng.range(0.035, 0.955);
                let a = rng.range(0.02, 0.53);
                let ds = rng.range(-0.025, 0.025);
                let e = rng.range(0.56, 0.99);
                let color = if rng.unit() < 0.3 { WORN } else { GRAIN };
                let r = rng.range(0.003, 0.018);
                b.quad(
                    Mat::Wood,
                    color,
                    surface(s, a),
                    surface(s + r, a + 0.02),
                    surface(s + ds + r * 0.24, e),
                    surface(s + ds, e - 0.02),
                );
            }
        }
        previous = ring;
    }
}

/// Forged oval links. Each link has its own closed section, with a narrow
/// side profile visible between the broad, alternating eyes.
fn link(b: &mut Batch, c: P, side: P, axis: P, radii: P, color: u32) {
    let [rx, ry, r] = radii;
    let back = cross(side, axis);
    patch(b, Mat::Metal, color, [18, 7], true, |u, v| {
        let (s, k) = (TAU * u).sin_cos();
        let (sv, cv) = (TAU * v).sin_cos();
        let normal = unit(add(mul(side, ry * k), mul(axis, rx * s)));
        add(
            c,
            add(
                add(mul(side, rx * k), mul(axis, ry * s)),
                add(mul(normal, r * cv), mul(back, r * sv)),
            ),
        )
    });
}
fn chain(b: &mut Batch, a: P, z: P, pitch: f32) {
    let d = sub(z, a);
    let n = (length(d) / pitch).round().max(1.) as usize;
    let p = length(d) / n as f32;
    let axis = unit(d);
    let along = unit(cross(axis, FRONT));
    let back = cross(along, axis);
    for i in 0..n {
        let (s, c) = (0.37 + i as f32 * PI * 0.5).sin_cos();
        link(
            b,
            lerp(a, z, (i as f32 + 0.5) / n as f32),
            add(mul(along, c), mul(back, s)),
            axis,
            [0.405 * p, 0.647 * p, 0.123 * p],
            if i % 2 == 0 { IRON } else { RUST },
        );
    }
}

// Washer, hexagonal upset head and high crown.
fn bolt(b: &mut Batch, p: P, axis: P, r: f32) {
    let at = |t: f32| add(p, mul(axis, t * r));
    for (a, z, radius, segments, col) in [
        (-0.32, 0.16, 1.29, 12, DARK),
        (0.13, 0.74, 0.92, 6, EDGE),
        (0.735, 0.82, 0.59, 8, IRON),
    ] {
        b.rod(Mat::Metal, col, at(z), at(a), r * radius, segments);
    }
}

fn strap(b: &mut Batch, p: P, width: f32, height: f32) {
    b.block(Mat::Metal, IRON, p, [width, height, 0.038], 0.006);
    for dx in [-0.31, 0.31] {
        for dy in [-0.32, 0.32] {
            bolt(
                b,
                add(p, [dx * width, dy * height, 0.022]),
                FRONT,
                0.013_f32.min(width * 0.12),
            );
        }
    }
}

/// A section of a built-up ring. Bevel the two arrises separately so the
/// brass-toned worn lips catch the key as the wheel turns.
fn felloe(
    b: &mut Batch,
    mat: Mat,
    col: u32,
    angle: [f32; 2],
    radial: [f32; 2],
    depth: [f32; 2],
    bevel: f32,
) {
    let [ri, ro] = radial;
    let [back, front] = depth;
    let [a, z] = angle;
    let outline = [
        [ri + bevel, back],
        [ro - bevel, back],
        [ro, back + bevel],
        [ro, front - bevel],
        [ro - bevel, front],
        [ri + bevel, front],
        [ri, front - bevel],
        [ri, back + bevel],
    ];
    let ring = |t: f32| {
        let (s, c) = t.sin_cos();
        outline.map(|[r, h]| [r * c, r * s, h])
    };
    let steps = ((z - a) * 24.).ceil() as usize;
    let mut prev = ring(a);
    for i in 0..=steps {
        let t = a + (z - a) * (i as f32 / steps as f32);
        let edge = ring(t);
        for j in 0..8 {
            let k = (j + 1) % 8;
            if i > 0 {
                b.quad(mat, col, prev[j], edge[j], edge[k], prev[k]);
            }
            if i == 0 || i == steps {
                let (s, c) = t.sin_cos();
                let mid = (ri + ro) * 0.5;
                let [j, k] = if i == 0 { [j, k] } else { [k, j] };
                b.tri(
                    mat,
                    col,
                    [mid * c, mid * s, (back + front) * 0.5],
                    edge[j],
                    edge[k],
                );
            }
        }
        prev = edge;
    }
}

pub fn wheel(b: &mut Batch, seed: u32) {
    let mut rng = Rng(seed ^ 0x04aa_79fe);
    let radial = |t: f32, r: f32, z: f32| [r * t.cos(), r * t.sin(), z];
    // Two laminated courses of felloes. Stagger the scarf joints.
    for (phase, z) in [(0., -0.145), (0.5, 0.015)] {
        for i in 0..12 {
            let a = (i as f32 + phase) * TAU / 12.;
            felloe(
                b,
                Mat::Wood,
                rng.pick(OAK),
                [a + 0.002, a + TAU / 12. - 0.002],
                [1.294, 1.562],
                [z, z + 0.154],
                0.015,
            );
        }
    }
    for i in 0..8 {
        let t = TAU * i as f32 / 8.;
        let col = rng.pick(OAK);
        hewn(
            b,
            &mut rng,
            col,
            [radial(t, 0.14, 0.), radial(t, 1.36, 0.)],
            0.224,
            0.218,
        );
        let xy = |r, z| radial(t, r, z);
        felloe(
            b,
            Mat::Metal,
            IRON,
            [t - 0.059, t + 0.059],
            [1.24, 1.528],
            [0.161, 0.207],
            0.006,
        );
        for distance in [1.315, 1.483] {
            bolt(b, xy(distance, 0.21), FRONT, 0.036);
        }
        bolt(b, xy(0.375, 0.11), FRONT, 0.024);
    }
    // Segment iron tyre and fit individual projecting mortise teeth.
    for j in 0..4 {
        let t = j as f32 * TAU / 4.;
        felloe(
            b,
            Mat::Metal,
            IRON,
            [t + 0.001, t + TAU / 4. - 0.001],
            [1.535, 1.59],
            [-0.172, 0.181],
            0.009,
        );
    }
    for j in 0..40 {
        let t = (j as f32 + 0.5) * TAU / 40.;
        let r = rng.range(1.724, 1.755);
        let col = rng.pick(DRY);
        hewn(
            b,
            &mut rng,
            col,
            [radial(t, 1.566, 0.), radial(t, r, 0.)],
            0.284,
            0.132,
        );
        felloe(
            b,
            Mat::Metal,
            RUST,
            [t - 0.038, t + 0.038],
            [r - 0.041, r + 0.002],
            [-0.155, 0.155],
            0.007,
        );
        bolt(b, radial(t, 1.427, 0.17), FRONT, 0.019);
    }
    for (lo, hi, r, col, sides) in [
        (-0.65, 0.24, 0.221, IRON, 30),
        (-0.182, 0.187, 0.322, TAR, 16),
        (0.184, 0.228, 0.296, IRON, 48),
        (0.222, 0.235, 0.275, EDGE, 48),
        (0.232, 0.28, 0.234, DARK, 48),
        (0.267, 0.337, 0.139, BRASS, 24),
        (0.321, 0.389, 0.12, IRON, 10),
        (0.38, 0.41, 0.068, EDGE, 20),
    ] {
        b.rod(
            if col == TAR { Mat::Wood } else { Mat::Metal },
            col,
            [0., 0., hi],
            [0., 0., lo],
            r,
            sides,
        );
    }
    for i in 0..8 {
        bolt(b, radial(i as f32 * PI / 4., 0.197, 0.284), FRONT, 0.021);
    }
}

/// A cantilever and saddle carry the four-leg bridle. The hanging freight
/// stays behind the walkway even at the edge nearest the player.
fn hoist(b: &mut Batch, rng: &mut Rng) {
    let [x, y, z] = WHEEL;
    let post = x + 0.70;
    let back = z - 0.57;
    hewn(b, rng, TAR, [[x, -4.8, back], [x, 3.98, back]], 0.34, 0.36);
    hewn(
        b,
        rng,
        0x684d39,
        [[post, -4.1, back], [post, 4.68, back]],
        0.32,
        0.31,
    );
    hewn(
        b,
        rng,
        0x826348,
        [[x - 1.10, y, back + 0.12], [post + 0.25, y, back + 0.12]],
        0.32,
        0.38,
    );
    for side in [-1., 1.] {
        hewn(
            b,
            rng,
            TAR,
            [[x, y - 0.1, back], [x + 0.84 * side, y - 1.26, back]],
            0.21,
            0.23,
        );
    }
    b.rod(
        Mat::Metal,
        IRON,
        [x, y, z - 0.28],
        [x, y, back - 0.32],
        0.276,
        28,
    );
    // The hoist is above and a little forward of the axle bearing.
    let hook = [-2.835, 3.55, -2.14];
    hewn(
        b,
        rng,
        0x684d39,
        [[x - 0.88, 3.88, z], [hook[0] + 0.29, 3.79, z]],
        0.34,
        0.33,
    );
    hewn(
        b,
        rng,
        0x755540,
        [[post, 2.77, back + 0.14], [-3.24, 3.78, z]],
        0.234,
        0.23,
    );
    hewn(
        b,
        rng,
        0x685347,
        [[post, 3.84, back - 0.48], [post, 3.84, z + 0.18]],
        0.23,
        0.25,
    );
    for pos in [
        [post, 3.86, z + 0.17],
        [hook[0], 3.80, z + 0.17],
        [-2.63, 3.80, z + 0.17],
        [post, 2.87, back + 0.297],
    ] {
        strap(b, pos, 0.17, 0.381);
    }
    link(b, hook, EAST, UP, [0.082, 0.135, 0.023], EDGE);
    link(
        b,
        add(hook, [0., -0.154, 0.]),
        [0.45, 0., 0.893],
        UP,
        [0.08, 0.098, 0.018],
        RUST,
    );
    let [cx, cy, cz] = [-2.64, 1.421, -2.125];
    let (hw, hd) = (0.889, 0.411);
    for k in 0..4 {
        let y = cy + (k as f32 - 1.5) * 0.136;
        for sign in [-1., 1.] {
            let color = rng.pick(DRY);
            hewn(
                b,
                rng,
                color,
                [[cx - hw, y, cz + hd * sign], [cx + hw, y, cz + hd * sign]],
                0.098,
                0.131,
            );
            let edge = cx + sign * (hw - 0.054);
            hewn(
                b,
                rng,
                0x84684f,
                [[edge, y, cz - hd], [edge, y, cz + hd]],
                0.131,
                0.103,
            );
        }
    }
    for k in 0..6 {
        let z = cz + (k as f32 - 2.5) * 0.141;
        let c = rng.pick(OAK);
        hewn(
            b,
            rng,
            c,
            [[cx - hw, cy + 0.276, z], [cx + hw, cy + 0.276, z]],
            0.138,
            0.061,
        );
        hewn(
            b,
            rng,
            TAR,
            [[cx - hw, cy - 0.251, z], [cx + hw, cy - 0.251, z]],
            0.138,
            0.065,
        );
    }
    for dx in [-0.768, -0.303, 0.29, 0.744] {
        let x = cx + dx;
        for sign in [-1., 1.] {
            strap(b, [x, cy, cz + 0.475 * sign], 0.088, 0.625);
            b.block(
                Mat::Metal,
                IRON,
                [x, cy + 0.315 * sign, cz],
                [0.092, 0.029, 0.971],
                0.004,
            );
            let anchor = [x, cy + 0.347, cz + sign * hd];
            link(b, anchor, EAST, UP, [0.042, 0.059, 0.012], IRON);
            if dx.abs() > 0.5 {
                chain(
                    b,
                    add(anchor, [0., 0.047, 0.]),
                    add(hook, [0.025 * dx, -0.176, sign * 0.028]),
                    0.081,
                );
            }
        }
    }
    for sign in [-1., 1.] {
        let x = cx + hw * sign;
        b.block(Mat::Metal, RUST, [x, cy, cz], [0.036, 0.55, 0.084], 0.004);
        for dy in [-0.204, 0.204] {
            bolt(b, [x + 0.025 * sign, cy + dy, cz], mul(EAST, sign), 0.017);
        }
    }
}

fn lantern(b: &mut Batch) {
    let at = |x, y, z| add(LANTERN, [x, y, z]);
    let polar = |i: usize, y: f32, r: f32| {
        let angle = (i as f32 + 0.5) * TAU / 6.;
        at(r * angle.sin(), y, r * angle.cos())
    };
    for i in 0..6 {
        let p = |k: usize, h, r| polar(i + k, h, r);
        b.quad(
            Mat::Light,
            if i % 2 == 0 { 0xffbd5a } else { 0xf5902d },
            p(0, -0.116, 0.107),
            p(1, -0.116, 0.107),
            p(1, 0.129, 0.124),
            p(0, 0.129, 0.124),
        );
        b.rod(
            Mat::Metal,
            IRON,
            p(0, -0.145, 0.116),
            p(0, 0.154, 0.135),
            0.013,
            8,
        );
        b.rod(
            Mat::Metal,
            BRASS,
            p(0, -0.096, 0.113),
            p(1, -0.096, 0.113),
            0.005,
            6,
        );
        for (lo, hi, r0, r1, col) in [
            (-0.201, -0.16, 0.038, 0.153, IRON),
            (-0.16, -0.134, 0.153, 0.153, BRASS),
            (-0.134, -0.116, 0.153, 0.111, IRON),
            (0.123, 0.14, 0.125, 0.168, IRON),
            (0.14, 0.16, 0.168, 0.168, BRASS),
            (0.16, 0.233, 0.168, 0.057, IRON),
            (0.233, 0.265, 0.057, 0.058, BRASS),
        ] {
            b.quad(
                Mat::Metal,
                col,
                p(0, lo, r0),
                p(1, lo, r0),
                p(1, hi, r1),
                p(0, hi, r1),
            );
        }
    }
    b.rod(
        Mat::Metal,
        IRON,
        at(0., 0.27, 0.),
        at(0., 0.243, 0.),
        0.061,
        16,
    );
    b.rod(
        Mat::Metal,
        BRASS,
        at(0., -0.222, 0.),
        at(0., -0.178, 0.),
        0.038,
        10,
    );
    link(b, at(0., 0.308, 0.), EAST, UP, [0.052, 0.065, 0.012], BRASS);
    chain(b, at(0., 0.365, 0.), at(0., 0.746, 0.), 0.076);
    link(b, at(0., 0.759, 0.), FRONT, UP, [0.047, 0.062, 0.015], IRON);
}

fn trestles(b: &mut Batch, rng: &mut Rng) {
    for z in [1.435, -1.437, 0.018] {
        hewn(
            b,
            rng,
            TAR,
            [[1.25, -0.032, z], [10.23, -0.032, z]],
            0.215,
            0.331,
        );
        if z > 1.0 {
            hewn(
                b,
                rng,
                0x685347,
                [[1.239, -0.019, z + 0.077], [10.144, -0.019, z + 0.077]],
                0.129,
                0.242,
            );
        }
        let post = if z < 0. { 5.060 } else { 3.535 };
        for x in [post, post + 1.654, post + 3.307] {
            let top = if z < 0. {
                3.374
            } else if z > 1. {
                0.424
            } else {
                -0.07
            };
            let col = rng.pick(OAK);
            hewn(b, rng, col, [[x, -7.95, z], [x, top, z]], 0.311, 0.331);
            hewn(
                b,
                rng,
                0x684d39,
                [[x, -1.468, z], [x - 1.472, -0.119, z]],
                0.227,
                0.276,
            );
            hewn(
                b,
                rng,
                TAR,
                [[x, -1.382, z - 0.19], [x + 1.522, -0.11, z - 0.19]],
                0.218,
                0.219,
            );
            for y in [-0.032, -1.42, -3.467] {
                strap(b, [x, y, z + 0.168], 0.363, 0.238);
                b.block(Mat::Metal, IRON, [x, y, z], [0.364, 0.217, 0.33], 0.008);
            }
            if z < 0. {
                for y in [1.78, 2.865] {
                    strap(b, [x, y, z + 0.174], 0.374, 0.223);
                }
            }
        }
    }

    // Broad deck planks run across the route. Leave an irregular saw gap
    // between boards and set the nail heads flush with their local surface.
    let pitch = 9.03 / 31.;
    for i in 0..31 {
        let x = 1.22 + pitch * (i as f32 + 0.5);
        let y = 0.195 + rng.range(-0.005, 0.004);
        let z = rng.range(1.539, 1.575);
        let col = rng.pick(DRY);
        hewn(
            b,
            rng,
            col,
            [[x, y, -1.55], [x, y, z]],
            0.134,
            pitch - 0.005,
        );
        for side in [-1., 1.] {
            for dx in [-0.071, 0.074] {
                b.rod(
                    Mat::Metal,
                    DARK,
                    [x + dx, y + 0.068, side * 1.398],
                    [x + dx, y + 0.048, side * 1.398],
                    0.012,
                    8,
                );
            }
        }
    }
    for x in [1.556, 3.221] {
        hewn(
            b,
            rng,
            0x685347,
            [[x, -0.418, 1.534], [x, 0.433, 1.534]],
            0.16,
            0.171,
        );
        strap(b, [x, 0.032, 1.617], 0.196, 0.257);
        b.block(
            Mat::Metal,
            IRON,
            [x, 0.387, 1.53],
            [0.184, 0.065, 0.17],
            0.004,
        );
        bolt(b, [x, 0.387, 1.622], FRONT, 0.018);
    }
    // Rear guardrail with independently sagging rope spans.
    for i in 0..6 {
        let x = 1.48 + i as f32 * 1.694;
        hewn(
            b,
            rng,
            0x684d39,
            [[x, 0.084, -1.49], [x, 0.586, -1.49]],
            0.10,
            0.109,
        );
        if i < 5 {
            b.tube(
                Mat::Wood,
                0x987b62,
                &[
                    ([x, 0.497, -1.485], 0.025),
                    ([x + 0.865, 0.447, -1.489], 0.021),
                    ([x + 1.694, 0.509, -1.485], 0.025),
                ],
                8,
            );
        }
    }
    let z = -1.56;
    hewn(
        b,
        rng,
        0x755540,
        [[3.182, 2.873, z], [9.90, 2.873, z]],
        0.23,
        0.211,
    );
    hewn(
        b,
        rng,
        0x684d39,
        [[4.007, 2.843, z], [5.077, 1.720, z]],
        0.148,
        0.163,
    );
    for x in [3.28, 3.759, 5.057, 6.712, 8.35] {
        strap(b, [x, 2.866, z + 0.119], 0.132, 0.251);
    }
    for i in 0..12 {
        let x = 5.26 + i as f32 * 0.392;
        let c = rng.pick(OAK);
        hewn(
            b,
            rng,
            c,
            [[x, -0.15, -1.781], [x, 3.741, -1.781]],
            0.094,
            0.391,
        );
    }
    for height in [0.68, 1.549, 2.282] {
        hewn(
            b,
            rng,
            TAR,
            [[5.145, height, -1.659], [9.614, height, -1.659]],
            0.143,
            0.156,
        );
    }
    lantern(b);
}

pub(super) fn mill(b: &mut Batch, rng: &mut Rng) {
    hoist(b, rng);
    trestles(b, rng);
}
