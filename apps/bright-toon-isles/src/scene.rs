//! Places Bright Toon objects into the islets using the public styling API.
use evani_core::{
    App,
    ecs::{Stage, SystemDesc, World},
    time::Time,
};
use evani_kit_bright_toon_isles::{COINS, Layout, Player, ScenerySolids, floor};
use evani_look_bright_toon::Finish;
use evani_render::{
    math::quat_axis_angle,
    mesh::{Mesh, MeshId, MeshLibrary},
    world::{MeshInstance, RenderWorld},
};
use evani_world_engram::Definition;
use std::f32::consts::{FRAC_PI_2, TAU};

#[path = "art_direction.rs"]
mod art_direction;
#[cfg(feature = "bright-toon-geometry")]
#[path = "race.rs"]
mod race;
#[cfg(feature = "bright-toon-geometry")]
#[path = "sunbend.rs"]
mod sunbend;
#[path = "valley.rs"]
mod valley;

const WHITE: [f32; 4] = [1.06, 1.41, 2.16, 1.0];
const UNTINTED: [f32; 4] = [1.0; 4];

struct Art {
    environment: Vec<MeshInstance>,
    #[cfg(feature = "bright-toon-geometry")]
    race: race::Race,
    #[cfg(not(feature = "bright-toon-geometry"))]
    body: MeshId,
    rim: Option<MeshId>,
    #[cfg(not(feature = "bright-toon-geometry"))]
    tyre: MeshId,
}

fn mesh(
    id: MeshId,
    finish: Finish,
    pos: [f32; 3],
    scale: [f32; 3],
    tint: [f32; 4],
) -> MeshInstance {
    MeshInstance {
        scale,
        material: finish.slot(),
        color: tint,
        ..MeshInstance::new(id, pos)
    }
}

fn shape(out: &mut Vec<MeshInstance>, id: MeshId, finish: Finish, pos: [f32; 3], scale: [f32; 3]) {
    out.push(mesh(id, finish, pos, scale, UNTINTED));
}

fn ball(out: &mut Vec<MeshInstance>, finish: Finish, pos: [f32; 3], scale: [f32; 3]) {
    shape(out, MeshId::SPHERE, finish, pos, scale);
}

fn block(out: &mut Vec<MeshInstance>, finish: Finish, pos: [f32; 3], scale: [f32; 3]) {
    shape(out, MeshId::BEVEL_CUBE, finish, pos, scale);
}

fn line(a: [f32; 3], b: [f32; 3], thickness: [f32; 2], finish: Finish) -> MeshInstance {
    let v = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let yaw = v[0].atan2(v[2]);
    let length = v[0].hypot(v[2]);
    let pitch = -v[1].atan2(length);
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    let mut part = mesh(
        MeshId::BEVEL_CUBE,
        finish,
        [
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5,
            (a[2] + b[2]) * 0.5,
        ],
        [
            thickness[0],
            thickness[1],
            length.hypot(v[1]) + thickness[0] * 0.2,
        ],
        UNTINTED,
    );
    part.rotation = [cy * sp, sy * cp, -sy * sp, cy * cp];
    part
}

fn tree(out: &mut Vec<MeshInstance>, at: [f32; 3], s: f32, meshes: Option<[MeshId; 2]>) {
    let [x, y, z] = at;
    if let Some([trunk, canopy]) = meshes {
        shape(out, trunk, Finish::Bark, at, [s; 3]);
        shape(out, canopy, Finish::Foliage, at, [s; 3]);
        return;
    }
    shape(
        out,
        MeshId::CYLINDER,
        Finish::Bark,
        [x, y + s * 0.86, z],
        [0.44 * s, 2.1 * s, 0.45 * s],
    );
    for (dx, dz, h, size) in [
        (0.0, 0.0, 2.52, 1.46),
        (-0.74, 0.20, 2.24, 1.15),
        (0.56, 0.56, 2.10, 1.35),
        (0.38, -0.73, 2.26, 1.28),
        (-0.42, -0.6, 2.59, 1.06),
    ] {
        ball(
            out,
            Finish::Foliage,
            [x + dx * s, y + h * s, z + dz * s],
            [size * s, size * s * 0.90, size * s],
        );
    }
}

#[cfg(not(feature = "bright-toon-geometry"))]
fn road_mesh(layout: &Layout) -> Mesh {
    let mut road = Mesh::default();
    let points = &layout.track.samples;
    for (i, sample) in points.iter().enumerate() {
        let n = [sample.tangent[1], -sample.tangent[0]];
        for side in [layout.track.half_width, -layout.track.half_width] {
            road.vertices.push([
                sample.pos[0] + n[0] * side,
                sample.pos[1],
                sample.pos[2] + n[1] * side,
                0.0,
                1.0,
                0.0,
            ]);
        }
        let a = i as u32 * 2;
        let b = ((i + 1) % points.len()) as u32 * 2;
        road.indices
            .extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
    }
    road
}

#[cfg(feature = "bright-toon-geometry")]
fn geometry(library: &mut MeshLibrary, w: &Definition) -> (Option<[MeshId; 2]>, Option<MeshId>) {
    use evani_look_bright_toon::geometry::{curved_roof, render_mesh};
    use evani_look_bright_toon::grove::orchard_tree;
    let seed = if w.generator.is_some() {
        u64::from(w.stream("canopy"))
    } else {
        911
    };
    let [trunk, crown] = orchard_tree(seed, 3.43, 1.67, 11);
    let trunk = library.add(render_mesh(trunk));
    let crown = library.add(render_mesh(crown));
    let roof = library.add(render_mesh(curved_roof(4.5, 3.92, 1.35, 29)));
    (trunk.zip(crown).map(|(trunk, crown)| [trunk, crown]), roof)
}

#[cfg(not(feature = "bright-toon-geometry"))]
fn road_decor(out: &mut Vec<MeshInstance>, layout: &Layout, solids: &mut ScenerySolids) {
    let points = &layout.track.samples;
    for (i, a) in points.iter().enumerate() {
        let b = &points[(i + 1) % points.len()];
        for side in [-1.0, 1.0] {
            let at = |s: &evani_kit_kart_racer::track::Sample, d: f32, y: f32| {
                [
                    s.pos[0] + side * d * s.tangent[1],
                    y,
                    s.pos[2] - side * d * s.tangent[0],
                ]
            };
            let mut marking = line(
                at(a, 2.70, 0.10),
                at(b, 2.70, 0.10),
                [0.10, 0.012],
                Finish::Plaster,
            );
            marking.color = WHITE;

            let from = at(a, 3.22, 0.49);
            let to = at(b, 3.22, 0.49);
            let access = evani_world_engram::style::road_access;
            if !access(from) && !access(to) {
                out.push(marking);
                out.push(line(from, to, [0.18, 0.19], Finish::Lacquer));
                solids.rail(from, to, 0.095);
            }
            if i % 4 == 0 && !access(from) {
                solids.add(at(a, 3.22, 0.33), [0.33, 0.65, 0.35]);
                out.push(mesh(
                    MeshId::BEVEL_CUBE,
                    Finish::Plaster,
                    at(a, 3.22, 0.33),
                    [0.33, 0.65, 0.35],
                    WHITE,
                ));
            }
        }
        if i % 8 == 3 {
            let mut mark = line(
                [a.pos[0], 0.098, a.pos[2]],
                [b.pos[0], 0.098, b.pos[2]],
                [0.06, 0.013],
                Finish::Gold,
            );
            mark.color = [0.93, 0.92, 0.61, 1.0];
            out.push(mark);
        }
    }
}

