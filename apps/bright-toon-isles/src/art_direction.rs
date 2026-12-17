use super::valley::Terrain;
use super::{
    Finish, MeshId, MeshInstance, TAU, UNTINTED, ball, block, line, mesh, quat_axis_angle, shape,
    tree,
};
use evani_kit_bright_toon_isles::{CROSSING_Z, LEDGES};

pub(super) const FOUNTAIN: [f32; 2] = [8.98, 29.90];

pub(super) fn mesa(
    out: &mut Vec<MeshInstance>,
    t: &Terrain,
    at: [f32; 3],
    size: [f32; 3],
    color: [f32; 4],
) {
    if let Some((rock, cap)) = t.rock.zip(t.cap) {
        out.push(mesh(rock, Finish::Soil, at, size, color));
        out.push(mesh(cap, Finish::Grass, at, size, [0.90, 1.0, 0.91, 1.0]));
    } else {
        let [x, y, z] = at;
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Soil,
            [x, y + size[1] * 0.435, z],
            [size[0], size[1] * 0.87, size[2]],
            color,
        ));
        ball(
            out,
            Finish::Grass,
            [x, y + size[1] * 0.88, z],
            [size[0] * 1.02, size[1] * 0.24, size[2] * 1.02],
        );
    }
}

fn flowers(out: &mut Vec<MeshInstance>, x: f32, y: f32, z: f32, radius: f32) {
    for i in 0..5 {
        let (s, c) = (i as f32 * TAU / 5.0).sin_cos();
        ball(
            out,
            Finish::Lacquer,
            [x + s * radius * 0.23, y + 0.10, z + c * radius * 0.23],
            [radius * 0.35, radius * 0.28, radius * 0.35],
        );
    }
    ball(out, Finish::Gold, [x, y + 0.151, z], [radius * 0.29; 3]);
}

fn leafy(out: &mut Vec<MeshInstance>, [x, y, z]: [f32; 3], size: f32, turn: f32) {
    for i in 0..6 {
        let (s, c) = (turn + i as f32 * TAU / 6.0).sin_cos();
        let h = size * (0.50 + (i % 3) as f32 * 0.13);
        let mut stem = line(
            [x, y + 0.035, z],
            [x + s * h, y + h, z + c * h],
            [0.26 * size, 0.093 * size],
            Finish::Foliage,
        );
        stem.mesh = MeshId::SPHERE;
        stem.scale[2] *= 1.45;
        stem.color = [0.81 + i as f32 * 0.073, 0.97, 0.70, 1.0];
        out.push(stem);
    }
}

pub(super) fn stone(out: &mut Vec<MeshInstance>, pos: [f32; 3], size: [f32; 3], yaw: f32) {
    let mut rock = mesh(
        MeshId::BEVEL_CUBE,
        Finish::WetStone,
        pos,
        size,
        [0.68, 0.87, 1.27, 1.0],
    );
    rock.rotation = quat_axis_angle([0.0, 1.0, 0.0], yaw);
    out.push(rock);
}

pub(super) fn bridge(
    out: &mut Vec<MeshInstance>,
    plan: evani_world_engram::bridge::Crossing,
    detail: u8,
) {
    use evani_world_engram::bridge::Member;
    let board = (plan.end - plan.start) / (f32::from(plan.spec.bays) * 6.0);
    for [x, y, z] in plan.deck() {
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Bark,
            [x, y - 0.085, z],
            [board + 0.009, 0.18, plan.spec.width],
            [1.24, 1.08, 0.92, 1.0],
        ));
    }
    for beam in plan.members() {
        let [x, y, z] = beam.to;
        match beam.kind {
            Member::Post => {
                out.push(line(beam.from, beam.to, [0.196, 0.20], Finish::Lacquer));
                ball(out, Finish::Lacquer, [x, y, z], [0.342, 0.34, 0.342]);
                ball(out, Finish::Gold, [x, y - 0.18, z], [0.244, 0.119, 0.248]);
                if detail >= 2 {
                    block(out, Finish::Gold, [x, y - 0.89, z], [0.25, 0.09, 0.25]);
                }
            }
            Member::Rail | Member::Brace => {
                let width = if beam.kind == Member::Brace {
                    0.12
                } else {
                    0.148
                };
                out.push(line(beam.from, beam.to, [width, width], Finish::Lacquer));
            }
        }
    }
    for x in [plan.start + 0.065, plan.end - 0.065] {
        for z in [-1.0, 1.0] {
            block(
                out,
                Finish::WetStone,
                [x, -0.23, z * (plan.spec.width * 0.5 - 0.16)],
                [0.61, 0.98, 0.60],
            );
        }
    }
}

