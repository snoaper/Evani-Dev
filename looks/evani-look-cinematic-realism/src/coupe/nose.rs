//! Front lighting, oval air intake, door furniture and bullet mirrors.
use super::*;
use coachwork::{deck, deck_normal, side};

fn headlamp(b: &mut Batch, s: f32) {
    let at = [s * 0.665, 0.610, -1.899];
    let axis = unit([s * 0.121, 0.486, -0.880]);
    let (a, c) = frame(axis);
    let at_lens = |x: f32, y: f32, h: f32| add(at, add(mul(a, x), add(mul(c, y), mul(axis, h))));
    turn(
        b,
        VERMILION,
        at,
        axis,
        &[
            [0.086, -0.201],
            [0.116, -0.123],
            [0.126, -0.081],
            [0.124, -0.032],
            [0.114, -0.011],
            [0.108, -0.005],
            [0.103, -0.006],
        ],
        56,
    );
    turn(
        b,
        BLACK,
        at,
        axis,
        &[[0.108, -0.010], [0.107, 0.003], [0.103, 0.006], [0., 0.005]],
        56,
    );
    turn(
        b,
        CHROME,
        at,
        axis,
        &[
            [0.105, 0.001],
            [0.102, 0.009],
            [0.098, 0.014],
            [0.092, 0.015],
            [0.087, 0.011],
            [0.085, 0.004],
        ],
        60,
    );
    turn(
        b,
        (Mat::Metal, 0x939087),
        at,
        axis,
        &[
            [0.087, 0.006],
            [0.079, 0.009],
            [0.061, 0.017],
            [0.034, 0.023],
            [0., 0.026],
        ],
        48,
    );
    turn(
        b,
        (Mat::Glass, 0xb6b8a5),
        at,
        axis,
        &[
            [0.087, 0.014],
            [0.079, 0.018],
            [0.061, 0.026],
            [0.034, 0.032],
            [0., 0.035],
        ],
        48,
    );
    for j in -9..=9 {
        let x = j as f32 * 0.0085;
        let length = (0.084_f32.powi(2) - x * x).sqrt();
        line(b, CHROME, 10, 0.0012, |t| {
            let y = length * (2. * t - 1.);
            at_lens(x, y, 0.034 - 2.65 * (x * x + y * y))
        });
    }
    for k in 0..3 {
        let (y, x) = (TAU * k as f32 / 3.).sin_cos();
        let p = at_lens(0.096 * x, 0.096 * y, 0.013);
        bar(b, PEWTER, p, add(p, mul(axis, 0.0035)), 0.004, 8);
    }
    let marker = [s * 0.541, 0.403, -2.004];
    let front = [s * 0.083, 0., -1.];
    turn(
        b,
        STEEL,
        marker,
        front,
        &[[0.042, -0.028], [0.042, 0.007], [0.035, 0.014], [0., 0.011]],
        28,
    );
    turn(
        b,
        (Mat::Paint, 0xb94609),
        marker,
        front,
        &[[0.036, 0.009], [0.032, 0.018], [0.019, 0.023], [0., 0.026]],
        28,
    );
}

fn grille(b: &mut Batch) {
    let p = |x: f32, y: f32| [0.453 * x, 0.382 + 0.094 * y, -2.022 + 0.011 * x * x];
    let ring = |r: f32, t: f32| p(r * (TAU * t).cos(), r * (TAU * t).sin());
    line(b, SHUT, 112, 0.013, |t| ring(1.02, t));
    line(b, CHROME, 112, 0.006, |t| {
        add(ring(1., t), [0., 0., -0.010])
    });
    // Recessed mouth with real spaces between separate horizontal bars.
    patch(b, SHADOW, [64, 14], true, |u, v| {
        let x = u * 2. - 1.;
        let y = (v * 2. - 1.) * (1. - x * x * 0.999).sqrt();
        add(p(x, y), [0., 0., 0.012])
    });
    for i in -5..=5 {
        let y = i as f32 * 0.168;
        let x = (1. - y * y).sqrt();
        line(b, PEWTER, 40, 0.0026, |t| {
            add(p(mix(-x, x, t), y), [0., 0., 0.003])
        });
    }
    for i in -11..=11 {
        let x = i as f32 * 0.083;
        let y = (1. - x * x).sqrt();
        bar(
            b,
            STEEL,
            add(p(x, -y), [0., 0., 0.007]),
            add(p(x, y), [0., 0., 0.007]),
            0.0024,
            6,
        );
    }
    line(b, CHROME, 42, 0.004, |t| {
        add(p(t * 2. - 1., 0.), [0., 0., -0.003])
    });
}

