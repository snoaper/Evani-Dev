//! Dry-laid limestone. Each block has a battered shoulder, a broken bedding
//! plane, flake-sized facets and an independent grain direction.
use super::*;

const BEDS: [u32; 9] = [
    0x4c4941, 0x5c564e, 0x676056, 0x746e64, 0x83796b, 0x908679, 0xa59a84, 0xb3a38b, 0xc0ad90,
];
const MOSS: [u32; 3] = [0x494822, 0x626128, 0x818039];

#[derive(Clone, Copy)]
enum Fracture {
    Pebble,
    Wall,
    Boulder,
}

struct Stone {
    at: P,
    radii: P,
    yaw: f32,
    color: usize,
    style: Fracture,
}

fn signed_pow(x: f32, t: f32) -> f32 {
    x.abs().powf(t).copysign(x)
}
fn rock(b: &mut Batch, r: &mut Rng, stone: Stone) {
    let Stone {
        at,
        radii: [rx, ry, rz],
        yaw,
        color,
        style,
    } = stone;
    let (steps, around, shape, abrasion) = match style {
        Fracture::Pebble => (3, 7, 0.82, 0.19),
        Fracture::Wall => (6, 16, 0.39, 0.10),
        Fracture::Boulder => (14, 34, 0.67, 0.095),
    };
    let (s, c) = yaw.sin_cos();
    let (lean, tilt, twist) = (
        r.range(-0.15, 0.15),
        r.range(-0.15, 0.15),
        r.range(-0.18, 0.18),
    );
    let offset = r.range(0., 35.);
    let height_shape = shape * 0.88;
    let mut ring = Vec::with_capacity(around);
    let mut last = Vec::with_capacity(around);
    let mut angles = Vec::with_capacity(around);
    for j in 0..around {
        let a = TAU * (j as f32 + r.range(-0.24, 0.24)) / around as f32;
        angles.push((a, r.range(1. - abrasion, 1. + abrasion)));
    }
    for i in 0..steps {
        let k = i as f32 / (steps - 1) as f32;
        let phi = (k - 0.5) * (PI - 0.24);
        let y = signed_pow(phi.sin(), height_shape);
        let width = phi.cos().powf(shape);
        ring.clear();
        for &(angle, flake) in &angles {
            let (sn, cs) = (angle + y * twist).sin_cos();
            let rough = 1.
                + abrasion * noise(cs * 3. + offset, 2.1 * y + sn)
                + r.range(-abrasion, abrasion) * 0.46;
            let x = signed_pow(cs, shape) * width * rough * flake;
            let z = -signed_pow(sn, shape) * width * rough * flake;
            let chip = 0.075 * noise(x * 5. + z * 3. + offset, y * 4. + z);
            let u = (x + y * lean) * rx;
            let v = (y + x * tilt + z * twist + chip) * ry;
            let w = (z + y * tilt) * rz;
            ring.push(add(at, [u * c + w * s, v, w * c - u * s]));
        }
        let hub = add(
            at,
            [
                y * lean * rx * c + y * tilt * rz * s,
                y * ry,
                -y * lean * rx * s + y * tilt * rz * c,
            ],
        );
        for j in 0..around {
            let next = (j + 1) % around;
            let beam = r.unit();
            let light = if k > 0.81 && beam < 0.37 { 1 } else { 0 };
            let shade = if k < 0.4 && beam < 0.5 || beam > 0.935 {
                1
            } else {
                0
            };
            let shade_index = (color + light).saturating_sub(shade).min(BEDS.len() - 1);
            let col = BEDS[shade_index];
            if i == 0 {
                b.tri(Mat::Rock, col, hub, ring[next], ring[j]);
            } else {
                let (a, t, u, v) = (last[j], last[next], ring[next], ring[j]);
                // Bedding planes fracture on the short diagonal.
                if dot(sub(a, u), sub(a, u)) < dot(sub(t, v), sub(t, v)) {
                    b.tri(Mat::Rock, col, a, t, u);
                    b.tri(Mat::Rock, col, a, u, v);
                } else {
                    b.tri(Mat::Rock, col, a, t, v);
                    b.tri(Mat::Rock, col, t, u, v);
                }
                if i + 1 == steps {
                    b.tri(Mat::Rock, col, hub, ring[j], ring[next]);
                }
                if matches!(style, Fracture::Boulder) && k > 0.46 && beam < 0.055 {
                    // Lichen colonies follow the stone rather than facing the camera.
                    let n = unit(cross(sub(t, a), sub(v, a)));
                    let rise = mul(n, 0.002);
                    b.tri(
                        Mat::Meadow,
                        r.pick(&MOSS),
                        add(lerp(a, t, 0.16), rise),
                        add(lerp(t, v, 0.16), rise),
                        add(lerp(a, v, 0.89), rise),
                    );
                }
            }
        }
        std::mem::swap(&mut last, &mut ring);
    }
}