fn house(out: &mut Vec<MeshInstance>, x: f32, z: f32, w: f32, roof: Option<MeshId>) {
    let front = z - 1.72;
    let plaster = if w > 4.8 {
        [1.32, 1.04, 0.68, 1.0]
    } else if w > 4.0 {
        [1.25, 0.78, 0.62, 1.0]
    } else {
        [1.19, 1.04, 0.92, 1.0]
    };
    let start = out.len();
    out.push(mesh(
        MeshId::BEVEL_CUBE,
        Finish::Plaster,
        [x, 1.43, z],
        [w, 2.86, 3.41],
        plaster,
    ));
    out.push(mesh(
        MeshId::DOME,
        Finish::Plaster,
        [x, 2.80, z],
        [w * 0.955, 2.24, 3.40],
        plaster,
    ));
    if let Some(id) = roof {
        shape(
            out,
            id,
            Finish::GlazedTile,
            [x, 2.86, z],
            [w / 4.0, 1.0, 1.0],
        );
    } else {
        shape(
            out,
            MeshId::DOME,
            Finish::GlazedTile,
            [x, 2.86, z],
            [w * 1.16, 2.37, 3.96],
        );
    }
    for edge in [-1.0, 1.0] {
        let rim = |i| {
            let t = i as f32 / 22.0;
            [
                x + w * 0.556 * (2.0 * t - 1.0),
                2.83 + 1.36 * (t * std::f32::consts::PI).sin(),
                z + edge * 2.05,
            ]
        };
        for i in 0..22 {
            let mut glazed = line(rim(i), rim(i + 1), [0.32, 0.33], Finish::GlazedTile);
            glazed.mesh = MeshId::SPHERE;
            glazed.scale[2] *= 1.66;
            out.push(glazed);
        }
    }
    for sign in [-1.0, 1.0] {
        let eave = x + w * 0.548 * sign;
        out.push(line(
            [eave, 2.84, z - 2.04],
            [eave, 2.84, z + 2.04],
            [0.24, 0.29],
            Finish::GlazedTile,
        ));
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Bark,
            [x + w * 0.46 * sign, 1.38, front - 0.04],
            [0.185, 2.76, 0.18],
            [0.91, 1.04, 1.13, 1.0],
        ));
    }

    // The amber clerestory and the shutters stand in front of the plaster.
    for (wx, y, radius) in [
        (x, 3.26, 0.48),
        (x - w * 0.289, 1.58, 0.38),
        (x + w * 0.289, 1.58, 0.38),
    ] {
        ball(
            out,
            Finish::Bark,
            [wx, y, front - 0.04],
            [radius * 2.06, radius * 2.15, 0.23],
        );
        ball(
            out,
            Finish::Gold,
            [wx, y, front - 0.165],
            [radius * 1.86, radius * 1.94, 0.18],
        );
        ball(
            out,
            Finish::Glow,
            [wx, y, front - 0.244],
            [radius * 1.61, radius * 1.68, 0.15],
        );
        block(
            out,
            Finish::Bark,
            [wx, y, front - 0.328],
            [0.069, radius * 1.77, 0.045],
        );
        block(
            out,
            Finish::Bark,
            [wx, y, front - 0.329],
            [radius * 1.64, 0.063, 0.042],
        );
        block(
            out,
            Finish::Bark,
            [wx, y - radius - 0.078, front - 0.271],
            [radius * 2.21, 0.163, 0.37],
        );
        for j in 0..5 {
            let tx = wx + (j as f32 - 2.0) * radius * 0.386;
            let ty = y - radius * 0.88 + (j % 2) as f32 * 0.08;
            ball(
                out,
                Finish::Foliage,
                [tx, ty, front - 0.39],
                [0.24, 0.23, 0.25],
            );
            ball(
                out,
                Finish::Lacquer,
                [tx, ty + 0.088, front - 0.50],
                [0.156, 0.163, 0.18],
            );
            ball(
                out,
                Finish::Gold,
                [tx, ty + 0.11, front - 0.584],
                [0.056; 3],
            );
        }
    }

    // Recessed amber transom over a pair of panelled wooden doors.
    let warm = [1.64, 0.66, 0.081, 1.0];
    block(
        out,
        Finish::Bark,
        [x, 0.67, front - 0.05],
        [1.55, 1.30, 0.21],
    );
    ball(
        out,
        Finish::Bark,
        [x, 1.29, front - 0.071],
        [1.55, 1.26, 0.25],
    );
    out.push(mesh(
        MeshId::SPHERE,
        Finish::Glow,
        [x, 1.247, front - 0.219],
        [1.22, 0.952, 0.092],
        warm,
    ));
    for dx in [-0.69, 0.69] {
        block(
            out,
            Finish::Bark,
            [x + dx, 0.687, front - 0.244],
            [0.173, 1.314, 0.23],
        );
        for h in [0.40, 1.20] {
            block(
                out,
                Finish::Gold,
                [x + dx, h, front - 0.257],
                [0.211, 0.087, 0.247],
            );
        }
    }
    for dx in [-0.39f32, 0.0, 0.39] {
        out.push(line(
            [x, 1.23, front - 0.274],
            [x + dx, 1.679 - 0.32 * dx.abs(), front - 0.274],
            [0.046, 0.039],
            Finish::Bark,
        ));
    }
    for j in 0..8 {
        let dx = (j as f32 - 3.5) * 0.147;
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Bark,
            [x + dx, 0.736, front - 0.247],
            [0.141, 0.958, 0.084],
            [1.73 + 0.33 * (j % 3) as f32, 1.48, 0.72, 1.0],
        ));
    }
    for h in [0.393, 0.814, 1.217] {
        block(
            out,
            Finish::Bark,
            [x, h, front - 0.291],
            [1.19, 0.073, 0.064],
        );
    }
    for sign in [-1.0, 1.0] {
        let px = x + 0.301 * sign;
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Glow,
            [px, 1.019, front - 0.305],
            [0.421, 0.279, 0.035],
            warm,
        ));
        block(
            out,
            Finish::Bark,
            [px, 1.019, front - 0.325],
            [0.037, 0.281, 0.042],
        );
        ball(
            out,
            Finish::Gold,
            [x + 0.092 * sign, 0.708, front - 0.345],
            [0.092; 3],
        );
    }
    for i in 0..14 {
        let at = |i| {
            let a = std::f32::consts::PI * i as f32 / 14.0;
            [x + a.cos() * 0.77, 1.18 + a.sin() * 0.69, front - 0.38]
        };
        let mut hood = line(at(i), at(i + 1), [0.26, 0.26], Finish::GlazedTile);
        hood.mesh = MeshId::SPHERE;
        hood.scale[2] *= 1.58;
        out.push(hood);
    }
    block(
        out,
        Finish::Stone,
        [x, 0.107, front - 0.53],
        [1.94, 0.205, 0.71],
    );
    block(
        out,
        Finish::Stone,
        [x, 0.212, front - 0.37],
        [1.71, 0.197, 0.57],
    );
    let lantern = x + 0.94;
    block(
        out,
        Finish::Bark,
        [lantern, 2.19, front - 0.25],
        [0.13, 0.12, 0.38],
    );
    ball(
        out,
        Finish::Glow,
        [lantern, 1.98, front - 0.43],
        [0.19, 0.32, 0.18],
    );
    for y in [1.80, 2.16] {
        block(
            out,
            Finish::Bark,
            [lantern, y, front - 0.43],
            [0.243, 0.081, 0.238],
        );
    }
    block(
        out,
        Finish::Plaster,
        [x + w * 0.29, 3.65, z + 0.61],
        [0.64, 1.38, 0.66],
    );
    block(
        out,
        Finish::GlazedTile,
        [x + w * 0.29, 4.37, z + 0.61],
        [0.79, 0.23, 0.80],
    );
    // Broad inns get a taller pitched roof. Fit the gable, its trim and
    // window to the same eave datum so their connections stay intact.
    let rise = (0.89 + (w - 3.6) * 0.34).clamp(0.82, 1.46);
    for piece in &mut out[start..] {
        if piece.position[1] >= 2.61 {
            piece.position[1] = 2.8 + (piece.position[1] - 2.8) * rise;
            piece.scale[1] *= rise;
        }
        if piece.material == Finish::GlazedTile.slot() {
            piece.color = if w > 4.8 {
                [1.46, 1.42, 0.89, 1.0]
            } else if w > 4.0 {
                [1.32, 3.54, 0.82, 1.0]
            } else {
                [1.02, 0.77, 2.29, 1.0]
            };
        }
    }
}