fn mirror(b: &mut Batch, s: f32) {
    let mount = deck(s * 0.714, -0.666);
    let n = deck_normal(mount[0], mount[2]);
    turn(
        b,
        SHUT,
        mount,
        n,
        &[[0.039, -0.007], [0.038, 0.008], [0., 0.009]],
        24,
    );
    turn(
        b,
        PEWTER,
        mount,
        n,
        &[[0.034, 0.004], [0.030, 0.019], [0.011, 0.033], [0., 0.033]],
        24,
    );
    let at = [s * 0.877, 0.927, -0.576];
    let axis = unit([-s * 0.271, 0.022, 1.]);
    let lower = add(mount, mul(n, 0.022));
    let upper = add(at, [-s * 0.017, -0.046, -0.031]);
    line(b, PEWTER, 22, 0.010, |t| {
        bezier(
            [
                lower,
                add(lower, [0., 0.054, 0.]),
                add(upper, [-s * 0.019, -0.024, 0.]),
                upper,
            ],
            t,
        )
    });
    turn(
        b,
        OXBLOOD,
        at,
        axis,
        &[
            [0., -0.130],
            [0.013, -0.126],
            [0.033, -0.108],
            [0.051, -0.071],
            [0.057, -0.040],
            [0.057, -0.008],
            [0.055, 0.],
            [0.050, 0.001],
        ],
        36,
    );
    turn(
        b,
        PEWTER,
        at,
        axis,
        &[
            [0.057, -0.009],
            [0.057, 0.002],
            [0.054, 0.006],
            [0.049, 0.006],
            [0.048, 0.001],
        ],
        36,
    );
    turn(
        b,
        (Mat::Metal, 0x797b7e),
        at,
        axis,
        &[[0.050, 0.001], [0., 0.004]],
        36,
    );
}

fn door(b: &mut Batch, s: f32) {
    let boundary = |t: f32| {
        if t < 0.24 {
            let v = t / 0.24;
            side(s, mix(0.763, 0.304, smooth(v)), mix(-0.695, -0.579, v))
        } else if t < 0.76 {
            let v = (t - 0.24) / 0.52;
            side(s, 0.304 - 0.022 * (PI * v).sin(), mix(-0.579, 0.371, v))
        } else {
            let v = (t - 0.76) / 0.24;
            side(s, mix(0.304, 0.798, smooth(v)), mix(0.371, 0.556, v))
        }
    };
    line(b, SHUT, 100, 0.004, boundary);
    for (z, y) in [(-0.695, 0.763), (0.556, 0.798)] {
        let p = side(s, y, z);
        line(b, SHUT, 20, 0.004, |v| deck(mix(p[0], s * 0.679, v), z));
    }
    line(b, SHUT, 54, 0.0027, |v| {
        deck(s * 0.718, mix(-0.691, 0.557, v))
    });
    for z in [0.218, 0.356] {
        let p = side(s, 0.680, z);
        turn(
            b,
            STEEL,
            p,
            [s, 0., 0.],
            &[[0.022, -0.006], [0.020, 0.009], [0.014, 0.017], [0., 0.018]],
            22,
        );
    }
    line(b, CHROME, 24, 0.008, |t| {
        add(
            side(s, 0.682, mix(0.218, 0.356, t)),
            [s * (0.012 + 0.019 * (PI * t).sin()), 0., 0.],
        )
    });
    let lock = side(s, 0.631, 0.362);
    turn(
        b,
        CHROME,
        lock,
        [s, 0., 0.],
        &[[0.011, -0.002], [0.010, 0.006], [0., 0.008]],
        18,
    );
    bar(
        b,
        SHUT,
        add(lock, [s * 0.008, 0.004, 0.]),
        add(lock, [s * 0.008, -0.005, 0.]),
        0.0014,
        6,
    );
    // Quarter-panel cooling slots angled back into the low-pressure wake.
    for j in 0..3 {
        let start = 0.508 + j as f32 * 0.062;
        let vent = |t: f32| side(s, mix(0.367, 0.573, t), start + 0.057 * t);
        line(b, SHUT, 14, 0.015, vent);
        line(b, OXBLOOD, 14, 0.009, |t| {
            add(vent(t), [s * 0.010, 0., 0.012])
        });
    }
}

pub(super) fn hardware(b: &mut Batch) {
    grille(b);
    for s in [-1., 1.] {
        headlamp(b, s);
        mirror(b, s);
        door(b, s);
        line(b, SHUT, 54, 0.003, |t| {
            deck(s * (0.427 + 0.031 * t), mix(-1.879, -1.011, t))
        });
        for j in 0..7 {
            let z = -1.416 + j as f32 * 0.035;
            let vent = |t: f32| deck(s * mix(0.152, 0.349, t), z);
            line(b, SHUT, 20, 0.0062, vent);
            line(b, VERMILION, 20, 0.0063, |t| {
                add(vent(t), [0., 0.002, -0.006])
            });
        }
    }
    line(b, SHUT, 72, 0.003, |t| {
        deck(mix(-0.427, 0.427, t), -1.879 - 0.021 * (PI * t).sin())
    });
}