pub(super) fn jump_banks(
    out: &mut Vec<MeshInstance>,
    trees: Option<[MeshId; 2]>,
    detail: u8,
    solids: &mut super::ScenerySolids,
) {
    for ledge in LEDGES {
        let w = ledge.east - ledge.west;
        let x = (ledge.east + ledge.west) * 0.5;
        let z = CROSSING_Z;
        let y = ledge.height;
        let side = ledge.half_depth;
        // Set the core back inside the scalloped border. Ledge tops still
        // meet the playable height, including the two inner takeoff edges.
        block(
            out,
            Finish::Soil,
            [x, y - 0.91, z],
            [w - 0.31, 1.27, 2.0 * side - 0.41],
        );
        block(
            out,
            Finish::Grass,
            [x, y - 0.129, z],
            [w - 0.06, 0.258, 2.0 * side - 0.08],
        );
        for sign in [-1.0, 1.0] {
            for j in 0..9 {
                let t = (j as f32 + 0.5) / 9.0;
                let cx = ledge.west + t * w;
                let dz = z + sign * (side - 0.091);
                let d = (j * 7 % 5) as f32 * 0.046;
                let mut lobe = mesh(
                    MeshId::SPHERE,
                    Finish::Soil,
                    [cx, y - 0.697 - d, dz - 0.068 * sign],
                    [w / 9.0 + 0.32, 1.05 + d * 1.3, 0.756],
                    [1.50 + (j % 4) as f32 * 0.13, 1.14, 0.79, 1.0],
                );
                lobe.rotation = quat_axis_angle([0.0, 0.0, 1.0], (j as f32 * 1.45).sin() * 0.16);
                out.push(lobe);
                if detail >= 1 {
                    out.push(mesh(
                        MeshId::SPHERE,
                        Finish::Foliage,
                        [cx, y - 0.247 - d * 0.26, dz],
                        [w / 9.0 + 0.22, 0.47 + d * 0.37, 0.68],
                        [2.78, 1.72, 0.68, 1.0],
                    ));
                    if j % 3 != 1 {
                        out.push(mesh(
                            MeshId::SPHERE,
                            Finish::Soil,
                            [cx - 0.126, y - 0.63 - d, dz + sign * 0.279],
                            [0.117, 0.084, 0.11],
                            [2.43, 1.78, 1.17, 1.0],
                        ));
                    }
                }
            }
            for j in 0..5 {
                let inner = x + sign * (w * 0.5 - 0.115);
                let zz = z - side + (j as f32 + 0.5) * side * 0.4;
                ball(
                    out,
                    Finish::Soil,
                    [inner - sign * 0.059, y - 0.766, zz],
                    [0.61, 1.18, 0.84],
                );
                out.push(mesh(
                    MeshId::SPHERE,
                    Finish::Foliage,
                    [inner, y - 0.237, zz],
                    [0.49, 0.461, 0.78],
                    [2.73, 1.68, 0.65, 1.0],
                ));
            }
        }
    }
    let root = [-12.64, 0.61, 18.18];
    tree(out, root, 0.71, trees);
    solids.round(root, 0.16, 2.1);
    if detail >= 2 {
        for (x, z, s) in [
            (-11.7, 19.86, 0.78),
            (-10.67, 19.91, 0.63),
            (-9.86, 20.18, 0.48),
            (-0.84, 19.66, 0.53),
            (0.37, 19.97, 0.68),
        ] {
            leafy(out, [x, 0.60, z], s, x);
            flowers(out, x + 0.13, 0.67, z + 0.19, 0.49);
        }
    }
    // A broken waterline behind the gap, below the jumping lane.
    for (x, d) in [(-7.23, 0.73), (-6.73, 0.45), (-4.42, 0.93), (-3.87, 0.53)] {
        ball(
            out,
            Finish::WetStone,
            [x, -0.484, 17.19],
            [d, d * 0.95, d * 0.91],
        );
    }
    for i in 0..20 {
        let x = -8.67 + ((i * 11) % 19) as f32 * 0.33;
        let z = 18.4 + (i % 7) as f32 * 0.84;
        out.push(mesh(
            MeshId::SPHERE,
            Finish::Glow,
            [x, -0.579, z],
            [0.23 + 0.13 * (i % 4) as f32, 0.016, 0.076],
            [0.44, 1.32, 3.54, 1.0],
        ));
    }
}