fn square(
    out: &mut Vec<MeshInstance>,
    roof: Option<MeshId>,
    trees: Option<[MeshId; 2]>,
    w: &Definition,
    solids: &mut ScenerySolids,
) {
    block(
        out,
        Finish::Stone,
        [12.22, -0.095, 31.12],
        [16.4, 0.24, 15.0],
    );
    solids.paving([12.22, 0.025, 31.12], [16.4, 15.0]);
    for h in &w.buildings {
        let [x, z] = h.at;
        house(out, x, z, h.width, roof);
        for layer in 1..h.tiers() {
            let at = [x, 3.54 + layer as f32 * 1.35, z + 0.59];
            block(out, Finish::Plaster, at, [h.width * 0.49, 2.4, 1.97]);
            ball(
                out,
                Finish::GlazedTile,
                [x, at[1] + 1.19, z + 0.59],
                [h.width * 0.56, 0.93, 2.35],
            );
            ball(out, Finish::Glow, [x, at[1], z - 0.44], [0.61, 0.76, 0.18]);
        }
        if w.detail.town >= 1 {
            for [px, pz] in h.openings() {
                for dx in [-0.55, 0.55] {
                    block(
                        out,
                        Finish::GlazedTile,
                        [px + dx, 1.60, pz - 0.13],
                        [0.20, 0.89, 0.17],
                    );
                }
                for j in -2..=2 {
                    ball(
                        out,
                        Finish::Foliage,
                        [px + j as f32 * 0.18, 1.19, pz - 0.34],
                        [0.24, 0.20, 0.32],
                    );
                }
            }
        }
        if w.detail.town >= 2 {
            for dx in [-1.0, 1.0] {
                let px = x + dx * 0.96;
                block(out, Finish::Bark, [px, 0.33, z - 2.42], [0.52, 0.60, 0.48]);
                ball(
                    out,
                    Finish::Foliage,
                    [px, 0.86, z - 2.42],
                    [0.60, 0.71, 0.62],
                );
            }
        }
    }
    art_direction::plaza(out, trees);

    let [fx, fz] = art_direction::FOUNTAIN;
    solids.round([fx, 0., fz], 1.90, 1.42);
    let [x, z] = [16.05, 28.88];
    solids.add([x, 0.53, z], [2.91, 1.05, 1.31]);
    block(out, Finish::Bark, [x, 0.53, z], [2.91, 1.05, 1.31]);
    for i in 0..10 {
        let px = x - 1.30 + i as f32 * 0.288;
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Bark,
            [px, 0.51, z - 0.666],
            [0.276, 0.88, 0.12],
            [1.01 + (i % 3) as f32 * 0.13, 0.99, 0.72, 1.0],
        ));
    }
    for h in [0.20, 0.92, 1.078] {
        block(out, Finish::Bark, [x, h, z - 0.706], [3.05, 0.123, 0.18]);
    }
    for px in [x - 1.37, x + 1.37] {
        for pz in [z - 0.59, z + 0.62] {
            block(out, Finish::Bark, [px, 1.36, pz], [0.137, 2.70, 0.137]);
        }
    }
    for px in [x - 1.37, x + 1.37] {
        for y in [1.17, 2.29] {
            block(out, Finish::Gold, [px, y, z - 0.59], [0.168, 0.077, 0.169]);
        }
    }
    let mut fabric = mesh(
        MeshId::BEVEL_CUBE,
        Finish::Fabric,
        [x, 2.70, z - 0.041],
        [3.27, 0.135, 2.02],
        UNTINTED,
    );
    fabric.rotation = quat_axis_angle([1.0, 0.0, 0.0], -0.20);
    out.push(fabric);
    for i in 0..12 {
        // The shared Fabric recipe lays cream and red along world X.
        ball(
            out,
            Finish::Fabric,
            [x - 1.50 + i as f32 * 0.273, 2.49, z - 1.00],
            [0.34, 0.39, 0.22],
        );
    }
    for i in 0..3 {
        let px = x - 0.91 + 0.91 * i as f32;
        let tint = [
            [1.24, 0.026, 0.051, 1.0],
            [1.62, 0.58, 0.027, 1.0],
            [0.36, 1.26, 0.047, 1.0],
        ][i];
        block(
            out,
            Finish::Bark,
            [px, 1.145, z - 0.23],
            [0.874, 0.193, 0.791],
        );
        for sign in [-1.0, 1.0] {
            block(
                out,
                Finish::Bark,
                [px + sign * 0.422, 1.249, z - 0.23],
                [0.051, 0.19, 0.79],
            );
        }
        for layer in 0..=usize::from(w.detail.town.min(3)) {
            let count = 4 - layer;
            // Each apple touches four fruit underneath in a close-packed
            // square pyramid. The first course sits directly on its tray.
            for row in 0..count {
                for col in 0..count {
                    let step = |i: usize| (i as f32 - (count - 1) as f32 * 0.5) * 0.196;
                    let fx = px + step(col);
                    let fz = z - 0.23 + step(row);
                    let fy = 1.342 + layer as f32 * 0.146;
                    out.push(mesh(
                        MeshId::SPHERE,
                        Finish::Plaster,
                        [fx, fy, fz],
                        [0.207, 0.206, 0.207],
                        tint,
                    ));
                    if layer == usize::from(w.detail.town.min(3)) {
                        ball(
                            out,
                            Finish::Foliage,
                            [fx + 0.025, fy + 0.102, fz],
                            [0.093, 0.049, 0.062],
                        );
                    }
                }
            }
        }
        out.push(mesh(
            MeshId::BEVEL_CUBE,
            Finish::Bark,
            [px, 1.218, z - 0.624],
            [0.867, 0.164, 0.059],
            [1.66, 1.47, 1.12, 1.0],
        ));
        for dx in [-0.36, 0.36] {
            ball(out, Finish::Gold, [px + dx, 1.223, z - 0.657], [0.047; 3]);
        }
    }
    for (px, pz) in [(17.87, 28.65), (14.76, 29.91)] {
        shape(
            out,
            MeshId::CYLINDER,
            Finish::Bark,
            [px, 0.355, pz],
            [0.60, 0.69, 0.62],
        );
        for h in [0.135, 0.573] {
            shape(
                out,
                MeshId::CYLINDER,
                Finish::Steel,
                [px, h, pz],
                [0.613, 0.063, 0.633],
            );
        }
    }
    for (px, pz) in [(15.65, 24.34), (16.89, 24.55), (8.42, 24.67)] {
        let center = [px, 0.31, pz];
        let size = [0.29, 0.65, 0.31];
        block(out, Finish::Bark, center, size);
        solids.add(center, size);
        ball(out, Finish::Gold, [px, 0.68, pz], [0.365, 0.329, 0.353]);
    }
    solids.rail([15.65, 0.36, 24.34], [16.89, 0.36, 24.55], 0.08);
    out.push(line(
        [15.65, 0.36, 24.34],
        [16.89, 0.36, 24.55],
        [0.155, 0.160],
        Finish::Bark,
    ));
}

