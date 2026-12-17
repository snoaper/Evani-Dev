//! House façades, regular foundations and individual market fixtures.
use super::{
    Definition, Interpretation, MeshId, Parts, R, TAU, arc, beam, block, orb, place, transform,
};
use evani_world_engram::building::House;

fn paving<T: Interpretation>(o: &mut Parts, solids: &mut super::ScenerySolids) {
    // Avoid a coplanar top when sub-decimetre geometry rounds to the
    // fine voxel grid. Every finished paver now sits above the terrain.
    let top = if T::BLOCKS { 0.0625 } else { 0.044 };
    block(o, R::Rock, [12.2, -0.109, 31.12], [16.4, 0.245, 15.0]);
    let role = if T::HAZE {
        R::Road
    } else if T::BLOCKS {
        R::Rock
    } else {
        R::Wall
    };
    for j in 0..24 {
        let z = 23.93 + j as f32 * 0.625;
        let start = 4.36 + (j % 2) as f32 * 0.375;
        solids.paving([start + 10.5 * 0.75, top, z], [22. * 0.75, 0.625]);
        for i in 0..22 {
            let v = ((i * 11 + j * 7 + j * i * 3) % 17) as f32 / 17.;
            let x = start + i as f32 * 0.75;
            let mut size = [0.746, 0.06, 0.62];
            if T::BLOCKS {
                size = [0.75, 0.125, 0.625]
            }
            let tint = if T::HAZE {
                0.65 + 0.48 * v
            } else {
                0.59 + 0.31 * v
            };
            place(
                o,
                if T::BLOCKS {
                    MeshId::CUBE
                } else {
                    MeshId::BEVEL_CUBE
                },
                role,
                [x, top - size[1] * 0.5, z],
                size,
                tint,
            );
            if T::FOUNTAIN
                && let Some(part) = o.last_mut()
            {
                part.color = [
                    tint * (0.78 + v * 0.59),
                    tint * 0.93,
                    tint * (1.12 - v * 0.25),
                    1.0,
                ];
            }
        }
    }
}

fn window<T: Interpretation>(o: &mut Parts, [x, y, z]: [f32; 3], w: f32, box_flowers: bool) {
    let frame = if T::HAZE { R::Ink } else { R::Wood };
    block(o, frame, [x, y, z], [w, 1.19 * w, 0.136]);
    place(
        o,
        MeshId::BEVEL_CUBE,
        R::Glow,
        [x, y, z - 0.085],
        [w * 0.79, w * 0.97, 0.061],
        if T::HAZE { 0.39 } else { 0.89 },
    );
    for (width, h) in [(0.064, w), (w * 0.82, 0.067)] {
        block(o, frame, [x, y, z - 0.133], [width, h, 0.058]);
    }
    block(
        o,
        frame,
        [x, y - 0.62 * w, z - 0.07],
        [w * 1.24, 0.122, 0.287],
    );
    if box_flowers && !T::HAZE {
        block(
            o,
            R::Wood,
            [x, y - 0.77 * w, z - 0.11],
            [w * 1.12, 0.22, 0.39],
        );
        for i in -3..=3 {
            let dx = i as f32 * w * 0.145;
            let cy = y - 0.546 * w + 0.042 * (i as f32 * 1.43).cos();
            orb(o, R::Leaf, [x + dx, cy, z - 0.23], [0.215, 0.26, 0.226]);
            orb(
                o,
                T::CANOPY,
                [x + dx, cy + 0.115, z - 0.29],
                [0.155, 0.176, 0.148],
            );
        }
    }
}

