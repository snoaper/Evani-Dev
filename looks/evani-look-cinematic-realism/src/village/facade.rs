//! Cut the envelope around each actual casement, hatch and transom.
//! All levels refer to the outside pavement, including the uphill landing.
use super::*;

pub(super) struct Elevation {
    pub width: f32,
    pub eave: f32,
    pub lime: u32,
    pub beam: bool,
    pub entrance: bool,
    pub gable: f32,
}

fn panel(b: &mut Batch, f: Frame, m: Mat, col: u32, rect: [f32; 4]) {
    let [l, a, h, d] = rect;
    b.quad(
        m,
        col,
        f.at(l, a, 0.),
        f.at(h, a, 0.),
        f.at(h, d, 0.),
        f.at(l, d, 0.),
    );
}

fn returns(b: &mut Batch, f: Frame, w: f32, h: f32, depth: f32) {
    let x = w * 0.5;
    for s in [-1., 1.] {
        let l = x * s;
        let y = if s > 0. { h } else { 0. };
        let u = h - y;
        b.quad(
            Rock,
            STONE[4],
            f.at(l, y, 0.),
            f.at(l, y, -depth),
            f.at(l, u, -depth),
            f.at(l, u, 0.),
        );
        b.quad(
            Rock,
            STONE[1],
            f.at(l, y, 0.),
            f.at(-l, y, 0.),
            f.at(-l, y, -depth),
            f.at(l, y, -depth),
        );
    }
}

fn shutter(b: &mut Batch, r: &mut Rng, f: Frame, w: f32, h: f32, s: f32, paint: u32) {
    let pivot = f.shifted(s * (w + 0.084), 0., 0.061, -s * r.range(0.077, 0.438));
    let end = w * 0.959;
    for i in 0..4 {
        let x = s * end * (i as f32 + 0.5) * 0.25;
        pivot.timber(b, paint, [x, h * 0.5, 0.], [end * 0.241, h, 0.029]);
    }
    for y in [0.151 * h, 0.844 * h] {
        pivot.timber(b, OAK[1], [s * end * 0.5, y, 0.023], [end, 0.067, 0.027]);
        pivot.part(
            b,
            Metal,
            IRON,
            [s * end * 0.427, y, 0.041],
            [end * 0.881, 0.025, 0.014],
        );
        b.rod(
            Metal,
            IRON,
            pivot.at(0., y - 0.047, 0.031),
            pivot.at(0., y + 0.05, 0.031),
            0.017,
            8,
        );
        for x in [0.167, 0.699] {
            b.ellipsoid(Metal, BRASS, pivot.at(s * end * x, y, 0.052), [0.019; 3], 7);
        }
    }
    pivot.rail(
        b,
        paint,
        [s * 0.035, 0.178 * h, 0.028],
        [s * (end - 0.044), 0.806 * h, 0.028],
        0.021,
        0.031,
    );
}

fn window(b: &mut Batch, r: &mut Rng, f: Frame, w: f32, h: f32, paint: Option<u32>) {
    let half = w * 0.5;
    returns(b, f, w, h, 0.107);
    buildings::casement(b, r, f.shifted(0., 0., -0.145, 0.), w, h, false);
    for s in [-1., 1.] {
        f.timber(
            b,
            OAK[1],
            [half * s, h * 0.5, -0.029],
            [0.067, h + 0.097, 0.145],
        );
        if let Some(col) = paint {
            shutter(b, r, f, half, h, s, col);
        }
    }
    let ledge = r.pick(PALE);
    f.part(
        b,
        Rock,
        ledge,
        [0., -0.091, 0.031],
        [w + 0.24, 0.076, 0.253],
    );
    f.part(
        b,
        Rock,
        STONE[2],
        [0., -0.125, 0.022],
        [w + 0.17, 0.041, 0.19],
    );
    f.timber(b, OAK[2], [0., h + 0.066, 0.018], [w + 0.221, 0.111, 0.156]);
    f.timber(b, OAK[4], [0., h + 0.122, 0.052], [w + 0.252, 0.029, 0.12]);
    for s in [-1., 1.] {
        f.part(
            b,
            Metal,
            IRON,
            [s * (half + 0.063), h + 0.062, 0.102],
            [0.027, 0.049, 0.021],
        );
    }
}