/// The same orchard, glazed tiles and plaster used inside the island are
/// the building materials of the country roads beyond it.
fn vineyards(app: &mut App, roof: Option<MeshId>) -> Result<(), String> {
    use evani_kit_bright_toon_isles::frontier::{self, Models};
    let mut lib = app.world.res_mut::<MeshLibrary>();
    let mut models = Models::new(&app.world.res::<Definition>().style);
    #[cfg(feature = "bright-toon-geometry")]
    let seed = app.world.res::<Definition>().stream("orchard-cuttings");
    for i in 0..4 {
        let mut pieces = Vec::new();
        #[cfg(feature = "bright-toon-geometry")]
        {
            use evani_look_bright_toon::{geometry::render_mesh, grove::orchard_tree};
            let [stem, crown] = orchard_tree(
                u64::from(seed.rotate_left(i * 7)),
                3.43,
                1.42 + 0.111 * i as f32,
                9 + i,
            );
            let upload =
                |lib: &mut MeshLibrary, m| lib.try_add(render_mesh(m)).map_err(|e| e.to_string());
            let pair = [upload(&mut lib, stem)?, upload(&mut lib, crown)?];
            tree(&mut pieces, [0.; 3], 1., Some(pair));
            models.tree(&mut lib, pieces, 0.422)?;
            for id in pair {
                lib.remove(id);
            }
        }
        #[cfg(not(feature = "bright-toon-geometry"))]
        {
            tree(&mut pieces, [0.; 3], 1., None);
            for (j, p) in pieces.iter_mut().enumerate().skip(1) {
                p.position[1] += 0.092 * (i + j as u32) as f32;
            }
            models.tree(&mut lib, pieces, 0.44)?;
        }
    }
    for (i, width) in [3.75, 4.55, 5.19, 3.98].into_iter().enumerate() {
        let mut parts = Vec::new();
        house(&mut parts, 0., 0., width, roof);
        for side in [-1., 1.] {
            for z in [-0.79, 0.79] {
                block(
                    &mut parts,
                    Finish::Bark,
                    [width * 0.5 * side, 1.58, z],
                    [0.154, 1.19, 0.836],
                );
                block(
                    &mut parts,
                    Finish::Glow,
                    [(width * 0.5 + 0.086) * side, 1.58, z],
                    [0.035, 0.992, 0.678],
                );
                block(
                    &mut parts,
                    Finish::Bark,
                    [(width * 0.5 + 0.113) * side, 1.59, z],
                    [0.045, 0.055, 0.701],
                );
                block(
                    &mut parts,
                    Finish::Stone,
                    [(width * 0.5 + 0.083) * side, 0.943, z],
                    [0.265, 0.121, 0.901],
                );
            }
            let x = width * 0.263 * side;
            block(
                &mut parts,
                Finish::Bark,
                [x, 1.569, 1.718],
                [0.817, 1.165, 0.129],
            );
            block(
                &mut parts,
                Finish::Glow,
                [x, 1.569, 1.791],
                [0.682, 0.997, 0.071],
            );
            block(
                &mut parts,
                Finish::Bark,
                [x, 1.569, 1.839],
                [0.722, 0.077, 0.044],
            );
        }
        let tower = i == 3;
        if tower {
            block(
                &mut parts,
                Finish::Plaster,
                [0., 4.183, 0.],
                [1.817, 2.664, 1.817],
            );
            block(
                &mut parts,
                Finish::Stone,
                [0., 5.577, 0.],
                [2.151, 0.258, 2.151],
            );
            for x in [-0.812, 0.812] {
                for z in [-0.812, 0.812] {
                    block(
                        &mut parts,
                        Finish::Bark,
                        [x, 6.39, z],
                        [0.191, 1.553, 0.191],
                    );
                }
            }
            shape(
                &mut parts,
                MeshId::CYLINDER,
                Finish::Gold,
                [0., 6.384, 0.],
                [0.781, 1.079, 0.781],
            );
            shape(
                &mut parts,
                MeshId::CONE,
                Finish::GlazedTile,
                [0., 7.933, 0.],
                [3.3, 1.773, 3.3],
            );
            ball(&mut parts, Finish::Gold, [0., 8.843, 0.], [0.326; 3]);
        }
        #[cfg(feature = "bright-toon-geometry")]
        evani_look_bright_toon::frontage(&mut parts, width, i);
        models.home(&mut lib, parts, [width, 3.41], tower)?;
    }
    drop(lib);
    frontier::install(
        app,
        models,
        evani_look_bright_toon::country_palette(),
        false,
    )
}

