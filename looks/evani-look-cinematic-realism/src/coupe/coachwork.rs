//! A transverse loft, with a low centre deck nestled between the wings.
//! The folded wheel returns and closing faces use the same boundary curves.
use super::*;

// Z, half beam, centre crown, inner swage, wing crest, spring line, lower edge.
const PLAN: &[[f32; 7]] = &[
    [-1.996, 0.622, 0.501, 0.488, 0.509, 0.415, 0.282],
    [-1.984, 0.691, 0.539, 0.527, 0.548, 0.437, 0.264],
    [-1.946, 0.760, 0.569, 0.558, 0.597, 0.459, 0.247],
    [-1.840, 0.842, 0.606, 0.598, 0.679, 0.518, 0.218],
    [-1.640, 0.896, 0.648, 0.641, 0.773, 0.656, 0.197],
    [-1.422, 0.923, 0.694, 0.676, 0.827, 0.727, 0.187],
    [-1.193, 0.928, 0.750, 0.725, 0.848, 0.738, 0.184],
    [-0.966, 0.898, 0.796, 0.755, 0.824, 0.716, 0.178],
    [-0.730, 0.861, 0.801, 0.757, 0.794, 0.673, 0.172],
    [-0.400, 0.842, 0.789, 0.749, 0.778, 0.644, 0.166],
    [-0.035, 0.841, 0.774, 0.747, 0.779, 0.635, 0.164],
    [0.284, 0.861, 0.778, 0.766, 0.808, 0.650, 0.171],
    [0.518, 0.898, 0.806, 0.798, 0.865, 0.702, 0.185],
    [0.767, 0.952, 0.864, 0.835, 0.923, 0.754, 0.210],
    [0.987, 0.983, 0.912, 0.853, 0.958, 0.779, 0.243],
    [1.171, 0.995, 0.916, 0.856, 0.960, 0.777, 0.267],
    [1.350, 0.991, 0.893, 0.833, 0.940, 0.766, 0.288],
    [1.513, 0.973, 0.861, 0.812, 0.894, 0.728, 0.306],
    [1.662, 0.933, 0.809, 0.779, 0.821, 0.682, 0.320],
    [1.778, 0.873, 0.774, 0.752, 0.764, 0.648, 0.329],
    [1.839, 0.819, 0.761, 0.744, 0.746, 0.631, 0.335],
    [1.877, 0.764, 0.746, 0.737, 0.736, 0.617, 0.342],
    [1.899, 0.703, 0.724, 0.721, 0.719, 0.609, 0.354],
];

const NOSE: f32 = -1.996;
pub(super) const TAIL: f32 = 1.899;
const CUT: f32 = 0.412;
const FLOOR: f32 = 0.467;

pub(super) fn cowl_z(u: f32, d: f32) -> f32 {
    let reach = if d > 0. { 1.115 } else { 1.142 };
    d * (reach - 0.142 * u * u - 0.139 * u.powi(10))
}

#[derive(Clone, Copy)]
struct Section {
    z: f32,
    w: f32,
    mid: f32,
    valley: f32,
    crest: f32,
    edge: f32,
    sill: f32,
}

/// Unequally spaced body stations. The harmonic mean at each knot keeps the
/// tangent continuous without introducing flat spots or a ripple at extrema.
fn section(z: f32) -> Section {
    let i = PLAN.partition_point(|p| p[0] < z).clamp(1, PLAN.len() - 1);
    let [a, b, c, d] = [
        PLAN[i.saturating_sub(2)],
        PLAN[i - 1],
        PLAN[i],
        PLAN[(i + 1).min(PLAN.len() - 1)],
    ];
    let span = c[0] - b[0];
    let t = ((z - b[0]) / span).clamp(0., 1.);
    let field = |k: usize| {
        let slope = |p: [f32; 7], q: [f32; 7]| (q[k] - p[k]) / (q[0] - p[0]);
        let m = slope(b, c);
        let join = |r: f32| if m * r > 0. { 2. * m * r / (m + r) } else { 0. };
        let m0 = if i == 1 { m } else { join(slope(a, b)) };
        let m1 = if i == PLAN.len() - 1 {
            m
        } else {
            join(slope(c, d))
        };
        mix(b[k], c[k], smooth(t)) + span * t * (1. - t) * (m0 * (1. - t) - m1 * t)
    };
    Section {
        z,
        w: field(1),
        mid: field(2),
        valley: field(3),
        crest: field(4),
        edge: field(5),
        sill: field(6),
    }
}