#[cfg(feature = "bright-toon-geometry")]
pub(super) fn roadside(
    out: &mut Vec<MeshInstance>,
    _terrain: &Terrain,
    trees: Option<[MeshId; 2]>,
) {
    for (x, y, z, s) in [
        (30.217, 1.743, -12.074, 0.694),
        (30.461, 2.256, -9.412, 0.731),
        (31.553, 2.432, -8.189, 0.514),
        (29.473, 2.541, -4.913, 0.815),
        (27.151, 3.573, -0.541, 0.754),
        (29.828, 3.772, -1.053, 0.724),
        (31.14, 3.745, 0.291, 0.611),
        (28.524, 3.373, 3.249, 0.727),
        (18.31, 0.925, -11.964, 0.658),
        (17.09, 1.064, -9.245, 0.694),
        (24.92, 3.073, 21.694, 0.685),
        (28.615, 3.995, 22.941, 0.915),
        (32.233, 4.395, 22.479, 0.828),
        (36.164, 4.297, 20.264, 1.013),
        (27.49, 0., -4.684, 0.811),
        (25.17, 0., 0.663, 0.762),
        (15.488, 0., -4.621, 0.837),
        (13.137, 0., 0.182, 0.954),
    ] {
        tree(out, [x, y, z], s, trees);
        leafy(out, [x + s * 0.583, y, z + s * 0.478], s * 0.63, z);
    }
    for (x, z, s) in [
        (29.19, -14.21, 0.833),
        (29.4, -13.436, 0.71),
        (28.92, -11.312, 0.93),
        (28.57, -9.457, 0.889),
        (27.974, -7.322, 0.998),
        (26.145, -4.43, 0.878),
        (24.981, -1.212, 1.17),
        (20.535, -14.49, 0.838),
        (20.521, -13.44, 0.961),
        (19.468, -10.347, 1.291),
        (18.461, -8.21, 1.126),
    ] {
        for j in 0..5 {
            let (sn, cs) = (j as f32 * 2.445).sin_cos();
            let d = s * (1.021 + 0.33 * cs);
            out.push(mesh(
                MeshId::SPHERE,
                Finish::Foliage,
                [x + 0.374 * sn, 0.08 + 0.204 * s, z + 0.415 * cs],
                [d, d * 0.969, d],
                [1.416 + 0.57 * cs, 1.361 + 0.16 * sn, 0.713, 1.],
            ));
        }
        leafy(out, [x + 0.161, 0.061, z + 0.681], s * 0.472, z);
    }
    // Fair-weather banks beyond the racing infield.
    for (x, y, z, w) in [
        (25.3, 11.8, 53., 13.7),
        (11.8, 13.71, 61., 18.7),
        (48.1, 14.742, 65., 15.4),
    ] {
        for (dx, dy, k) in [
            (-0.74, 0.011, 0.214),
            (-0.499, 0.055, 0.377),
            (-0.27, 0.091, 0.5),
            (0., 0.183, 0.636),
            (0.271, 0.073, 0.458),
            (0.491, 0., 0.312),
            (0.669, -0.033, 0.201),
            (0.793, -0.081, 0.113),
        ] {
            out.push(mesh(
                MeshId::SPHERE,
                Finish::Plaster,
                [x + w * dx, y + w * dy, z + w * dx * 0.178],
                [w * k, w * k * 0.889, w * k * 0.852],
                [1.97, 2.58, 4.443, 1.],
            ));
        }
        out.push(mesh(
            MeshId::SPHERE,
            Finish::Plaster,
            [x, y - 0.123 * w, z],
            [w * 1.819, w * 0.158, w * 0.731],
            [1.61, 2.077, 3.899, 1.],
        ));
    }
}

#[cfg(not(feature = "bright-toon-geometry"))]
pub(super) fn roadside(out: &mut Vec<MeshInstance>, terrain: &Terrain, trees: Option<[MeshId; 2]>) {
    for (at, size) in [
        ([31.83, -0.40, -15.25], [6.68, 4.1, 11.5]),
        ([32.29, -0.54, -8.07], [7.35, 5.65, 9.9]),
        ([33.2, -0.77, -0.5], [10.5, 6.3, 9.8]),
        ([18.95, -0.21, -11.24], [4.8, 1.52, 6.9]),
    ] {
        mesa(out, terrain, at, size, [1.22, 0.99, 0.87, 1.0]);
        for k in 0..3 {
            tree(
                out,
                [
                    at[0] + (k as f32 - 1.0) * size[0] * 0.20,
                    at[1] + size[1],
                    at[2] + (k as f32 - 1.0) * size[2] * 0.20,
                ],
                0.81 + 0.19 * k as f32,
                trees,
            );
        }
    }
    for (x, z, s) in [
        (20.53, -13.3, 0.73),
        (19.26, -9.1, 1.02),
        (16.68, -4.62, 0.93),
        (13.71, 0.18, 0.88),
        (27.48, -4.4, 1.12),
        (25.41, 0.71, 0.96),
    ] {
        tree(out, [x, 0.0, z], s, trees);
        leafy(out, [x + 0.62, 0.0, z + 0.42], s * 0.67, z);
        flowers(out, x - 0.61, 0.0, z - 0.47, s * 0.40);
    }
}