pub(super) fn lantern<T: Interpretation>(o: &mut Parts, [x, y, z]: [f32; 3], s: f32) {
    let i = o.len();
    let role = if T::HAZE { R::Ink } else { R::Wood };
    block(o, R::Glow, [0., 0., 0.], [0.286, 0.391, 0.256]);
    for sign in [-1., 1.] {
        block(o, role, [sign * 0.151, 0., 0.], [0.039, 0.41, 0.283]);
        block(o, role, [0., sign * 0.216, 0.], [0.396, 0.082, 0.348]);
    }
    block(o, role, [0., 0., -0.151], [0.04, 0.388, 0.039]);
    place(
        o,
        if T::BLOCKS {
            MeshId::CUBE
        } else {
            MeshId::CONE
        },
        role,
        [0., 0.319, 0.],
        [0.392, 0.172, 0.33],
        1.,
    );
    transform(&mut o[i..], [x, y, z], 0., s);
}

/// Retain the market's fenestration, gables, shutters and lanterns. A
/// freestanding farmhouse also needs weatherproof rear and side elevations.
pub(super) fn homestead<T: Interpretation>(o: &mut Parts, h: &House) {
    house::<T>(o, h, 2);
    let frame = if T::HAZE { R::Ink } else { R::Wood };
    let wall = 2.69 + (h.tiers() - 1) as f32 * 1.51;
    for side in 1..=3 {
        let width = if side % 2 == 0 { h.width } else { House::DEPTH };
        let reach = if side % 2 == 0 { House::DEPTH } else { h.width };
        let z = -reach * 0.5 - 0.036;
        let first = o.len();
        for sign in [-1., 1.] {
            let x = (width * 0.5 - 0.101) * sign;
            block(o, frame, [x, wall * 0.5, z], [0.132, wall, 0.121]);
            for floor in 0..h.tiers() {
                let y = 1.493 + floor as f32 * 1.51;
                window::<T>(
                    o,
                    [sign * width * 0.237, y, z],
                    0.579,
                    side == 2 && floor == 0,
                );
            }
        }
        for k in 1..h.tiers() {
            let y = 2.258 + (k - 1) as f32 * 1.51;
            block(o, frame, [0., y, z], [width, 0.126, 0.184]);
        }
        transform(
            &mut o[first..],
            [0.; 3],
            side as f32 * std::f32::consts::FRAC_PI_2,
            1.,
        );
    }
}