fn door(b: &mut Batch, r: &mut Rng, f: Frame, w: f32, h: f32) {
    let x = w * 0.5;
    returns(b, f, w, h, 0.181);
    buildings::door(b, r, f.shifted(0., 0., -0.245, 0.), w, h);
    // A fanlight sits below a shallow arch. The leaded panes and the
    // wedges of limestone share one intrados.
    let rise = 0.197;
    let centre = f.at(0., h, -0.121);
    for i in 0..9 {
        let a = PI * i as f32 / 9.;
        let t = PI * (i + 1) as f32 / 9.;
        let point = |theta: f32, offset: f32, z: f32| {
            f.at(
                (x + offset) * theta.cos(),
                h + (rise + offset) * theta.sin(),
                z,
            )
        };
        b.tri(
            Glass,
            0x414846,
            centre,
            point(a, 0., -0.121),
            point(t, 0., -0.121),
        );
        b.rod(Metal, IRON, centre, point(a, 0.028, -0.091), 0.009, 7);
        b.quad(
            Rock,
            MORTAR,
            point(a, 0., 0.025),
            point(t, 0., 0.025),
            point(t, 0., -0.159),
            point(a, 0., -0.159),
        );
        let z = if i == 4 { 0.139 } else { r.range(0.074, 0.109) };
        let d = if i == 4 { 0.19 } else { 0.134 };
        let col = r.pick(PALE);
        hewn(
            b,
            r,
            col,
            [
                point(a + 0.009, 0., z),
                point(a + 0.009, d, z),
                point(t - 0.009, d, z),
                point(t - 0.009, 0., z),
            ],
            z + 0.039,
            0.012,
        );
        let p = point(a, 0., 0.);
        let q = point(t, 0., 0.);
        b.quad(
            Plaster,
            LIME[2],
            p,
            f.at(x * a.cos(), h + rise + 0.08, 0.),
            f.at(x * t.cos(), h + rise + 0.08, 0.),
            q,
        );
    }
    for s in [-1., 1.] {
        let step = h / 8.;
        for i in 0..8 {
            let d = i as f32 * step;
            let y = d + step - 0.007;
            let x = (x + 0.071) * s;
            let k = r.range(0.067, 0.093);
            let col = r.pick(STONE);
            hewn(
                b,
                r,
                col,
                [
                    f.at(x - k, d, 0.068),
                    f.at(x + k, d, 0.068),
                    f.at(x + k, y, 0.068),
                    f.at(x - k, y, 0.068),
                ],
                0.132,
                0.013,
            );
        }
        f.part(
            b,
            Rock,
            PALE[1],
            [(x + 0.069) * s, h, 0.024],
            [0.221, 0.084, 0.257],
        );
    }
    let lip = x + 0.191;
    let col = r.pick(PALE);
    hewn(
        b,
        r,
        col,
        [
            f.at(-lip, 0.0, -0.171),
            f.at(-lip, 0.0, 0.293),
            f.at(lip, 0.0, 0.293),
            f.at(lip, 0.0, -0.171),
        ],
        0.128,
        0.021,
    );
    f.part(
        b,
        Metal,
        IRON,
        [0., h * 0.676, -0.106],
        [0.079, 0.163, 0.024],
    );
    let mut ring = Vec::new();
    for j in 0..=14 {
        let a = TAU * j as f32 / 14.;
        ring.push((
            f.at(0.051 * a.sin(), h * 0.673 + 0.067 * a.cos(), -0.075),
            0.008,
        ));
    }
    b.tube(Metal, BRASS, &ring, 6);
    b.rod(
        Metal,
        BRASS,
        f.at(0., h * 0.673 + 0.064, -0.127),
        f.at(0., h * 0.673 + 0.064, -0.057),
        0.014,
        8,
    );
}

