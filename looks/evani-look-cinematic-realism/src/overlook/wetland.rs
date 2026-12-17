//! Marsh vegetation follows the actual riverbank. Cattail leaves spring from a
//! submerged rhizome. Reed leaves grow alternately from the culm above it.
use super::botany::{blade, bough, lift, radial};
use super::*;
use evani_world_engram::uplands::{BRIDGE, WATER, river};

const HUSK: u32 = 0x613c27;
const DOWN: u32 = 0xb29665;
const STRAW: u32 = 0xb39b59;
const SEDGE: u32 = 0x50602c;
const RUSH: u32 = 0x81843b;

/// A compact seed spike, a narrow exposed male rachis and remnants of the
/// fruit-bearing fibres. Vary both ends of the spike instead of cutting them flat.
fn spike(b: &mut Batch, r: &mut Rng, foot: P, tangent: P, h: f32) {
    let a = unit(tangent);
    let cross_axis = unit(cross(a, EAST));
    let side = unit(cross(a, cross_axis));
    let radius = r.range(0.0084, 0.0134);
    let span = r.range(0.104, 0.215) * (h * 0.35 + 0.58);
    let bend = mul(side, r.range(-0.006, 0.009));
    let point = |t: f32| add(add(foot, mul(a, span * t)), mul(bend, t * t));
    let crown = b.mesh(Mat::Wood, HUSK);
    bough(
        crown,
        &[
            (point(0.), radius * 0.37),
            (point(0.025), radius * 0.76),
            (point(0.091), radius * 0.99),
            (point(0.39), radius * 1.04),
            (point(0.76), radius * 0.98),
            (point(0.936), radius * 0.92),
            (point(0.984), radius * 0.67),
            (point(1.), radius * 0.23),
        ],
        12,
        r.range(-PI, PI),
    );
    let tip = point(r.range(1.13, 1.42));
    stem(
        b.mesh(Mat::Leaf, STRAW),
        point(0.97),
        tip,
        0.00144,
        0.00062,
        5,
    );
    let seed = b.mesh(Mat::Leaf, DOWN);
    let aged = r.unit() < 0.45;
    let centre = r.range(0.27, 0.81);
    for j in 0..if aged { 43 } else { 15 } {
        let t = if aged && j % 2 == 0 {
            centre + r.range(-0.14, 0.14)
        } else {
            r.range(0.075, 0.94)
        };
        let angle = j as f32 * 2.39;
        let radial = add(mul(cross_axis, angle.sin()), mul(side, angle.cos()));
        let root = add(point(t), mul(radial, radius * 0.80));
        let reach = if aged && j % 2 == 0 {
            r.range(0.006, 0.015)
        } else {
            r.range(0.002, 0.0045)
        };
        let outer = add(add(root, mul(radial, reach)), mul(a, r.range(0.002, 0.013)));
        blade(
            seed,
            root,
            outer,
            mul(radial, reach * 0.24),
            r.range(0.00025, 0.00092),
            0.29,
            3,
        );
    }
}

fn plume(b: &mut Batch, r: &mut Rng, from: P, axis: P, size: f32) {
    let end = add(from, mul(axis, size));
    let culm = b.mesh(Mat::Leaf, STRAW);
    stem(culm, from, end, 0.00182, 0.00042, 5);
    for k in 0..11 {
        let f = (k as f32 + r.range(0.36, 0.83)) / 11.;
        let u = lerp(from, end, f);
        let direction = radial(2.39 * k as f32 + r.range(-0.23, 0.24));
        let spread = size * (1. - f * 0.67) * r.range(0.17, 0.39);
        let v = add(
            add(u, mul(direction, spread)),
            mul(axis, size * r.range(0.12, 0.38)),
        );
        stem(culm, u, v, 0.00087, 0.00026, 4);
        for j in 0..6 {
            let at = lerp(u, v, (j as f32 + 0.81) / 6.);
            let tip = add(
                add(at, mul(axis, r.range(0.011, 0.035))),
                mul(radial(j as f32 * 2.41), 0.009),
            );
            blade(
                culm,
                at,
                tip,
                mul(direction, 0.002),
                0.00178,
                r.range(-0.52, 0.5),
                3,
            );
        }
    }
}

fn cattail(b: &mut Batch, r: &mut Rng, p: P, h: f32, fertile: bool) {
    let wind = radial(r.range(0., TAU));
    let reach = mul(wind, r.range(0.031, 0.208) * h);
    let axis = lift(add(p, reach), h);
    let knee = lift(add(p, mul(reach, 0.25)), h * 0.58);
    if fertile {
        bough(
            b.mesh(Mat::Leaf, SEDGE),
            &[(p, 0.0062), (knee, 0.0051), (axis, 0.0039)],
            8,
            0.7,
        );
        spike(b, r, axis, sub(axis, knee), h);
    }
    let spread = radial(r.range(0., TAU));
    for n in 0..8 {
        let alternating = if n % 2 == 0 { 1. } else { -1. };
        let blade_dir = unit(add(
            mul(spread, alternating),
            mul(wind, r.range(-0.4, 0.61)),
        ));
        let t = n as f32 / 8.;
        let root = add(p, mul(blade_dir, 0.019 * t));
        let side = add(
            mul(blade_dir, h * (0.093 + t * r.range(0.23, 0.49))),
            mul(reach, 0.79),
        );
        let end = lift(
            add(root, side),
            h * r.range(0.73, 1.18) * (1. - 0.65 * t * t),
        );
        let bow = lift(mul(side, -0.227), h * (0.04 + t * 0.23));
        let leaf = b.mesh(
            Mat::Leaf,
            if n == 7 && r.unit() < 0.44 {
                STRAW
            } else if n % 3 == 0 {
                RUSH
            } else {
                SEDGE
            },
        );
        blade(
            leaf,
            root,
            end,
            bow,
            r.range(0.0039, 0.0081),
            r.range(-0.87, 0.82),
            9,
        );
    }
}