fn house<T: Interpretation>(o: &mut Parts, h: &House, level: u8) {
    let [x, z] = h.at;
    let width = h.width;
    let wall = 2.69 + (h.tiers() - 1) as f32 * 1.51;
    let front = z - 1.742;
    let frame = if T::HAZE { R::Ink } else { R::Wood };
    block(o, R::Wall, [x, wall * 0.5, z], [width, wall, House::DEPTH]);
    block(o, R::Rock, [x, 0.273, z], [width + 0.071, 0.53, 3.49]);
    block(o, frame, [x, wall - 0.11, z], [width + 0.20, 0.16, 3.55]);
    if !T::BLOCKS {
        for j in 0..19 {
            let v = j as f32 / 19.;
            block(
                o,
                R::Wall,
                [x, wall + v * width * 0.376, z],
                [width * (1. - v), width * 0.026, 3.39],
            );
        }
    }
    for side in [-1.0, 1.0] {
        let outside = x + width * 0.598 * side;
        if T::BLOCKS {
            for j in 0..9 {
                let t = j as f32 / 8.;
                let y = wall + t * width * 0.373;
                let tx = x + side * (1. - t) * 0.568 * width;
                if j < 8 {
                    block(o, R::Wall, [x, y - 0.11, z], [width * (1. - t), 0.29, 3.46]);
                }
                block(o, R::Roof, [tx, y, z], [width * 0.097, 0.32, 4.23]);
                block(
                    o,
                    R::Wood,
                    [tx, y - 0.071, z - 2.161],
                    [width * 0.098, 0.28, 0.119],
                );
            }
        } else {
            let a = [outside, wall - 0.12, z];
            let b = [x, wall + width * 0.387, z];
            beam(o, R::Roof, a, b, 4.18, 0.263);
            for f in [-1., 1.] {
                let fz = z + f * 2.087;
                beam(
                    o,
                    frame,
                    [outside, a[1] - 0.044, fz],
                    [x, b[1] - 0.032, fz],
                    0.147,
                    0.158,
                );
            }
            if !T::HAZE {
                for j in 1..=7 {
                    let t = j as f32 / 8.;
                    block(
                        o,
                        R::Roof,
                        [
                            outside + (x - outside) * t,
                            a[1] + (b[1] - a[1]) * t + 0.15,
                            z,
                        ],
                        [0.081, 0.081, 4.06],
                    );
                }
            }
        }
        let wx = x + side * width * 0.32;
        let window_width = (width * 0.20).min(1.05);
        window::<T>(o, [wx, 1.64, front], window_width, level >= 1);
        if wall > 3.9 {
            window::<T>(o, [wx, 3.33, front], window_width * 0.89, true);
        }
        if level >= 1 {
            let edge = x + side * (width * 0.5 - 0.067);
            block(o, frame, [edge, wall * 0.5, front], [0.157, wall, 0.216]);
            for i in 0..4 {
                block(
                    o,
                    R::Rock,
                    [edge, 0.25 + i as f32 * 0.28, front - 0.089],
                    [if i % 2 == 0 { 0.37 } else { 0.24 }, 0.24, 0.27],
                );
            }
            if width > 4.1 && !T::HAZE {
                lantern::<T>(o, [x + side * 0.896, 1.96, front - 0.276], 0.63);
            }
        }
    }
    if width > 3.9 {
        window::<T>(o, [x, wall + width * 0.118, front], 0.754, true);
    }
    if h.tiers() >= 2 || width >= 4.94 {
        let tx = x + width * 0.269;
        block(o, R::Rock, [tx, wall + 0.97, z + 0.91], [0.64, 2.1, 0.65]);
        block(o, R::Roof, [tx, wall + 2.01, z + 0.91], [0.77, 0.24, 0.77]);
    }
    block(o, frame, [x, 1.12, front], [1.50, 2.16, 0.191]);
    block(o, R::Glow, [x, 1.147, front - 0.113], [1.19, 1.97, 0.096]);
    if !T::BLOCKS {
        arc(
            o,
            frame,
            [x, 1.89, front - 0.174],
            0.663,
            0.66,
            0.172,
            0.169,
        );
        orb(o, R::Glow, [x, 1.91, front - 0.12], [1.13, 1.06, 0.088]);
        for u in [-0.38, 0., 0.38] {
            beam(
                o,
                frame,
                [x, 1.92, front - 0.201],
                [x + u, 2.453 - u.abs() * 0.43, front - 0.201],
                0.049,
                0.061,
            );
        }
    } else {
        for f in [-1., 1.] {
            block(
                o,
                R::Wood,
                [x + f * 0.686, 2.15, front - 0.187],
                [0.372, 0.273, 0.39],
            );
        }
    }
    if !T::HAZE {
        for j in 0..6 {
            let tx = x - 0.50 + j as f32 * 0.20;
            place(
                o,
                MeshId::BEVEL_CUBE,
                frame,
                [tx, 1.047, front - 0.179],
                [0.19, 1.68, 0.081],
                1.18 + (j % 3) as f32 * 0.154,
            );
        }
        for y in [0.63, 1.49] {
            block(o, frame, [x, y, front - 0.227], [1.17, 0.066, 0.077]);
        }
        orb(o, R::Trim, [x - 0.314, 1.09, front - 0.288], [0.147; 3]);
    }
    for j in 0..3 {
        let t = j as f32;
        block(
            o,
            R::Rock,
            [x, 0.121 + t * 0.127, front - 0.972 + t * 0.277],
            [2.28 - t * 0.179, 0.151, 0.44],
        );
    }
}