impl Section {
    fn crown(self, u: f32) -> P {
        let a = u.abs();
        let (x, y) = if a < 0.548 {
            (a, mix(self.mid, self.valley, smooth(a / 0.548)))
        } else if a < 0.804 {
            (a, mix(self.valley, self.crest, smooth((a - 0.548) / 0.256)))
        } else {
            let (s, c) = ((a - 0.804) / 0.196 * FRAC_PI_2).sin_cos();
            (0.804 + 0.196 * s, mix(self.edge, self.crest, c))
        };
        [u.signum() * self.w * x, y, self.z]
    }
    fn foot(self) -> f32 {
        let (centre, r) = if self.z < 0. { (FZ, FR) } else { (RZ, RR) };
        let d = ((self.z - centre) / CUT).abs();
        if d >= 1. {
            return self.sill;
        }
        let spring = mix(self.sill, r - 0.012, smooth((1. - d) * 25.));
        spring + (r + 0.052) * (1. - d * d).sqrt()
    }
    fn flank(self, sign: f32, v: f32) -> P {
        let y = mix(self.foot(), self.edge, v);
        let t = (self.edge - y) / (self.edge - self.sill);
        let tuck =
            (0.065 + 0.082 * smooth((0.93 - self.z.abs()) / 0.39)) * t * t + 0.044 * t.powi(7);
        let lip = 0.009
            * smooth((0.052 - (y - self.foot())) / 0.052)
            * smooth((CUT - ((self.z - FZ).abs().min((self.z - RZ).abs()))) / 0.035);
        [sign * (self.w - tuck + lip), y, self.z]
    }
}

/// Point on the top skin at a given lateral coordinate and longitudinal station.
pub(super) fn deck(x: f32, z: f32) -> P {
    let q = section(z);
    let a = (x.abs() / q.w).min(1.);
    let t = if a < 0.804 {
        a
    } else {
        0.804 + 0.196 * ((a - 0.804) / 0.196).min(1.).asin() / FRAC_PI_2
    };
    q.crown(x.signum() * t)
}

pub(super) fn deck_normal(x: f32, z: f32) -> P {
    unit(cross(
        sub(deck(x, z + 0.002), deck(x, z - 0.002)),
        sub(deck(x + 0.002, z), deck(x - 0.002, z)),
    ))
}

pub(super) fn side(sign: f32, y: f32, z: f32) -> P {
    let q = section(z);
    if y > q.edge {
        let a = ((y - q.edge) / (q.crest - q.edge)).min(1.);
        return [sign * q.w * (0.804 + 0.196 * (1. - a * a).sqrt()), y, z];
    }
    q.flank(sign, ((y - q.foot()) / (q.edge - q.foot())).clamp(0., 1.))
}

// Cluster the longitudinal samples at the ends of the wheel openings.
const STEPS: usize = 304;
fn station(t: f32) -> f32 {
    let k = t * STEPS as f32;
    let bend = |i: f32, n: f32, z: f32| z - CUT * ((k - i) / n * PI).cos();
    if k < 30. {
        mix(NOSE, FZ - CUT, k / 30.)
    } else if k < 110. {
        bend(30., 80., FZ)
    } else if k < 190. {
        mix(FZ + CUT, RZ - CUT, (k - 110.) / 80.)
    } else if k < 270. {
        bend(190., 80., RZ)
    } else {
        mix(RZ + CUT, TAIL, (k - 270.) / 34.)
    }
}

fn tail_depth(x: f32, y: f32, crown: f32) -> f32 {
    let lamp = (x.abs() - 0.595).hypot(y - 0.630);
    let tray = (x.abs() - 0.211).max((y - 0.552).abs() - 0.073);
    TAIL + 0.030 * crown - 0.023 * smooth((0.078 - lamp) / 0.026) - 0.011 * smooth(-tray / 0.013)
}

/// Invert the closing panel's transverse parameter to seat small fittings
/// against the skin including the dished lamp wells and number recess.
pub(super) fn transom(x: f32, y: f32) -> P {
    let q = section(TAIL);
    let bottom = q.flank(1., 0.)[0];
    let mut a = x / q.w;
    let mut v = 0.;
    for _ in 0..6 {
        let hi = q.crown(a);
        v = (y - q.sill) / (hi[1] - q.sill);
        let x_at = mix(a * bottom, hi[0], v) + a * (q.flank(1., v)[0] - mix(bottom, q.w, v));
        a = ((x - x_at) / q.w + a).clamp(-1., 1.);
    }
    [x, y, tail_depth(x, y, (1. - a * a) * 4. * v * (1. - v))]
}

