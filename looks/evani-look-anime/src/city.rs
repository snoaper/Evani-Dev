use super::{MeshId, Parts, Point, R, beam, block, orb, place, point, rod, style, wisteria};
use std::f32::consts::TAU;

pub(super) fn compass(o: &mut Parts) {
    let at = |a: f32, r: f32, h: f32| [12.4 + r * a.cos(), 0.076 + h, 30.1 + r * a.sin()];
    for i in 0..40 {
        let a = i as f32 * TAU / 40.;
        let b = (i + 1) as f32 * TAU / 40.;
        for (r, w, role) in [(1.48, 0.08, R::Trim), (1.603, 0.032, R::Wood)] {
            beam(o, role, at(a, r, 0.), at(b, r, 0.), w, 0.012);
        }
    }
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let radius = if i % 2 == 0 { 1.467 } else { 0.855 };
        for s in [-1., 1.] {
            let corner = at(a + s * TAU / 16., 0.47, 0.004);
            let end = at(a, radius, 0.004);
            beam(o, R::Trim, corner, end, 0.079, 0.014);
            if s > 0. {
                beam(
                    o,
                    R::Roof,
                    at(a, 0.139, 0.003),
                    at(a, radius - 0.115, 0.003),
                    0.061,
                    0.012,
                );
            }
        }
        orb(o, R::Trim, at(a, 1.607, 0.018), [0.145, 0.052, 0.145]);
    }
    place(
        o,
        MeshId::CYLINDER,
        R::Trim,
        [12.4, 0.09, 30.1],
        [0.416, 0.032, 0.416],
        1.,
    );
    place(
        o,
        MeshId::CYLINDER,
        R::Roof,
        [12.4, 0.106, 30.1],
        [0.277, 0.026, 0.277],
        1.,
    );
}

fn pillar(o: &mut Parts, [x, y, z]: Point, h: f32) {
    rod(o, R::Wall, [x, y, z], [x, y + h, z], 0.359);
    for side in [-1., 1.] {
        let p = x + 0.107 * side;
        rod(
            o,
            R::Trim,
            [p, y + 0.38, z + 0.142],
            [p, y + h - 0.139, z + 0.142],
            0.031,
        );
    }
    for (dy, t, d, r) in [
        (0.178, 0.356, 0.539, R::Wall),
        (0.358, 0.08, 0.512, R::Trim),
        (h - 0.24, 0.075, 0.438, R::Trim),
        (h - 0.075, 0.17, 0.501, R::Wall),
        (h, 0.092, 0.581, R::Trim),
    ] {
        block(o, r, [x, y + dy, z], [d, t, d]);
    }
}

pub(super) fn gate(o: &mut Parts, contacts: &mut Vec<evani_world_engram::style::Contact>) {
    let x = -9.85;
    let z = 18.;
    for s in [-1., 1.] {
        let px = x + 1.205 * s;
        let base = [px, 0.61, z];
        pillar(o, base, 2.326);
        contacts.push(evani_world_engram::style::Contact::Trunk(base, 0.27, 2.326));
        let peak = [px, 2.904, z + 0.31];
        point(o, R::Trim, peak, [px, 2.451, z + 0.314], 0.273, 0.129);
        point(
            o,
            R::Roof,
            [px, 2.838, z + 0.36],
            [px, 2.555, z + 0.36],
            0.166,
            0.077,
        );
    }
    style::arc(o, R::Wall, [x, 2.936, z], 1.205, 1.382, 0.397, 0.407);
    style::arc(
        o,
        R::Trim,
        [x, 2.936, z + 0.212],
        1.067,
        1.244,
        0.065,
        0.057,
    );
    style::arc(o, R::Trim, [x, 2.936, z + 0.212], 1.359, 1.53, 0.075, 0.061);
    for (i, p) in [
        [-8.67, 3.664, 18.212],
        [-8.932, 4.14, 18.208],
        [-9.385, 4.344, 18.194],
        [-10.985, 3.599, 18.17],
        [-10.754, 4.068, 18.213],
    ]
    .into_iter()
    .enumerate()
    {
        wisteria::spray(o, p, 0.548, i as f32);
    }
    for (i, x) in [
        -11.47, -11.074, -10.953, -8.705, -8.381, -8.244, -8.091, -3.408, -3.123, -2.843, -2.638,
        -2.295, -2.201, -1.89,
    ]
    .into_iter()
    .enumerate()
    {
        wisteria::spray(
            o,
            [x, 0.582, 20.625],
            0.484 + (i % 3) as f32 * 0.122,
            i as f32,
        );
    }
}

pub(super) fn citadel(o: &mut Parts, scale: f32) {
    let h = 3.407 + 0.473 * scale;
    block(o, R::Rock, [0., 0.26, 0.0], [5.35, 1.598, 2.9]);
    block(o, R::Wall, [0., 1.288, 0.0], [5.017, 1.261, 2.651]);
    block(o, R::Trim, [0., 1.957, 0.], [5.222, 0.143, 2.793]);
    for i in -5..=5 {
        let x = i as f32 * 0.418;
        block(o, R::Roof, [x, 1.284, -1.33], [0.22, 0.81, 0.114]);
    }
    for s in [-1., 1.] {
        let x = 1.414 * s;
        pillar(o, [x, 1.964, 0.], h);
        let y = 1.964 + h;
        // The twin spires crown a broken pointed arch.
        let elbow = [x * 0.801, y + 0.941, 0.];
        let tip = [0.28 * s, y + 1.634, 0.];
        beam(o, R::Wall, [x, y, 0.], elbow, 0.477, 0.478);
        beam(o, R::Wall, elbow, tip, 0.393, 0.451);
        point(
            o,
            R::Trim,
            tip,
            [tip[0] - 0.118 * s, y + 2.356, 0.],
            0.462,
            0.483,
        );
        for (px, z, r, top) in [
            (s * 2.15, -0.843, 0.826, y - 1.833),
            (s * 1.95, 1.08, 0.608, y - 1.059),
        ] {
            rod(o, R::Wall, [px, 1.134, z], [px, top, z], r);
            rod(
                o,
                R::Trim,
                [px, top - 0.093, z],
                [px, top + 0.035, z],
                r * 1.262,
            );
            point(
                o,
                R::Roof,
                [px, top, z],
                [px, top + 1.61 * r, z],
                r * 1.32,
                r * 1.32,
            );
            orb(o, R::Trim, [px, top + 1.61 * r, z], [0.148, 0.201, 0.148]);
        }
    }
    point(o, R::Trim, [0., 1.952, 0.], [0., 3.308, 0.], 0.699, 0.699);
}