fn wall_x(d: f32) -> f32 {
    knot(
        &[
            (2.5, -3.15),
            (3.1, -2.62),
            (3.74, -2.24),
            (4.34, -1.89),
            (5.16, -1.58),
            (5.86, -1.24),
            (6.65, -1.08),
        ],
        d,
    )
}
fn wall(b: &mut Batch, r: &mut Rng, h: Ground<'_>) {
    // Two loosely bonded leaves with occasional through-stones. A sunken core
    // darkens the interior joints while the broken upper courses admit daylight.
    let limits = [6.62, 6.45, 6.04, 5.76, 5.41, 4.76];
    for (row, &limit) in limits.iter().enumerate() {
        let mut d = 2.46 + r.range(-0.12, 0.15);
        while d < limit {
            let len = r.range(0.255, 0.528) * if row == 5 { 0.64 } else { 1. };
            let next = (d + len).min(limit + 0.04);
            if next - d < 0.071 {
                break;
            }
            let dx = wall_x(next) - wall_x(d);
            let dz = next - d;
            let yaw = dz.atan2(dx);
            let a = (d + next) * 0.5;
            let x = wall_x(a);
            let ground = h(x, a);
            let length = dx.hypot(dz);
            let bed = ground + row as f32 * 0.181 - 0.062;
            let topmost = limits.get(row + 1).is_none_or(|&end| a >= end);
            if !topmost {
                b.block_yaw(
                    Mat::Rock,
                    BEDS[0],
                    [x, bed + 0.082, -a],
                    [length + 0.036, 0.222, 0.29],
                    0.,
                    yaw,
                );
            }
            // The top survives unevenly. Missing caps leave a notch in the skyline.
            if row == 5 && (a < 3.25 || (3.87..4.17).contains(&a) || r.unit() < 0.17) {
                d = next;
                continue;
            }
            let through = topmost || r.unit() < 0.36;
            for k in 0..if through { 1 } else { 2 } {
                let side = if through {
                    0.
                } else if k == 0 {
                    0.116
                } else {
                    -0.116
                };
                let offset = side + r.range(-0.025, 0.025);
                let height = if topmost {
                    r.range(0.074, 0.144)
                } else {
                    r.range(0.092, 0.117)
                };
                let at = [
                    x + offset * yaw.sin(),
                    bed + height + r.range(-0.022, 0.019),
                    -a + offset * yaw.cos(),
                ];
                let block = Stone {
                    at,
                    radii: [
                        length * 0.526,
                        height,
                        if through {
                            r.range(0.214, 0.248)
                        } else {
                            r.range(0.112, 0.139)
                        },
                    ],
                    yaw: yaw + r.range(-0.13, 0.12),
                    color: r.range(1., if topmost { 6.1 } else { 5.7 }) as usize,
                    style: Fracture::Wall,
                };
                rock(b, r, block);
                if topmost || (row < 2 && r.unit() < 0.2) {
                    let pos = add(at, [0., height * 0.84, 0.]);
                    let col = r.pick(&MOSS);
                    b.ellipsoid(
                        Mat::Meadow,
                        col,
                        pos,
                        [length * r.range(0.12, 0.4), 0.033, r.range(0.046, 0.105)],
                        9,
                    );
                }
            }
            d = next;
        }
    }
}