fn closing(b: &mut Batch, rear: bool) {
    let q = section(if rear { TAIL } else { NOSE });
    let lower = q.flank(1., 0.);
    patch(b, SHADOW, [1, 1], !rear, |u, v| {
        [(2. * u - 1.) * FLOOR, q.sill - 0.014 * (1. - v), q.z]
    });
    for s in [-1., 1.] {
        let inner = [s * FLOOR, q.sill, q.z];
        let upper = [s * FLOOR, q.sill + 0.014, q.z];
        let edge = [s * (lower[0] - 0.022), q.sill, q.z];
        if rear == (s > 0.) {
            b.tri(SHADOW.0, SHADOW.1, inner, edge, upper)
        } else {
            b.tri(SHADOW.0, SHADOW.1, inner, upper, edge)
        }
    }
    patch(
        b,
        if rear { OXBLOOD } else { VERMILION },
        [176, 58],
        !rear,
        |u, v| {
            let a = u * 2. - 1.;
            let hi = q.crown(a);
            let side = q.flank(1., v);
            let x = mix(a * lower[0], hi[0], v) + a * (side[0] - mix(lower[0], q.w, v));
            let y = mix(q.sill, hi[1], v);
            let crown = (1. - a * a) * 4. * v * (1. - v);
            let z = if rear {
                tail_depth(x, y, crown)
            } else {
                let inlet = (x / 0.456).hypot((y - 0.382) / 0.094);
                NOSE - 0.028 * crown + 0.058 * smooth((1. - inlet) / 0.18)
            };
            [x, y, z]
        },
    );
}

pub(super) fn skin(b: &mut Batch) {
    // Share samples between all the longitudinal strips, including the folded
    // returns. Keep the centre floor clear of the rolling/steering envelopes.
    let rows = (0..=STEPS)
        .map(|i| section(station(i as f32 / STEPS as f32)))
        .collect::<Vec<_>>();
    let row = |v: f32| rows[(v * STEPS as f32).round() as usize];
    patch(b, VERMILION, [176, STEPS], true, |u, v| {
        let mut p = row(v).crown(2. * u - 1.);
        // Turn the inner wings down into a full-depth passenger cell and
        // engine bay. The transom immediately below the backlight is solid.
        let u = p[0] / 0.682;
        let opening = smooth((p[2] - cowl_z(u, -1.) - 0.054) / 0.081)
            * smooth((cowl_z(u, 1.) - 0.054 - p[2]) / 0.061)
            * smooth((0.654 - p[0].abs()) / 0.069);
        p[1] = mix(p[1], 0.252, opening);
        p
    });
    for s in [-1., 1.] {
        patch(b, VERMILION, [28, STEPS], s < 0., |u, v| row(v).flank(s, u));
        patch(b, OXBLOOD, [4, STEPS], s < 0., |u, v| {
            let p = row(v).flank(s, 0.);
            add(p, [-s * 0.022 * (1. - u), -0.005 * (PI * u).sin(), 0.])
        });
        patch(b, BLACK, [10, STEPS], s < 0., |u, v| {
            let q = row(v);
            let edge = q.flank(s, 0.);
            [
                mix(s * FLOOR, edge[0] - 0.022 * s, u),
                mix(q.foot() + 0.014, edge[1], u),
                q.z,
            ]
        });
        patch(b, SHADOW, [5, STEPS], s < 0., |u, v| {
            let q = row(v);
            [s * FLOOR, mix(q.sill - 0.014, q.foot() + 0.014, u), q.z]
        });
        for axle in [FZ, RZ] {
            let arch = |t: f32| {
                let q = section(axle - CUT * (t * PI).cos());
                add(q.flank(s, 0.), [s * 0.0007, 0.003, 0.])
            };
            line(b, VERMILION, 80, 0.0056, arch);
            line(b, SHUT, 80, 0.0031, |t| {
                add(arch(t), [-s * 0.006, -0.006, 0.])
            });
        }
        // External sill seam with a rolled edge under the door.
        line(b, OXBLOOD, 64, 0.009, |t| {
            side(s, 0.235, mix(-0.763, 0.741, t))
        });
        line(b, PEWTER, 64, 0.003, |t| {
            add(side(s, 0.241, mix(-0.761, 0.739, t)), [s * 0.004, 0., 0.])
        });
    }
    patch(b, SHADOW, [1, STEPS], false, |u, v| {
        let q = row(v);
        [(2. * u - 1.) * FLOOR, q.sill - 0.014, q.z]
    });
    closing(b, false);
    closing(b, true);
}