pub fn install(app: &mut App) {
    app.context("bright-toon-isles")
        .resource(MeshLibrary::default());
    let layout = app.world.res::<Layout>();
    let mut meshes = app.world.res_mut::<MeshLibrary>();
    let mut solids = app.world.res_mut::<ScenerySolids>();
    #[cfg(not(feature = "bright-toon-geometry"))]
    let road = {
        let surface = road_mesh(&layout);
        solids.asphalt(&surface.vertices, &surface.indices);
        meshes.add(surface)
    };
    #[cfg(feature = "bright-toon-geometry")]
    let road = sunbend::build(&mut meshes, &layout.track, &mut solids);
    let w = app.world.res::<Definition>();
    let paths = app.world.res::<evani_world_engram::seeded::IslesPlan>();
    let terrain = valley::terrain(&mut meshes, &w, &paths);
    #[cfg(feature = "bright-toon-textures")]
    let sky = evani_look_bright_toon::surface::PaintedSky::default().dome(&mut meshes);
    #[cfg(feature = "bright-toon-geometry")]
    let (tree_meshes, roof) = geometry(&mut meshes, &w);
    #[cfg(not(feature = "bright-toon-geometry"))]
    let (tree_meshes, roof, body) = (None, None, MeshId::BEVEL_CUBE);
    #[cfg(feature = "bright-toon-geometry")]
    let race = race::Race::install(&mut meshes);
    #[cfg(feature = "bright-toon-geometry")]
    let rim = {
        use evani_look_bright_toon::geometry::{render_mesh, rolled_rim};
        meshes.add(render_mesh(rolled_rim(32)))
    };
    #[cfg(not(feature = "bright-toon-geometry"))]
    let (rim, tyre) = (None, MeshId::CYLINDER);
    drop(meshes);
    let mut environment = Vec::new();
    #[cfg(feature = "bright-toon-textures")]
    environment.extend(sky);
    valley::landscape(
        &mut environment,
        &terrain,
        tree_meshes,
        &w,
        &paths,
        &mut solids,
    );
    #[cfg(feature = "bright-toon-geometry")]
    environment.extend(road);
    #[cfg(not(feature = "bright-toon-geometry"))]
    if let Some(road) = road {
        shape(&mut environment, road, Finish::Asphalt, [0.0; 3], [1.0; 3]);
    }
    #[cfg(not(feature = "bright-toon-geometry"))]
    road_decor(&mut environment, &layout, &mut solids);
    art_direction::roadside(&mut environment, &terrain, tree_meshes);
    square(&mut environment, roof, tree_meshes, &w, &mut solids);
    drop(paths);
    drop(solids);
    if w.detail.road >= 1 {
        for (i, sample) in layout.track.samples.iter().enumerate().step_by(7) {
            for side in [-1.0, 1.0] {
                let p = [
                    sample.pos[0] + side * 4.48 * sample.tangent[1],
                    0.29,
                    sample.pos[2] - side * 4.48 * sample.tangent[0],
                ];
                if evani_world_engram::style::sunbend_outlet(p[0], p[2], 1.7) {
                    continue;
                }
                // A normal offset can loop back into the opposite verge on
                // tight turns. Test clearance against the complete centreline.
                if layout
                    .track
                    .samples
                    .iter()
                    .any(|a| (p[0] - a.pos[0]).hypot(p[2] - a.pos[2]) < 4.20)
                {
                    continue;
                }
                ball(&mut environment, Finish::Grass, p, [1.53, 0.81, 1.56]);
                if i % 3 == 0 {
                    tree(&mut environment, [p[0], 0.26, p[2]], 0.68, tree_meshes);
                }
            }
        }
    }

    if w.detail.harmonize {
        for item in &mut environment {
            if item.material == Finish::Bark.slot() {
                item.color[0] *= 1.18;
                item.color[1] *= 1.09;
            }
            if item.material == Finish::Grass.slot() {
                item.color[0] *= 1.13;
            }
        }
    }
    drop(w);
    drop(layout);
    #[cfg(feature = "bright-toon-layering")]
    {
        let shade = valley::ground_shade(&environment, tree_meshes, &terrain);
        let mut target = app
            .world
            .res_mut::<evani_render::kit_material::KitMaterial>();
        if let Err(error) = shade.install(&mut target) {
            app.world
                .res_mut::<evani_core::overlay::ErrorLog>()
                .error(error.to_string());
        }
    }
    let mut game = app.context("bright-toon-isles");
    game.resource(Art {
        environment,
        #[cfg(feature = "bright-toon-geometry")]
        race,
        #[cfg(not(feature = "bright-toon-geometry"))]
        body,
        rim,
        #[cfg(not(feature = "bright-toon-geometry"))]
        tyre,
    });
    game.system(SystemDesc::new("bright_toon_isles.draw", Stage::Frame, draw).order(-50));
    if let Err(message) = vineyards(app, roof) {
        app.world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
    }
}

fn fox(out: &mut Vec<MeshInstance>, [x, y, z]: [f32; 3], yaw: f32, jump: f32) {
    let (s, c) = yaw.sin_cos();
    let (ys, yc) = (yaw * 0.5).sin_cos();
    let apricot = [1.05, 0.102, 0.035, 1.0];
    let cream = [1.08, 1.22, 1.30, 1.0];
    let knitted = [0.010, 0.50, 0.079, 1.0];
    let seam = [0.52, 0.73, 0.54, 1.0];
    let a = jump.clamp(-1.0, 1.0);
    let mut part = |id, finish, [px, py, pz]: [f32; 3], size, tint, roll: f32| {
        let mut instance = mesh(
            id,
            finish,
            [x + c * px + s * pz, y + py, z - s * px + c * pz],
            size,
            tint,
        );
        let (rs, rc) = (roll * 0.5).sin_cos();
        instance.rotation = [ys * rs, ys * rc, yc * rs, yc * rc];
        out.push(instance);
    };

    part(
        MeshId::SPHERE,
        Finish::Rubber,
        [0.0, 0.28, 0.0],
        [0.50, 0.35, 0.44],
        UNTINTED,
        0.0,
    );
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.0, 0.54, 0.0],
        [0.676, 0.666, 0.59],
        knitted,
        0.0,
    );
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.0, 0.74, -0.22],
        [0.81, 0.305, 0.49],
        [0.011, 0.59, 0.096, 1.0],
        0.0,
    );
    part(
        MeshId::SPHERE,
        Finish::Foliage,
        [0.0, 0.83, 0.12],
        [0.54, 0.19, 0.41],
        seam,
        0.0,
    );
    part(
        MeshId::BEVEL_CUBE,
        Finish::Foliage,
        [0.0, 0.55, 0.264],
        [0.039, 0.36, 0.043],
        seam,
        0.0,
    );
    part(
        MeshId::BEVEL_CUBE,
        Finish::Gold,
        [0.0, 0.673, 0.291],
        [0.048, 0.087, 0.022],
        UNTINTED,
        0.0,
    );

    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.0, 1.11, 0.038],
        [0.89, 0.73, 0.76],
        apricot,
        0.0,
    );
    for side in [-1.0, 1.0] {
        part(
            MeshId::CONE,
            Finish::Plaster,
            [side * 0.268, 1.465, 0.015],
            [0.358, 0.398, 0.342],
            apricot,
            -side * 0.25,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.28, 1.49, 0.112],
            [0.152, 0.22, 0.124],
            [1.0, 0.61, 0.56, 1.0],
            -side * 0.22,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.233, 1.018, 0.273],
            [0.41, 0.31, 0.35],
            cream,
            side * 0.37,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.161, 1.216, 0.343],
            [0.171, 0.217, 0.136],
            WHITE,
            side * 0.11,
        );
        part(
            MeshId::SPHERE,
            Finish::Rubber,
            [side * 0.162, 1.215, 0.401],
            [0.091, 0.135, 0.048],
            [0.44, 0.38, 0.43, 1.0],
            side * 0.11,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.155 - 0.013, 1.241, 0.427],
            [0.027, 0.032, 0.013],
            WHITE,
            0.0,
        );
    }
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.0, 1.034, 0.393],
        [0.34, 0.245, 0.30],
        cream,
        0.0,
    );
    part(
        MeshId::SPHERE,
        Finish::Rubber,
        [0.0, 1.092, 0.529],
        [0.139, 0.10, 0.105],
        [0.44, 0.37, 0.38, 1.0],
        0.0,
    );
    part(
        MeshId::SPHERE,
        Finish::Rubber,
        [0.0, 0.980, 0.522],
        [0.173, 0.061 + a.abs() * 0.029, 0.066],
        [0.55, 0.43, 0.47, 1.0],
        0.0,
    );

    for side in [-1.0, 1.0] {
        let sweep = side * a;
        let lift = a.abs() * (0.055 + side * 0.035);
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.288, 0.64 + lift, 0.056 + sweep * 0.14],
            [0.26, 0.36, 0.34],
            knitted,
            -side * 0.32,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [side * 0.376, 0.533 + 1.32 * lift, 0.14 + sweep * 0.22],
            [0.23, 0.214, 0.243],
            apricot,
            0.0,
        );
        let foot = [side * 0.188, 0.071 + lift, 0.045 + sweep * 0.235];
        part(
            MeshId::SPHERE,
            Finish::Rubber,
            [foot[0], 0.195 + lift, 0.045 + sweep * 0.132],
            [0.261, 0.31, 0.28],
            UNTINTED,
            0.0,
        );
        part(
            MeshId::SPHERE,
            Finish::Bark,
            foot,
            [0.27, 0.15, 0.36],
            [0.87, 0.94, 1.05, 1.0],
            0.0,
        );
        part(
            MeshId::SPHERE,
            Finish::Plaster,
            [foot[0], foot[1] - 0.042, foot[2] + 0.025],
            [0.26, 0.067, 0.345],
            cream,
            0.0,
        );
        part(
            MeshId::BEVEL_CUBE,
            Finish::Plaster,
            [side * 0.084, 0.728, 0.269],
            [0.028, 0.122, 0.041],
            cream,
            side * 0.24,
        );
    }
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.109, 0.471, -0.29],
        [0.34, 0.26, 0.40],
        apricot,
        -0.15,
    );
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.205, 0.483, -0.487],
        [0.54, 0.50, 0.68],
        apricot,
        -0.37,
    );
    part(
        MeshId::SPHERE,
        Finish::Plaster,
        [0.271, 0.618, -0.676],
        [0.42, 0.38, 0.395],
        cream,
        -0.51,
    );
}

