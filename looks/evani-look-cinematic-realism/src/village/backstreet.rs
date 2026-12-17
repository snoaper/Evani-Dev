//! The lane between the orchard and Bell Yard.
use super::*;

/// Rolled iron eaves and an offset conductor taking the water back to the
/// corner. The upper end sits against the actual edge of the tiled surface.
pub(super) fn drains(b: &mut Batch, r: &mut Rng, roof: Frame, length: f32, depth: f32) {
    let h = roof.o[1];
    let span = length * 0.5;
    for yaw in [0., PI] {
        let f = roof
            .shifted(0., 0., 0., yaw)
            .shifted(0., -h, depth * 0.5, 0.);
        let gutter = span + 0.241;
        let edge = |x: f32, t: f32, d: f32| f.at(x, h - 0.039 - d * t.sin(), 0.311 - d * t.cos());
        for i in 0..10 {
            let u = i as f32 * PI / 10.;
            let v = (i + 1) as f32 * PI / 10.;
            b.quad(
                Metal,
                IRON,
                edge(-gutter, u, 0.062),
                edge(gutter, u, 0.062),
                edge(gutter, v, 0.062),
                edge(-gutter, v, 0.062),
            );
        }
        for s in [-1., 1.] {
            b.rod(
                Metal,
                IRON,
                f.at(-gutter, h - 0.038, 0.311 + 0.061 * s),
                f.at(gutter, h - 0.038, 0.311 + 0.061 * s),
                0.007,
                8,
            );
        }
        let x = (span - 0.139) * if r.unit() < 0.52 { 1. } else { -1. };
        let elbows = [
            f.at(x, h - 0.078, 0.31),
            f.at(x, h - 0.184, 0.31),
            f.at(x, h - 0.451, 0.125),
            f.at(x, 0.347, 0.125),
            f.at(x, 0.172, 0.215),
        ];
        for line in elbows.windows(2) {
            b.rod(Metal, IRON, line[0], line[1], 0.044, 12);
        }
        for &p in &elbows[1..4] {
            b.ellipsoid(Metal, IRON, p, [0.098, 0.114, 0.098], 12);
        }
        for y in [0.519, h * 0.512, h - 0.716] {
            f.part(b, Metal, IRON, [x, y, 0.046], [0.057, 0.04, 0.113]);
            b.rod(
                Metal,
                IRON,
                f.at(x, y - 0.025, 0.125),
                f.at(x, y + 0.025, 0.125),
                0.053,
                14,
            );
            b.ellipsoid(Metal, BRASS, f.at(x, y, 0.173), [0.018; 3], 7);
        }
    }
}

const GATE_X: f32 = -12.189;
const GATE_Z: f32 = -0.842;
const HALF: f32 = 0.629;
const CLEAR: f32 = 2.541;
const SPRING: f32 = 2.197;
const EAVE: f32 = 5.246;
const STREET: [f32; 2] = [-5.7, 3.];

fn sides() -> [[f32; 2]; 2] {
    [[STREET[0], GATE_Z - CLEAR], [GATE_Z + CLEAR, STREET[1]]]
}