fn footing(b: &mut Batch, r: &mut Rng, f: Frame, l: f32, d: f32, top: f32) {
    let floor = -0.072;
    if d - l < 0.035 {
        return;
    }
    panel(b, f, Rock, MORTAR, [l, floor, d, top]);
    buildings::stonework(
        b,
        r,
        f.shifted((l + d) * 0.5, floor, 0., 0.),
        d - l,
        top - floor,
    );
    f.part(
        b,
        Rock,
        STONE[1],
        [(l + d) * 0.5, top - 0.021, 0.021],
        [d - l - 0.008, 0.061, 0.126],
    );
}

fn surrounds(b: &mut Batch, f: Frame, pigment: u32, bay: [f32; 4], opening: [f32; 3]) {
    let [a, bottom, d, top] = bay;
    let [w, sill, head] = opening;
    let l = (a + d - w) * 0.5;
    let u = l + w;
    panel(b, f, Plaster, pigment, [a, bottom, l, top]);
    panel(b, f, Plaster, pigment, [u, bottom, d, top]);
    if sill > bottom + 0.001 {
        panel(b, f, Plaster, pigment, [l, bottom, u, sill]);
    }
    panel(b, f, Plaster, pigment, [l, head, u, top]);
}

fn gable(b: &mut Batch, r: &mut Rng, f: Frame, span: f32, rise: f32, col: u32, braces: bool) {
    let half = span * 0.5;
    let cut = 0.296;
    let y = rise * (1. - cut / half);
    b.tri(
        Plaster,
        col,
        f.at(-half, 0., 0.),
        f.at(-cut, 0., 0.),
        f.at(-cut, y, 0.),
    );
    b.tri(
        Plaster,
        col,
        f.at(half, 0., 0.),
        f.at(cut, y, 0.),
        f.at(cut, 0., 0.),
    );
    b.tri(
        Plaster,
        col,
        f.at(-cut, y, 0.),
        f.at(cut, y, 0.),
        f.at(0., rise, 0.),
    );
    if y > 0.947 {
        let h = (y - 0.42).min(0.736);
        panel(b, f, Plaster, col, [-cut, 0., cut, 0.198]);
        panel(b, f, Plaster, col, [-cut, 0.198 + h, cut, y]);
        window(b, r, f.shifted(0., 0.198, 0., 0.), cut * 2., h, None);
    } else {
        panel(b, f, Plaster, col, [-cut, 0., cut, y]);
        f.timber(b, UMBER, [0., rise * 0.5, 0.037], [0.084, rise, 0.093]);
    }
    for s in [-1., 1.] {
        f.rail(
            b,
            OAK[2],
            [s * half, 0.0, 0.042],
            [0., rise, 0.042],
            0.097,
            0.136,
        );
        if braces {
            f.rail(
                b,
                OAK[1],
                [s * half * 0.69, 0.046, 0.026],
                [s * 0.419, rise * 0.633, 0.026],
                0.073,
                0.099,
            );
            f.timber(
                b,
                OAK[2],
                [s * 0.384, rise * 0.414, 0.028],
                [0.077, rise * 0.824, 0.091],
            );
        }
    }
}