#[cfg(not(feature = "bright-toon-geometry"))]
fn kart(out: &mut Vec<MeshInstance>, p: &Player, art: &Art, detail: u8) {
    let body = art.body;
    let [x, y, z] = p.kart.pos;
    let (s, c) = p.kart.yaw.sin_cos();
    let point = |[px, py, pz]: [f32; 3]| {
        [
            x + c * px + s * pz,
            y + py + p.kart.hop,
            z - s * px + c * pz,
        ]
    };
    let mut base = mesh(
        body,
        Finish::Lacquer,
        point([0.0, 0.49, 0.0]),
        [1.53, 0.75, 2.14],
        UNTINTED,
    );
    base.rotation = quat_axis_angle([0.0, 1.0, 0.0], p.kart.yaw);
    out.push(base);
    let mut part = |id, finish, local, scale, color, rotation| {
        let mut instance = mesh(id, finish, point(local), scale, color);
        instance.rotation = rotation;
        out.push(instance);
    };
    let yaw = base.rotation;
    let axle = quat_axis_angle([s, 0.0, c], FRAC_PI_2);
    let tail = quat_axis_angle([c, 0.0, -s], FRAC_PI_2);
    let chrome = [1.32, 1.31, 1.46, 1.0];
    let shadow = [0.36, 0.27, 0.35, 1.0];
    // Tapered wing over a recessed valance. The struts attach to the
    // body shell and leave daylight below the two overhanging tips.
    part(
        body,
        Finish::Lacquer,
        [0.0, 1.014, -0.788],
        [1.69, 0.173, 0.392],
        UNTINTED,
        yaw,
    );
    part(
        body,
        Finish::Lacquer,
        [0.0, 0.475, -0.958],
        [1.22, 0.534, 0.412],
        [1.14, 0.79, 0.83, 1.0],
        yaw,
    );
    part(
        body,
        Finish::Lacquer,
        [0.0, 0.326, -1.046],
        [1.06, 0.236, 0.295],
        shadow,
        yaw,
    );
    for sx in [-1.0, 1.0] {
        part(
            body,
            Finish::Steel,
            [sx * 0.36, 0.846, -0.748],
            [0.096, 0.295, 0.186],
            shadow,
            yaw,
        );
        part(
            body,
            Finish::Lacquer,
            [sx * 0.817, 1.022, -0.774],
            [0.16, 0.238, 0.465],
            UNTINTED,
            yaw,
        );
        for sz in [-1.0, 1.0] {
            let z = 0.68 * sz;
            let x = if sz < 0.0 { 0.848 } else { 0.806 };
            let size = if sz < 0.0 { 0.396 } else { 0.349 };
            let lip = x + size * 0.46;
            part(
                art.tyre,
                Finish::Rubber,
                [x * sx, 0.366, z],
                [0.732, size, 0.732],
                [1.81, 1.82, 2.14, 1.0],
                axle,
            );
            part(
                MeshId::CYLINDER,
                Finish::Gold,
                [x * sx, 0.366, z],
                [0.435, size * 0.96, 0.435],
                [1.31, 1.12, 0.90, 1.0],
                axle,
            );
            part(
                MeshId::CYLINDER,
                Finish::Bark,
                [(lip + 0.013) * sx, 0.366, z],
                [0.31, 0.028, 0.31],
                [0.61, 0.43, 0.30, 1.0],
                axle,
            );
            if let Some(rim) = art.rim {
                part(
                    rim,
                    Finish::Gold,
                    [(lip + 0.013) * sx, 0.366, z],
                    [0.455, 0.082, 0.455],
                    [1.51, 1.31, 1.04, 1.0],
                    axle,
                );
                part(
                    rim,
                    Finish::Rubber,
                    [(lip + 0.016) * sx, 0.366, z],
                    [0.585, 0.039, 0.585],
                    [2.65, 2.51, 2.66, 1.0],
                    axle,
                );
            }
            part(
                MeshId::CYLINDER,
                Finish::Gold,
                [(lip + 0.035) * sx, 0.366, z],
                [0.119, 0.068, 0.119],
                UNTINTED,
                axle,
            );
            if detail >= 2 {
                for j in 0..5 {
                    let a = p.kart.wheel_roll + j as f32 * TAU / 5.0;
                    let (sn, cs) = a.sin_cos();
                    let rot =
                        evani_render::math::quat_mul(yaw, quat_axis_angle([1.0, 0.0, 0.0], a));
                    part(
                        MeshId::SPHERE,
                        Finish::Gold,
                        [(lip + 0.027) * sx, 0.366 + cs * 0.108, z + sn * 0.108],
                        [0.047, 0.181, 0.061],
                        [1.34, 1.32, 1.08, 1.0],
                        rot,
                    );
                }
            }
        }
        let x = sx * 0.259;
        part(
            MeshId::CYLINDER,
            Finish::Steel,
            [x, 0.414, -1.163],
            [0.31, 0.246, 0.31],
            chrome,
            tail,
        );
        part(
            MeshId::CYLINDER,
            Finish::Rubber,
            [x, 0.414, -1.287],
            [0.25, 0.018, 0.25],
            shadow,
            tail,
        );
        if let Some(rim) = art.rim {
            part(
                rim,
                Finish::Steel,
                [x, 0.414, -1.291],
                [0.326, 0.058, 0.326],
                chrome,
                tail,
            );
        }
        part(
            body,
            Finish::Lacquer,
            [sx * 0.717, 0.657, -0.602],
            [0.375, (318.0 / 1000.0), 0.981],
            [1.14, 0.83, 0.85, 1.0],
            yaw,
        );
        if detail >= 2 {
            part(
                body,
                Finish::Lacquer,
                [sx * 0.666, 0.60, 0.292],
                [0.38, 0.262, 1.13],
                UNTINTED,
                yaw,
            );
            part(
                MeshId::SPHERE,
                Finish::Gold,
                [sx * 0.461, 0.604, -1.073],
                [0.128, 0.094, 0.129],
                UNTINTED,
                yaw,
            );
        }
    }
    if detail >= 3 {
        for j in -2..=2 {
            part(
                body,
                Finish::Rubber,
                [j as f32 * 0.093, 0.655, -1.088],
                [0.058, 0.045, 0.10],
                shadow,
                yaw,
            );
        }
    }
    if p.driving || p.viewpoint == Some(1) {
        fox(out, point([0.0, 0.508, 0.026]), p.kart.yaw, 0.0);
    }
}