pub(super) fn plaza(out: &mut Vec<MeshInstance>, trees: Option<[MeshId; 2]>) {
    let [x, z] = FOUNTAIN;
    shape(
        out,
        MeshId::CYLINDER,
        Finish::Stone,
        [x, 0.083, z],
        [4.43, 0.17, 4.43],
    );
    shape(
        out,
        MeshId::CYLINDER,
        Finish::Grass,
        [x, 0.15, z],
        [4.23, 0.12, 4.23],
    );
    shape(
        out,
        MeshId::CYLINDER,
        Finish::Water,
        [x, 0.56, z],
        [3.27, 0.16, 3.27],
    );
    shape(
        out,
        MeshId::CYLINDER,
        Finish::WetStone,
        [x, 0.91, z],
        [0.43, 0.95, 0.43],
    );
    shape(
        out,
        MeshId::CYLINDER,
        Finish::WetStone,
        [x, 1.29, z],
        [0.73, 0.17, 0.73],
    );
    for (diameter, y, finish) in [
        (0.92, 0.698, Finish::WetStone),
        (0.54, 0.83, Finish::Gold),
        (0.53, 1.14, Finish::Gold),
        (0.77, 1.35, Finish::Gold),
    ] {
        shape(
            out,
            MeshId::CYLINDER,
            finish,
            [x, y, z],
            [diameter, 0.088, diameter],
        );
    }
    ball(out, Finish::Gold, [x, 1.418, z], [0.32, 0.261, 0.32]);
    for row in 0..2 {
        for i in 0..21 {
            let angle = TAU * (i as f32 + row as f32 * 0.5) / 21.0;
            let (s, c) = angle.sin_cos();
            let r = 1.73 - row as f32 * 0.027;
            let color = 0.86 + ((i * 3) % 11) as f32 * 0.023;
            let mut edge = mesh(
                MeshId::BEVEL_CUBE,
                Finish::WetStone,
                [x + s * r, 0.31 + row as f32 * 0.23, z + c * r],
                [0.526, 0.221, 0.38],
                [color, color * 1.04, color * 1.20, 1.0],
            );
            edge.rotation = quat_axis_angle([0.0, 1.0, 0.0], angle);
            out.push(edge);
        }
    }
    for i in 0..16 {
        let (s, c) = (TAU * i as f32 / 16.0).sin_cos();
        let r = 2.03;
        leafy(out, [x + s * r, 0.17, z + c * r], 0.41, i as f32);
        ball(
            out,
            Finish::Foliage,
            [x + s * r, 0.263, z + c * r],
            [0.434, 0.221, 0.416],
        );
        flowers(out, x + s * r, 0.338, z + c * r, 0.46);
    }
    for (x, z, s) in [
        (6.2, 32.2, 0.61),
        (12.48, 33.05, 0.50),
        (14.88, 31.06, 0.65),
        (19.32, 31.9, 0.78),
        (17.17, 36.98, 1.16),
        (6.22, 35.86, 1.1),
    ] {
        if s > 1.0 {
            tree(out, [x, 0.0, z], s, trees);
            continue;
        }
        shape(
            out,
            MeshId::CYLINDER,
            Finish::Soil,
            [x, 0.27, z],
            [s * 1.09, 0.51, s * 1.09],
        );
        ball(
            out,
            Finish::Foliage,
            [x, 0.64, z],
            [s * 1.20, s * 1.20, s * 1.20],
        );
        flowers(out, x, 0.89, z - 0.16, s * 0.52);
    }
    for (x, z) in [(14.4, 30.79), (5.88, 30.98), (12.95, 36.5)] {
        shape(
            out,
            MeshId::CYLINDER,
            Finish::Bark,
            [x, 1.08, z],
            [0.127, 2.15, 0.127],
        );
        ball(out, Finish::Glow, [x, 2.30, z], [0.29, 0.37, 0.29]);
        for h in [2.06, 2.56] {
            block(out, Finish::Bark, [x, h, z], [0.35, 0.113, 0.34]);
        }
        ball(out, Finish::Gold, [x, 2.67, z], [0.16; 3]);
    }
    let at = |i| {
        let t = i as f32 / 14.0;
        [
            10.5 + t * 6.96,
            4.46 - 1.53 * t * (1.0 - t),
            32.40 + t * 0.56,
        ]
    };
    for i in 0..14 {
        let [x, y, z] = at(i);
        out.push(line(at(i), at(i + 1), [0.032, 0.035], Finish::Bark));
        let mut flag = mesh(
            MeshId::CONE,
            [Finish::Lacquer, Finish::Plaster, Finish::Foliage][i % 3],
            [x + 0.20, y - 0.17, z],
            [0.39, 0.38, 0.071],
            UNTINTED,
        );
        flag.rotation = quat_axis_angle([0.0, 0.0, 1.0], std::f32::consts::PI);
        out.push(flag);
    }
}