fn reed(b: &mut Batch, r: &mut Rng, p: P, h: f32, flowering: bool) {
    let wind = radial(r.range(0., TAU));
    let stretch = mul(wind, r.range(0.094, 0.245) * h);
    let knee = lift(add(p, mul(stretch, 0.23)), h * 0.54);
    let end = lift(add(p, stretch), h);
    bough(
        b.mesh(Mat::Leaf, RUSH),
        &[(p, 0.0042), (knee, 0.0036), (end, 0.00198)],
        7,
        0.14,
    );
    if flowering {
        plume(b, r, end, unit(sub(end, knee)), h * 0.19);
    }
    let angle = r.range(0., TAU);
    for n in 0..8 {
        let f = (n as f32 + 1.) / 9.;
        let root = if f < 0.5 {
            lerp(p, knee, 2. * f)
        } else {
            lerp(knee, end, 2. * f - 1.)
        };
        let dir = radial(angle + PI * n as f32 + r.range(-0.33, 0.37));
        let sail = mul(dir, h * (1.12 - f * 0.54) * r.range(0.138, 0.267));
        let tip = lift(add(root, sail), h * (f * 0.19 - r.range(0.015, 0.109)));
        let col = if n < 2 {
            STRAW
        } else if n % 2 == 1 {
            SEDGE
        } else {
            RUSH
        };
        blade(
            b.mesh(Mat::Leaf, col),
            root,
            tip,
            lift(mul(sail, -0.052), h * 0.089),
            r.range(0.0065, 0.012),
            r.range(-0.75, 0.75),
            7,
        );
    }
}

pub(super) fn stand(r: &mut Rng, kind: usize) -> Batch {
    let mut batch = Batch::new();
    let angle = r.range(-PI, PI);
    let rushes = kind >= 6;
    let typha = kind < 3;
    let n = if rushes { 8 } else { 4 + kind % 3 };
    for j in 0..n {
        let phase = angle + j as f32 * 2.39;
        let area = r.range(0.022, 0.131);
        let root = [area * phase.cos(), -0.123, area * phase.sin()];
        let h = r.range(0.68, 1.21);
        if typha {
            cattail(&mut batch, r, root, h, j == 0 || j == 3 && kind == 2);
        } else if rushes {
            flora::tuft(&mut batch, r, root, h * 0.55, [SEDGE, RUSH], true);
        } else {
            reed(&mut batch, r, root, h * 1.12, j % 3 == 0);
        }
    }
    batch
}

/// Search the *triangulated* surface for the waterline on each bank. A
/// bend changes the density of each reed bed. Keep open gravel between beds.
pub(super) fn beds(plan: &Country, mut plant: impl FnMut(&mut Rng, P, usize)) {
    for side in [-1., 1.] {
        let mut r = Rng(botany::hash(
            plan.seed ^ if side < 0. { 0x3eb7_5821 } else { 0x49b8_0fd3 },
        ));
        let mut d = 66.;
        while d < 279. {
            d += r.range(0.144, 0.472);
            if (d - BRIDGE).abs() < 2. {
                continue;
            }
            let (c, w) = river(d);
            let density = noise(13.71 * side, d * 0.131) + 0.47 * noise(side * 0.51, d * 0.41);
            if density < -0.3 || r.unit() > 0.62 + density * 0.35 {
                continue;
            }
            let mut wet = c + side * (w - 1.42);
            let mut dry = c + side * (w + 1.11);
            if plan.height(wet, d) > WATER || plan.height(dry, d) < WATER {
                continue;
            }
            for _ in 0..8 {
                let x = (wet + dry) * 0.5;
                if plan.height(x, d) < WATER {
                    wet = x;
                } else {
                    dry = x;
                }
            }
            let bed = noise(side * 7.18, d * 0.25);
            let cluster = 1 + r.range(0., 3.1) as usize;
            for k in 0..cluster {
                let x = dry + side * (r.range(-0.244, 0.14) + k as f32 * 0.174);
                let u = d + r.range(-0.163, 0.214);
                let h = plan.height(x, u);
                if h < WATER - 0.366
                    || h > WATER + 0.291
                    || plan.road_distance(x, u) < 1.17
                    || x > 35.93 && u < 150.
                {
                    continue;
                }
                let kind = if h > WATER + 0.133 || bed < -0.47 {
                    6
                } else if bed > 0.34 {
                    0
                } else {
                    3
                };
                let choice = kind + r.range(0., 3.) as usize;
                plant(&mut r, [x, h, -u], choice);
            }
        }
    }
}