#[cfg(feature = "bright-toon-water")]
fn water(out: &mut Vec<MeshInstance>, time: f32, w: &Definition) {
    use art_direction::FOUNTAIN;
    use evani_look_bright_toon::water::{fountain, phase, splash};
    let [fx, fz] = FOUNTAIN;
    let fountain_lip = [fx, 1.38, fz];
    for jet in 0..6 {
        let turn = jet as f32 / 6.0;
        for i in 0..9 {
            let a = fountain(fountain_lip, 1.53, 0.90, turn, i as f32 / 9.0);
            let b = fountain(fountain_lip, 1.53, 0.90, turn, (i + 1) as f32 / 9.0);
            let mut stream = line(a, b, [0.102, 0.097], Finish::Water);
            stream.mesh = MeshId::SPHERE;
            stream.scale[2] *= 1.48;
            stream.color = [0.49, 1.17, 1.32, 0.88];
            out.push(stream);
        }
        let p = fountain(fountain_lip, 1.53, 0.90, turn, phase(time, 1.38, turn));
        out.push(mesh(MeshId::SPHERE, Finish::Plaster, p, [0.13; 3], WHITE));
    }
    for thread in 0..17 {
        let side = thread as f32 / 16.0 - 0.5;
        let t = phase(
            time,
            0.64 + (thread % 3) as f32 * 0.061,
            thread as f32 * 0.49,
        );
        let from = valley::stream(w, side, t);
        let to = valley::stream(w, side, (t + 0.048).min(1.0));
        let mut glint = line(from, to, [0.092, 0.078], Finish::Glow);
        glint.mesh = MeshId::SPHERE;
        glint.color = [0.92, 1.52, 3.54, 1.0];
        glint.position[0] += 0.043;
        glint.position[2] -= 0.046;
        out.push(glint);
        #[cfg(not(feature = "bright-toon-geometry"))]
        for j in 0..12 {
            let from = valley::stream(w, side, j as f32 / 12.0);
            let to = valley::stream(w, side, (j + 1) as f32 / 12.0);
            out.push(line(from, to, [0.211, 0.194], Finish::Water));
        }
    }
    for i in 0..46 {
        let age = phase(time, 1.30 + (i % 3) as f32 * 0.25, i as f32 * 0.273);
        let impact = valley::stream(w, (i % 13) as f32 / 12.0 - 0.5, 1.0);
        let droplet = splash(
            impact,
            0.21 + (i % 4) as f32 * 0.24,
            0.19 + (i % 5) as f32 * 0.12,
            i as f32 * 0.618,
            age,
        );
        let radius = 0.16 + (1.0 - age) * 0.48;
        out.push(mesh(
            MeshId::SPHERE,
            Finish::Plaster,
            droplet,
            [radius * 1.19, radius, radius],
            [1.50, 2.26, 3.67, 1.0],
        ));
    }
    for row in 0..3 {
        let t = phase(time, 0.42, row as f32 * 0.333);
        let p = valley::stream(w, 0.0, 1.0);
        let radius = 0.94 + t * 1.9;
        for i in 0..28 {
            let at = |j| {
                let a = j as f32 * TAU / 28.0;
                [
                    p[0] + radius * a.cos(),
                    -0.561,
                    p[2] + radius * 0.65 * a.sin(),
                ]
            };
            if (i + row) % 6 != 0 {
                let mut foam = line(at(i), at(i + 1), [0.13 - 0.08 * t, 0.05], Finish::Glow);
                foam.color = [0.62, 1.35, 3.13, 1.0];
                out.push(foam);
            }
        }
    }
    for i in 0..24 {
        let z = -17.9 + i as f32 * 0.839;
        let t = phase(time, 0.46, i as f32 * 0.309);
        let x = -11.2 + ((i * 11) % 16) as f32 * 0.52;
        let a = [x, -0.58, z + t * 0.9];
        let b = [x + 0.36 + (i % 3) as f32 * 0.28, -0.58, z + t * 0.9];
        let mut glint = line(a, b, [0.049, 0.045], Finish::Plaster);
        glint.mesh = MeshId::SPHERE;
        glint.color = WHITE;
        out.push(glint);
    }
}

/// Keep baked shade and paving fragments anchored to the island while
/// a traveller crosses render origins. Only changed records are touched.
#[cfg(any(feature = "bright-toon-textures", feature = "bright-toon-layering"))]
fn align_materials(world: &World, render: &RenderWorld) {
    use evani_render::kit_material::KitMaterial;
    let [x, _, z] = evani_kit_bright_toon_isles::frontier::anchor(world, [0.; 3]);
    let mut surface = world.res_mut::<KitMaterial>();
    let [east, north] = world
        .res::<evani_kit_bright_toon_isles::frontier::Region>()
        .pattern_origin();
    if surface.data().len() >= 7 && [surface.data()[5][3], surface.data()[6][3]] != [east, north] {
        let data = surface.data_mut();
        data[5][3] = east;
        data[6][3] = north;
    }
    for (index, u, v) in [(2, 14.75, 24.7), (7, -31., -23.)] {
        let at = [u + x, v + z];
        if surface.data().get(index).is_some_and(|p| p[..2] != at) {
            surface.data_mut()[index][..2].copy_from_slice(&at);
        }
    }
    if let Some(sky) = render
        .meshes
        .iter()
        .find(|p| p.scale[1] > 300. && p.material == Finish::Glow.slot())
        && surface
            .data()
            .get(4)
            .is_some_and(|p| p[..3] != sky.position)
    {
        surface.data_mut()[4][..3].copy_from_slice(&sky.position);
    }
}