/// Two masonry piers join the old houses at their party walls. The
/// soffit is continuous overhead, leaving a barrel vault down the lane.
pub(super) fn gateway(b: &mut Batch, r: &mut Rng) {
    for [a, d] in sides() {
        b.block(
            Rock,
            MORTAR,
            [GATE_X, EAVE * 0.5, (a + d) * 0.5],
            [HALF * 2., EAVE + 0.035, d - a],
            0.,
        );
    }
    for sign in [-1., 1.] {
        let face = Frame::new([GATE_X + sign * HALF, 0., GATE_Z], sign * FRAC_PI_2);
        buildings::arch(b, r, face, [CLEAR, SPRING, 0.311, EAVE, HALF + 0.008]);
        // The rough masonry continues around the rear of the gate and
        // down to the actual cobbles, including the small stepped imposts.
        for [a, d] in sides() {
            let mid = -sign * ((a + d) * 0.5 - GATE_Z);
            let section = face.shifted(mid, 0., 0., 0.);
            buildings::stonework(b, r, section, d - a, EAVE);
            section.part(
                b,
                Rock,
                PALE[1],
                [0., 0.179, 0.053],
                [d - a + 0.115, 0.348, 0.221],
            );
            section.part(
                b,
                Rock,
                STONE[1],
                [0., 0.364, 0.086],
                [d - a + 0.188, 0.088, 0.281],
            );
            section.part(
                b,
                Rock,
                PALE[2],
                [0., SPRING, 0.048],
                [d - a + 0.121, 0.118, 0.217],
            );
            let x = mid.signum() * (CLEAR + 0.719);
            let v = face.shifted(x, 1.976, 0.469, 0.);
            buildings::lamp(b, v, true);
            garden::vine(
                b,
                r,
                section.shifted(0., EAVE - 0.163, 0.113, 0.),
                2.447,
                0.641,
            );
        }
        // Courses taper to the intrados. Leave a small joint between
        // the rough spandrel and the cut keystones of the voussoir ring.
        for i in 0..11 {
            let y = SPRING + i as f32 * 0.277;
            let inside = ((CLEAR + 0.298).powi(2) - (y - SPRING).powi(2))
                .max(0.)
                .sqrt();
            let available = CLEAR - inside;
            if available > 0.174 {
                for s in [-1., 1.] {
                    let mid = (inside + CLEAR) * 0.5 * s;
                    buildings::stonework(b, r, face.shifted(mid, y, 0.001, 0.), available, 0.269);
                }
            }
        }
        let mid = -sign * ((STREET[0] + STREET[1]) * 0.5 - GATE_Z);
        let width = STREET[1] - STREET[0];
        face.part(
            b,
            Rock,
            STONE[1],
            [mid, EAVE - 0.151, 0.056],
            [width, 0.107, 0.194],
        );
        let n = (width / 0.344).round() as i32;
        for i in 0..n {
            let x = mid + width * ((i as f32 + 0.5) / n as f32 - 0.5);
            face.part(
                b,
                Rock,
                r.pick(PALE),
                [x, EAVE - 0.274, 0.083],
                [0.164, 0.194, 0.186],
            );
        }
    }
    let ceiling = Frame::new([GATE_X, 0., GATE_Z], 0.);
    b.rod(
        Metal,
        IRON,
        ceiling.at(0., 3.662, 0.),
        ceiling.at(0., SPRING + CLEAR + 0.015, 0.),
        0.012,
        8,
    );
    buildings::lamp(b, ceiling.shifted(0., 3.448, 0., 0.68), false);
    let centre = (STREET[0] + STREET[1]) * 0.5;
    let roof = Frame::new([GATE_X, EAVE, centre], FRAC_PI_2);
    buildings::roof(
        b,
        r,
        roof,
        STREET[1] - STREET[0] + 0.214,
        HALF * 2. + 0.611,
        0.664,
        0.218,
    );
}

/// Shared anchors for the street furnishings and their gameplay contacts.
pub(super) const POTS: &[[f32; 3]] = &[
    [-5.416, -7.747, 0.436],
    [-2.798, -8.015, 0.423],
    [-2.374, -8.172, 0.362],
    [-1.991, -8.091, 0.254],
    [-0.334, -10.475, 0.301],
    [0.336, -12.131, 0.559],
    [4.856, -12.297, 0.433],
    [-7.543, -5.151, 0.41],
    [-7.174, -5.233, 0.326],
    [3.86, 3.57, 0.471],
    [-13.357, 2.411, 0.711],
    [-13.55, 2.806, 0.471],
    [-13.442, -3.681, 0.457],
    [-10.997, 2.497, 0.688],
    [-10.641, 2.749, 0.325],
    [-5.388, 3.574, 0.618],
    [-0.275, 3.666, 0.443],
    [6.939, 3.373, 0.574],
    [7.371, 3.469, 0.391],
    [-16.852, -3.774, 0.562],
    [-19.718, -3.718, 0.663],
    [-19.264, -3.784, 0.426],
    [-13.504, -13.195, 0.351],
    [-13.356, -16.07, 0.638],
    [-13.754, -16.112, 0.432],
    [12.023, -11.721, 0.63],
    [11.881, -12.174, 0.432],
    [11.981, -15.273, 0.476],
    [13.834, -1.137, 0.573],
    [14.278, -1.251, 0.388],
    [17.654, -1.143, 0.671],
];

pub(super) const TREE: P = [-6.546, 0., 2.03];

pub(super) fn contacts(out: &mut Vec<P>, origin: P) {
    let mut add =
        |x: f32, z: f32, radius: f32| out.push([origin[0] + x, -(origin[2] + z), radius + 0.16]);
    for [a, d] in sides() {
        let n = ((d - a) / 0.326).ceil() as i32;
        for j in 0..n {
            let z = a + (d - a) * (j as f32 + 0.5) / n as f32;
            for x in [-0.452, 0., 0.452] {
                add(GATE_X + x, z, 0.295);
            }
        }
    }
    for &[x, z, h] in POTS {
        add(x, z, h * 0.396);
    }
    add(TREE[0], TREE[2], 0.372);
    add(14.43, -34.516, 1.529);
}
