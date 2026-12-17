//! Stained transoms and paired silk standards of the iris chapter houses.
//! The roof edge and the same arch appear in the garden elevation.
use super::{MeshId, Parts, R, beam, block, place};
use evani_world_engram::style::arc;
use std::f32::consts::FRAC_PI_4;

fn kite(o: &mut Parts, role: R, p: [f32; 3], r: f32) {
    block(o, role, p, [r, r, 0.041]);
    if let Some(q) = o.last_mut() {
        q.rotation = evani_render::math::quat_axis_angle([0., 0., 1.], FRAC_PI_4);
    }
}

fn standard(o: &mut Parts, x: f32, top: f32) {
    let z = -2.037;
    let foot = top - 1.228;
    block(o, R::Wood, [x, top, -1.85], [0.091, 0.097, 0.491]);
    block(o, R::Trim, [x, top, z], [0.72, 0.058, 0.062]);
    for sign in [-1., 1.] {
        place(
            o,
            MeshId::LOW_SPHERE,
            R::Trim,
            [x + sign * 0.371, top, z],
            [0.093; 3],
            1.21,
        );
    }
    // Individual warp strips follow the fold and taper into the swallowtail.
    for j in -5i32..=5 {
        let t = j as f32 * 0.051;
        let y = foot - 0.179 * (j.abs() as f32 / 5.);
        let u = z - 0.037 * (t * 18.).sin();
        block(
            o,
            if j.abs() == 5 { R::Trim } else { R::Roof },
            [x + t, (top + y) * 0.5, u],
            [0.054, top - y, 0.043],
        );
        block(o, R::Trim, [x + t, y, u], [0.054, 0.057, 0.051]);
    }
    kite(o, R::Trim, [x, top - 0.56, z - 0.068], 0.234);
    kite(o, R::Accent, [x, top - 0.56, z - 0.098], 0.149);
    block(
        o,
        R::Trim,
        [x, top - 0.567, z - 0.117],
        [0.029, 0.552, 0.029],
    );
}

pub(super) fn dress(o: &mut Parts, width: f32, eave: f32, tiers: u8) {
    let r = width * 0.387;
    let centre = eave + r * 0.312;
    // A tracery window lights the peak at the back. The reflecting glass
    // remains visible from the path through the gold four-pointed star.
    let z = 1.742;
    place(
        o,
        MeshId::SPHERE,
        R::Wood,
        [0., centre, z],
        [1.22, 1.22, 0.189],
        1.,
    );
    place(
        o,
        MeshId::SPHERE,
        R::Glass,
        [0., centre, z + 0.078],
        [1.057, 1.057, 0.147],
        1.21,
    );
    for j in 0..8 {
        let (s, c) = (j as f32 * FRAC_PI_4).sin_cos();
        beam(
            o,
            R::Trim,
            [0., centre, z + 0.162],
            [s * 0.557, centre + c * 0.557, z + 0.113],
            0.039,
            0.055,
        );
    }
    kite(o, R::Trim, [0., centre, z + 0.166], 0.295);
    kite(o, R::Accent, [0., centre, z + 0.195], 0.191);
    for d in [-1., 1.] {
        let y = eave - 0.081;
        for side in [-1., 1.] {
            beam(
                o,
                R::Trim,
                [side * width * 0.598, y, d * 2.176],
                [0., eave + r + 0.04, d * 2.176],
                0.071,
                0.089,
            );
        }
        let x = d * (width * 0.5 - 0.184);
        if tiers > 1 {
            standard(o, x, eave - 0.248);
        } else {
            standard(o, x, eave - 0.152);
        }
        // Exposed diamond studs at the door, inside the lantern brackets.
        block(o, R::Trim, [d * 0.683, 1.14, -1.886], [0.055, 1.541, 0.085]);
        for y in [0.59, 1.626] {
            kite(o, R::Trim, [d * 0.683, y, -1.943], 0.116);
        }
    }
    arc(o, R::Trim, [0., 1.89, -1.997], 0.67, 0.668, 0.063, 0.054);
    kite(o, R::Trim, [0., 2.506, -2.047], 0.183);
    kite(o, R::Accent, [0., 2.506, -2.074], 0.102);
}