fn stone_field(b: &mut Batch, r: &mut Rng, h: Ground<'_>) {
    for &(x, d, a, half, depth, heading) in &[
        (1.81, 2.94, 0.88, 0.64, 0.351, -0.045),
        (2.31, 2.92, 0.58, 0.63, 0.29, 0.13),
        (1.52, 2.56, 0.53, 0.39, 0.41, 0.25),
        (2.88, 2.84, 0.65, 0.49, 0.36, -0.22),
        (4.02, 6.87, 0.54, 0.27, 0.36, -0.14),
        (3.36, 8.74, 0.52, 0.66, 0.48, 0.68),
        (3.84, 9.12, 0.64, 0.36, 0.75, 0.14),
        (4.62, 8.82, 0.38, 0.29, 0.34, 0.25),
        (5.16, 9.53, 0.69, 0.61, 0.62, 0.41),
        (5.98, 9.21, 0.77, 0.41, 0.9, -0.78),
        (-1.09, 3.54, 0.22, 0.101, 0.19, 0.34),
        (-0.87, 3.71, 0.19, 0.075, 0.25, -0.04),
        (-1.12, 4.93, 0.24, 0.106, 0.24, 1.05),
        (-4.65, 6.85, 0.72, 0.45, 0.54, 0.83),
        (-5.47, 6.81, 0.96, 0.41, 0.82, 1.06),
    ] {
        let height = h(x, d) + 0.13 * half;
        let block = Stone {
            at: [x, height, -d],
            radii: [a, half, depth],
            yaw: heading,
            color: r.range(2.1, 5.6) as usize,
            style: Fracture::Boulder,
        };
        rock(b, r, block);
    }
    for _ in 0..2000 {
        let d = r.range(2.4, 11.8);
        let (cx, half) = trail(d);
        let x = cx + half * r.range(-2.6, 2.6);
        let dist = tread(x, d);
        let edge = 1. - ease(0., 0.93, (dist - 1.11).abs());
        if r.unit() > 0.33 + 0.53 * edge {
            continue;
        }
        let size = r.range(0.013, 0.075) * (0.65 + 0.79 * edge);
        let rise = r.range(0.19, 0.54) * size;
        let block = Stone {
            at: [x, h(x, d) + rise * 0.19, -d],
            radii: [size, rise, size * r.range(0.49, 1.24)],
            yaw: r.range(-PI, PI),
            color: r.range(2.5, 8.4) as usize,
            style: Fracture::Pebble,
        };
        rock(b, r, block);
    }
    for _ in 0..164 {
        let d = r.range(7.4, 44.);
        let x = r.range(-0.76, 0.73) * d;
        if x.abs() < 2. || tread(x, d) < 1.76 || (d < 12. && x > 0. && x < 3.2) {
            continue;
        }
        let scale = r.range(0.097, 0.42) * (0.73 + d * 0.057);
        let block = Stone {
            at: point(x, d, h),
            radii: [
                scale,
                scale * r.range(0.34, 0.86),
                scale * r.range(0.46, 1.2),
            ],
            yaw: r.range(-PI, PI),
            color: r.range(2., 6.6) as usize,
            style: Fracture::Wall,
        };
        rock(b, r, block);
    }
}

pub(super) fn outcrops(b: &mut Batch, r: &mut Rng, h: Ground<'_>) {
    stone_field(b, r, h);
    wall(b, r, h);
}

/// Bank gravel is deposited in crescents at a bend. Intermittent groups
/// extend below the waterline, with the largest stones on the outer edge.
pub(super) fn bars(b: &mut Batch, plan: &Country, trunks: &mut Vec<P>) {
    use evani_world_engram::uplands::{BRIDGE, WATER, river, river_bank};
    let mut r = Rng(plan.seed ^ 0xf18287ac);
    for side in [-1., 1.] {
        let mut d = 66.;
        while d < 219. {
            d += r.range(1.42, 5.6);
            let bend = river(d + 6.).0 - 2. * river(d).0 + river(d - 6.).0;
            let density = if side * bend > 0. { 0.83 } else { 0.52 };
            if r.unit() > density {
                continue;
            }
            let radius = r.range(0.94, 3.8);
            let count = (r.range(19., 59.) * radius) as usize;
            for k in 0..count {
                let t = r.range(-1., 1.);
                let s = d + t * radius;
                let (centre, width) = river(s);
                let patch = (1. - t * t).max(0.);
                let margin = r.range(-0.17, 0.93) * patch + 0.12;
                let x = centre + side * (width + margin);
                if (s - BRIDGE).abs() < 1.29
                    || plan.road_distance(x, s) < 1.9
                    || river_bank(x, s).abs() > 1.4
                {
                    continue;
                }
                let y = plan.height(x, s);
                if !(WATER - 0.18..WATER + 0.49).contains(&y) {
                    continue;
                }
                let big = k % 19 == 0;
                let length = if big {
                    r.range(0.125, 0.47)
                } else {
                    r.range(0.012, 0.094)
                };
                let dy = length * r.range(0.37, 0.71);
                let across = length * r.range(0.57, 0.89);
                let yaw = r.range(-0.42, 0.63) + (river(s + 0.5).0 - river(s - 0.5).0).atan();
                let color = if y < WATER + 0.14 {
                    1 + r.range(0., 2.8) as usize
                } else {
                    3 + r.range(0., 4.7) as usize
                };
                rock(
                    b,
                    &mut r,
                    Stone {
                        at: [x, y - dy * 0.26, -s],
                        radii: [across, dy, length],
                        yaw,
                        color,
                        style: if big {
                            Fracture::Boulder
                        } else {
                            Fracture::Pebble
                        },
                    },
                );
                if dy > 0.205 {
                    trunks.push([x, s, 0.16 + across]);
                }
            }
        }
    }
}