/// A curved hand-stretched awning with two anchored rails and separate valance.
fn awning<T: Interpretation>(o: &mut Parts, x: f32, z: f32) {
    for s in [-1., 1.] {
        for d in [-0.568, 0.568] {
            block(o, R::Wood, [x + s * 1.26, 1.28, z + d], [0.107, 2.53, 0.13]);
        }
    }
    block(o, R::Wood, [x, 0.533, z], [2.68, 0.974, 1.23]);
    for i in 0..10 {
        let dx = i as f32 * 0.267 - 1.2;
        place(
            o,
            MeshId::BEVEL_CUBE,
            R::Wood,
            [x + dx, 0.562, z - 0.637],
            [0.25, 0.87, 0.086],
            0.904 + (i % 4) as f32 * 0.143,
        );
        let c = if i % 2 == 0 {
            R::Accent
        } else if T::BLOCKS {
            R::Wall
        } else {
            R::Cloth
        };
        let sag = 0.15 * (1. - dx * dx / 1.53);
        for j in 0..5 {
            let at = |t: f32| {
                [
                    x + dx,
                    2.502 + 0.45 * t - sag - 0.145 * (t * 3.13).sin(),
                    z - 0.911 + 1.83 * t,
                ]
            };
            beam(
                o,
                c,
                at(j as f32 * 0.20),
                at((j + 1) as f32 * 0.20),
                0.278,
                0.105,
            );
        }
        orb(o, c, [x + dx, 2.38 - sag, z - 0.914], [0.315, 0.363, 0.127]);
        if !T::HAZE {
            for j in 0..3 {
                let p = [x + dx * 0.838, 1.127, z - 0.374 + 0.295 * j as f32];
                orb(
                    o,
                    [R::Leaf, R::Accent, R::Trim][(i / 3 + j) % 3],
                    p,
                    [0.243; 3],
                );
            }
        }
    }
    for h in [0.223, 0.926, 1.063] {
        block(o, R::Wood, [x, h, z - 0.668], [2.79, 0.104, 0.126]);
    }
}
pub(super) fn village<T: Interpretation>(
    o: &mut Parts,
    w: &Definition,
    solids: &mut super::ScenerySolids,
) {
    let detail = w.detail.town;
    paving::<T>(o, solids);
    for h in &w.buildings {
        house::<T>(o, h, detail);
    }
    if T::HAZE {
        let at = o.len();
        T::landmark(o, 1.);
        transform(&mut o[at..], [14.437, 0.0, 44.0], 0., 1.62);
    } else if T::FOUNTAIN || T::BLOCKS {
        let at = o.len();
        T::landmark(o, if T::FOUNTAIN { 1.05 } else { 1. });
        let pos = if T::BLOCKS {
            [10., 0.063, 29.8]
        } else {
            [12.063, 0.054, 30.58]
        };
        T::anchor(&mut o[at..], pos, 0., if T::BLOCKS { 1.0 } else { 1.05 });
        solids.round(pos, if T::BLOCKS { 0.72 } else { 1.43 }, 1.35);
    }
    if detail >= 2 {
        let x = if T::HAZE || T::BLOCKS { 16.68 } else { 9.06 };
        awning::<T>(o, x, 29.24);
        solids.add([x, 0.54, 29.24], [2.68, 1.08, 1.35]);
    }
    if T::FOUNTAIN {
        super::countryside::arcade(o, [11.87, 2.4, 38.93], 1, 3.24, 1.93, solids);
    }
    if detail >= 3 || T::FOUNTAIN {
        for [x, z] in [[15.07, 30.59], [11.85, 32.1], [7.6, 28.8], [17.84, 31.73]] {
            block(o, R::Wood, [x, 1.17, z], [0.107, 2.36, 0.123]);
            lantern::<T>(o, [x, 2.363, z], 1.);
            for i in 0..6 {
                let (s, c) = (i as f32 * TAU / 6.).sin_cos();
                orb(
                    o,
                    T::CANOPY,
                    [x + 0.25 * s, 0.281, z + 0.25 * c],
                    [0.326, 0.40, (318.0 / 1000.0)],
                );
            }
        }
    }
    if T::BLOCKS || T::RUINS {
        for (x, z, turn) in [
            (15.19, 31.41, 0.631),
            (14.47, 31.87, 2.654),
            (9.099, 30.04, 3.08),
        ] {
            let first = o.len();
            o.extend(super::resident::<T>(0.0));
            transform(&mut o[first..], [x, 0.065, z], turn, 0.873);
        }
    }
}
