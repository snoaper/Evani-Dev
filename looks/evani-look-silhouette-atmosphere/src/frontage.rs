//! An ironwork lantern, forked weather vane and a backlit rose window.
//! Every opening has a solid surround so the pattern reads in silhouette.
use super::{MeshId, Parts, R, beam, block, place, vine};
use std::f32::consts::TAU;

pub(super) fn belfry(o: &mut Parts, width: f32, eave: f32, tiers: u8) {
    let ridge = eave + width * 0.387;
    let eye = [0., eave + 0.459, 1.767];
    place(o, MeshId::SPHERE, R::Ink, eye, [1.011, 1.019, 0.187], 1.);
    place(
        o,
        MeshId::SPHERE,
        R::Glow,
        [0., eye[1], 1.84],
        [0.817, 0.823, 0.085],
        0.389,
    );
    for i in 0..8 {
        let (s, c) = (i as f32 * TAU / 8.).sin_cos();
        beam(
            o,
            R::Ink,
            [0., eye[1], 1.899],
            [s * 0.429, eye[1] + c * 0.429, 1.868],
            0.047,
            0.048,
        );
    }
    let post = if tiers == 3 {
        ridge + 3.614
    } else {
        ridge + 1.233
    };
    if tiers != 3 {
        beam(o, R::Ink, [0., ridge, 0.], [0., post, 0.], 0.067, 0.074);
        place(
            o,
            MeshId::CONE,
            R::Ink,
            [0., ridge + 0.341, 0.],
            [0.539, 0.694, 0.539],
            1.,
        );
    }
    beam(
        o,
        R::Ink,
        [-0.704, post - 0.296, 0.],
        [0.647, post - 0.296, 0.],
        0.049,
        0.057,
    );
    for side in [-1., 1.] {
        beam(
            o,
            R::Ink,
            [-0.724, post - 0.296, 0.],
            [-0.502, post - 0.296 + side * 0.145, 0.],
            0.058,
            0.069,
        );
        beam(
            o,
            R::Ink,
            [0.39, post - 0.296, 0.],
            [0.654, post - 0.296 + side * 0.193, 0.],
            0.049,
            0.158,
        );
    }
    let bracket = o.len();
    let x = 1.695;

    let y = if tiers == 1 { 2.744 } else { 2.803 };
    // Cantilevered from the rear wall, clear of the main approach.
    block(o, R::Ink, [x + 0.065, y - 0.193, 0.], [0.158, 0.759, 0.213]);
    beam(o, R::Ink, [x, y, 0.], [x + 0.731, y, 0.], 0.088, 0.095);
    beam(
        o,
        R::Ink,
        [x, y - 0.548, 0.],
        [x + 0.382, y, 0.],
        0.079,
        0.061,
    );
    let lamp = x + 0.585;
    block(o, R::Ink, [lamp, y - 0.108, 0.], [0.036, 0.222, 0.036]);
    place(
        o,
        MeshId::CONE,
        R::Ink,
        [lamp, y - 0.253, 0.],
        [0.463, 0.226, 0.47],
        1.,
    );
    block(o, R::Glow, [lamp, y - 0.503, 0.], [0.232, 0.326, 0.239]);
    block(o, R::Ink, [lamp, y - 0.692, 0.], [0.333, 0.069, 0.344]);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            beam(
                o,
                R::Ink,
                [lamp + s * 0.145, y - 0.351, t * 0.145],
                [lamp + s * 0.105, y - 0.674, t * 0.108],
                0.043,
                0.045,
            );
        }
    }
    evani_world_engram::style::transform(
        &mut o[bracket..],
        [width * 0.266, 0., 0.],
        -std::f32::consts::FRAC_PI_2,
        1.,
    );
    for s in [-1., 1.] {
        let start = [-width * 0.587, eave - 0.168, s * 0.893];
        vine(o, start, 0.884, 1.835 * s);
    }
}