fn draw(world: &mut World) {
    let art = world.res::<Art>();
    let p = world.res::<Player>();
    let w = world.res::<Definition>();
    let frozen = world.res::<evani_kit_bright_toon_isles::Preview>().frozen;
    let time = if frozen {
        1.25
    } else {
        world.res::<Time>().render_seconds() as f32
    };
    let mut render = world.res_mut::<RenderWorld>();
    use evani_kit_bright_toon_isles::frontier;
    render.camera = p.chase(world, &w, &world.res::<ScenerySolids>());
    frontier::draw(world, &mut render, &art.environment);
    #[cfg(any(feature = "bright-toon-textures", feature = "bright-toon-layering"))]
    align_materials(world, &render);
    for mark in &p.dynamics.marks {
        let mut skid = line(
            mark.from,
            mark.to,
            [0.085 + mark.strength * 0.10, 0.009],
            Finish::Plaster,
        );
        skid.color = [0.034, 0.027, 0.042, 1.];
        render.meshes.push(skid);
    }
    let body = render.meshes.len();
    #[cfg(feature = "bright-toon-geometry")]
    art.race.draw(&mut render, &p, time);
    #[cfg(not(feature = "bright-toon-geometry"))]
    kart(&mut render.meshes, &p, &art, w.detail.road);
    p.seat_kart(&mut render.meshes[body..]);
    if !p.driving {
        fox(
            &mut render.meshes,
            p.pos,
            p.yaw,
            if p.pos[1]
                > evani_kit_bright_toon_isles::finished_floor(world, Some(&w), p.pos[0], p.pos[2])
                    .unwrap_or(0.0)
                    + 0.17
            {
                (if w.detail.crossing >= 3 { 1.0 } else { 0.76 }) + p.vy.clamp(-1.0, 1.0) * 0.17
            } else {
                0.0
            },
        );
        if let Some(y) =
            evani_kit_bright_toon_isles::finished_floor(world, Some(&w), p.pos[0], p.pos[2])
        {
            render.blob_strength = 1.0;
            render.draw_blob([p.pos[0], y, p.pos[2]], 0.56);
            for dx in [0.23, 0.52, 0.84, 1.16] {
                let x = p.pos[0] + dx;
                let z = p.pos[2] + dx * 0.12;
                if let Some(h) = evani_kit_bright_toon_isles::finished_floor(world, Some(&w), x, z)
                    && (h - y).abs() < 0.45
                    && p.pos[1] < y + 0.28
                {
                    render.draw_blob([x, h, z], 0.44 + dx * 0.07);
                }
            }
        }
    }
    let local = render.meshes.len();
    for (i, &coin) in COINS.iter().enumerate() {
        if p.coins[i] {
            continue;
        }
        let mut marker = mesh(
            MeshId::CYLINDER,
            Finish::Gold,
            [
                coin[0],
                coin[1] + (time * 2.0 + i as f32).sin() * 0.10,
                coin[2],
            ],
            [0.52, 0.12, 0.52],
            UNTINTED,
        );
        let (s, c) = if frozen {
            (0.94, 0.34117445)
        } else {
            (time * 1.44 + i as f32 * 0.3).sin_cos()
        };
        marker.rotation = quat_axis_angle([s, 0.0, c], FRAC_PI_2);
        marker.color = [1.09, 0.61, 0.40, 1.0];
        render.draw_mesh(marker);
        let [x, y, z] = marker.position;
        // The minted centre, bevel and star all share the spinning axis.
        for side in [-1.0, 1.0] {
            let surface = |depth: f32| [x - c * depth * side, y, z + s * depth * side];
            let mut face = marker;
            face.position = surface(0.059);
            face.scale = [0.422, 0.024, 0.422];
            face.color = [1.28, 0.89, 0.68, 1.0];
            render.draw_mesh(face);
            if let Some(rim) = art.rim {
                let mut bead = marker;
                bead.mesh = rim;
                bead.position = surface(0.052);
                bead.scale = [0.528, 0.084, 0.528];
                bead.color = [1.64, 1.49, 1.34, 1.0];
                render.draw_mesh(bead);
            }
            let mut stamp = mesh(
                MeshId::SPHERE,
                Finish::Gold,
                surface(0.075),
                [0.166, 0.316, 0.069],
                [1.78, 1.63, 1.36, 1.0],
            );
            stamp.rotation = quat_axis_angle([0.0, 1.0, 0.0], (-c).atan2(s));
            render.draw_mesh(stamp);
            stamp.scale = [0.295, 0.118, 0.072];
            render.draw_mesh(stamp);
        }
        #[cfg(feature = "bright-toon-effects")]
        {
            let shimmer = (time * 3.2 + i as f32 * 1.10).sin().powi(2);
            let d = 0.135 + shimmer * 0.186;
            let at = [
                x + 0.143 * s - 0.09 * c,
                y + 0.201,
                z + 0.143 * c + 0.09 * s,
            ];
            for scale in [[d, 0.023, 0.024], [0.026, d * 1.24, 0.025]] {
                let mut ray = mesh(
                    MeshId::SPHERE,
                    Finish::Glow,
                    at,
                    scale,
                    [3.0, 3.8, 5.3, 1.0],
                );
                ray.rotation = quat_axis_angle([0.0, 0.0, 1.0], 0.19);
                render.draw_mesh(ray);
            }
        }
    }
    #[cfg(feature = "bright-toon-water")]
    water(&mut render.meshes, time, &w);
    for part in &mut render.meshes[local..] {
        part.position = frontier::anchor(world, part.position);
    }
    #[cfg(feature = "bright-toon-effects")]
    draw_effects(&mut render.meshes, &p, time, &w, world);
}

#[cfg(feature = "bright-toon-effects")]
fn draw_effects(
    out: &mut Vec<MeshInstance>,
    player: &Player,
    time: f32,
    w: &Definition,
    world: &World,
) {
    #[cfg(not(feature = "bright-toon-geometry"))]
    use evani_look_bright_toon::effects::dust;
    use evani_look_bright_toon::effects::glint;
    for (i, [x, z, h, radius]) in [
        [7.77, -16.82, 0.92, 0.24],
        [4.54, -18.04, 0.70, 0.26],
        [5.56, -16.5, 0.19, 0.12],
        [3.23, -15.08, 0.46, 0.17],
        [1.39, -16.95, 0.98, 0.24],
        [-14.28, -4.95, -0.41, 0.44],
        [-12.1, -3.18, -0.49, 0.38],
        [-11.8, -7.42, -0.48, 0.45],
    ]
    .into_iter()
    .enumerate()
    {
        let y = evani_kit_bright_toon_isles::local_height(w, x, z) * w.relief + h;
        let x = w.river.warp(x, z);
        let factor = 0.49 + glint(time * 0.68, i as f32 * 0.29) * 0.63;
        for axis in [[0.119, 1.0, 0.081], [1.0, 0.119, 0.081]] {
            let mut flash = mesh(
                MeshId::SPHERE,
                Finish::Glow,
                [x, y, z],
                axis.map(|v| v * radius * factor),
                [3.0, 4.0, 6.0, 1.0],
            );
            flash.rotation = quat_axis_angle([0.0, 0.0, 1.0], 0.185);
            flash.position = evani_kit_bright_toon_isles::frontier::anchor(world, flash.position);
            out.push(flash);
        }
    }

    #[cfg(feature = "bright-toon-geometry")]
    race::wake(out, player, time);
    #[cfg(not(feature = "bright-toon-geometry"))]
    let speed = player.kart.speed.abs();
    #[cfg(not(feature = "bright-toon-geometry"))]
    if player.driving && speed > 1.2 {
        for i in 0..7 {
            let phase = (time * 1.94 + i as f32 / 7.0).rem_euclid(1.0);
            let puff = dust(
                player.kart.pos,
                player.kart.yaw,
                speed,
                phase,
                (i as f32 * 2.06).sin(),
            );
            out.push(mesh(
                MeshId::SPHERE,
                Finish::Plaster,
                puff.position,
                [puff.size; 3],
                [0.83, 0.94, 1.12, puff.opacity],
            ));
        }
    }
}