pub(super) fn build(b: &mut Batch, r: &mut Rng, face: Frame, plan: Elevation) {
    let Elevation {
        width,
        eave,
        lime,
        beam,
        entrance,
        gable: rise,
    } = plan;
    let level = face.o[1];
    let f = face.shifted(0., -level, 0., 0.);
    let h = eave + level;
    let seam = (h - 1.935).max(level + 2.224);
    let bays = (width / 1.82).round().max(2.) as i32;
    let pitch = width / bays as f32;
    let entry = ((bays - 1) as f32 * r.unit()).round() as i32;
    let shutter_colour = r.pick(&[0x5c664f, 0x70483b, 0x46584e, 0x60533e]);
    let shade = r.unit();
    for i in 0..bays {
        let a = i as f32 * pitch - width * 0.5;
        let d = a + pitch;
        let x = (a + d) * 0.5;
        let [u, _, v] = f.at(x, 0., 0.27);
        let grade = if (0.46..5.16).contains(&u) && (-25.5..=-13.55).contains(&v) {
            ((-v - 13.55) / 0.4).ceil().clamp(0., 7.) * 0.16
        } else {
            0.
        };
        let plinth = grade + 0.573;
        if seam - grade < 1.871 {
            footing(b, r, f, a, d, seam);
        } else if entrance && i == entry {
            let w = 0.947;
            let t = grade + 0.083;
            let top = t + 1.713 + 0.277;
            footing(b, r, f, a, x - w * 0.5, plinth);
            footing(b, r, f, x + w * 0.5, d, plinth);
            surrounds(b, f, lime, [a, plinth, d, seam], [w, plinth, top]);
            door(b, r, f.shifted(x, t, 0., 0.), w, 1.713);
        } else {
            footing(b, r, f, a, d, plinth);
            let w = 0.662;
            let t = grade + 0.898;
            let stop = (t + 0.872).min(seam - 0.228);
            surrounds(b, f, lime, [a, plinth, d, seam], [w, t, stop]);
            let shutters = if pitch > 1.662 && i % 2 == 0 {
                Some(shutter_colour)
            } else {
                None
            };
            window(b, r, f.shifted(x, t, 0., 0.), w, stop - t, shutters);
        }
        let sill = h - 1.436;
        let aperture = (pitch * 0.387).clamp(0.596, 0.748);
        let head = sill + 0.934;
        surrounds(b, f, lime, [a, seam, d, h], [aperture, sill, head]);
        let reveal = f.shifted(x, sill, 0., 0.);
        let colour = if shade < 0.65 || i % 2 == 0 {
            Some(shutter_colour)
        } else {
            None
        };
        window(b, r, reveal, aperture, head - sill, colour);
        if r.unit() < 0.283 {
            buildings::flowers(b, r, reveal.shifted(0., -0.048, -0.027, 0.));
        }
        if beam {
            f.timber(
                b,
                r.pick(OAK),
                [a, (seam + h) * 0.5, 0.04],
                [0.104, h - seam, 0.114],
            );
            f.rail(
                b,
                OAK[1],
                [a, seam - 0.268, 0.035],
                [a, seam - 0.01, 0.201],
                0.078,
                0.083,
            );
        }
    }
    f.timber(
        b,
        OAK[2],
        [0., h - 0.071, 0.024],
        [width + 0.047, 0.136, 0.123],
    );
    if beam {
        f.timber(b, OAK[1], [0., seam, 0.059], [width + 0.026, 0.126, 0.133]);
        f.timber(
            b,
            OAK[2],
            [width * 0.5, (seam + h) * 0.5, 0.04],
            [0.119, h - seam, 0.114],
        );
    } else {
        for s in [-1., 1.] {
            let n = ((h - 0.61) / 0.277).round() as i32;
            let step = (h - 0.61) / n as f32;
            for k in 0..n {
                let x = (width * 0.5 - 0.088) * s;
                let y = 0.597 + step * (k as f32 + 0.5);
                let wide = if k % 2 == 0 { 0.241 } else { 0.179 };
                f.part(
                    b,
                    Rock,
                    r.pick(STONE),
                    [x, y, 0.011],
                    [wide, step - 0.008, 0.061],
                );
            }
        }
    }
    if rise > 0. {
        gable(b, r, f.shifted(0., h, 0., 0.), width, rise, lime, beam);
    }
    if r.unit() < 0.612 {
        let corner = width * 0.5 - 0.189;
        garden::vine(
            b,
            r,
            f.shifted(corner, seam + 0.147, 0.123, 0.),
            seam - 0.137,
            0.408,
        );
    }
}
