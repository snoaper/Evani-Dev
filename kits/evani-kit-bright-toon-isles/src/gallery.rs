//! Style-neutral staging for four playable moments. The look supplies the
//! painting, vegetation, resident, vehicle shell and central landmark.
mod countryside;
mod market;
mod surfaces;
use crate::{
    COINS, CROSSING_Z, LEDGES, Layout, Player, Preview, ScenerySolids, terrain_height as height,
    world_floor,
};
use evani_core::{
    App,
    ecs::{Stage, SystemDesc, World},
    time::Time,
};
use evani_render::{
    math::quat_axis_angle,
    mesh::{Mesh, MeshId, MeshLibrary},
    world::{MeshInstance, RenderWorld},
};
use evani_world_engram::seeded::IslesPlan;
use evani_world_engram::{
    Definition,
    bridge::Member,
    style::{District, Interpretation, Role as R, arc, beam, block, orb, place, transform},
};
use std::f32::consts::{FRAC_PI_2, TAU};
pub(super) use surfaces::DeckLevel;

type Parts = Vec<MeshInstance>;
struct StageArt {
    scenery: Parts,
    car: Parts,
    wheels: Vec<Wheel>,
    actor: Parts,
    pose: Parts,
    pickup: Parts,
}

fn terrain<T: Interpretation>(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    w: &Definition,
    bespoke: bool,
    paths: &IslesPlan,
    deck: &mut DeckLevel,
    solids: &mut ScenerySolids,
) {
    for [left, right, near, far] in [
        [-44., crate::POOL_X[0], -36., 52.],
        [crate::POOL_X[0], crate::POOL_X[1], -36., crate::POOL_Z[0]],
        [crate::POOL_X[0], crate::POOL_X[1], crate::POOL_Z[1], 52.],
        [-2., 52., -36., 52.],
        [-12., -2., 2.9, crate::pool_start(w)],
        [-12., -2., crate::CROSSING_POOL_END, 52.],
    ] {
        let mut m = Mesh::default();
        let stride: f32 = if T::BLOCKS { 0.5 } else { 0.55 };
        let nx = ((right - left) / stride).ceil() as u32;
        let nz = ((far - near) / stride).ceil() as u32;
        // A voxel cell is a rectangle, even on a bend. Give each strip a
        // common bank sample for both ends so neighbours share the same X
        // after snapping. A warped diagonal alone can leave a one-cell void.
        let rows = if T::BLOCKS { 2 * nz } else { nz + 1 };
        for row in 0..rows {
            let j = if T::BLOCKS { row.div_ceil(2) } else { row };
            let z = near + (far - near) * j as f32 / nz as f32;
            let bank_z = if T::BLOCKS {
                near + (far - near) * ((row / 2) as f32 + 0.5) / nz as f32
            } else {
                z
            };
            for i in 0..=nx {
                let x = w
                    .river
                    .warp(left + (right - left) * i as f32 / nx as f32, bank_z);
                let dx = height(w, x - 0.1, z) - height(w, x + 0.1, z);
                let dz = height(w, x, z - 0.1) - height(w, x, z + 0.1);
                let len = dx.hypot(dz).hypot(0.2);
                m.vertices
                    .push([x, height(w, x, z), z, dx / len, 0.2 / len, dz / len]);
                if i < nx && j < nz && (!T::BLOCKS || row.is_multiple_of(2)) {
                    let a = row * (nx + 1) + i;
                    let b = a + nx + 1;
                    m.indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
                }
            }
        }
        let m = T::terrain(m);
        deck.record_ground(&m);
        if let Some(id) = lib.add(m) {
            place(o, id, R::Ground, [0.; 3], [1.; 3], 1.0);
        }
    }
    place(
        o,
        MeshId::PLANE,
        R::Water,
        [4., -0.7, 8.],
        [96., 1., 88.],
        1.0,
    );
    // Hide the raw cut through both banks behind actual undercut ledges.
    if w.generator.is_some() {
        for (center, size) in crate::bank_walls(w) {
            block(o, R::Rock, center, size);
        }
    } else {
        for x in [-12.12, -1.88] {
            block(
                o,
                R::Rock,
                [
                    x,
                    -0.41,
                    (crate::CROSSING_POOL_END + crate::pool_start(w)) * 0.5,
                ],
                [0.25, 0.82, crate::CROSSING_POOL_END - crate::pool_start(w)],
            );
        }
        block(
            o,
            R::Rock,
            [-7., -0.18, crate::CROSSING_POOL_END + 0.12],
            [10.1, 1.04, 0.26],
        );
    }
    if T::PAINTED_SKY {
        let mut sky = evani_render::mesh::sphere(48, 24);
        for triangle in sky.indices.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
        if let Some(id) = lib.add(sky) {
            place(o, id, R::Mist, [0.; 3], [560.; 3], 1.);
        }
    }
    countryside::panorama::<T>(o, lib, w, bespoke, paths, deck, solids);
    let plan = w.crossing();
    for [x, y, z] in plan.deck() {
        let len = (plan.end - plan.start) / (f32::from(plan.spec.bays) * 6.);
        block(
            o,
            R::Wood,
            [x, y - 0.08, z],
            [len + 0.01, 0.16, plan.spec.width],
        );
    }
    for m in plan.members() {
        let role = if m.kind == Member::Brace {
            R::Trim
        } else {
            T::BRIDGE_ROLE
        };
        beam(o, role, m.from, m.to, 0.15, 0.16);
    }
    for x in [plan.start, plan.end] {
        block(
            o,
            R::Rock,
            [x, -0.65, 0.0],
            [0.74, 1.52, plan.spec.width + 0.20],
        );
    }
    for [x, landing] in plan.landings(w.river) {
        block(
            o,
            R::Wall,
            [(x + landing) * 0.5, 0.013, 0.0],
            [(x - landing).abs() + 0.16, 0.22, plan.spec.width],
        );
    }
}

fn garden<T: Interpretation>(
    o: &mut Parts,
    w: &Definition,
    paths: &IslesPlan,
    solids: &mut ScenerySolids,
) {
    let mut state = w.stream("orchard");
    let mut sample = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.0
    };
    let count = (w.density * (104.0 + f32::from(w.detail.landscape) * 18.0)) as usize;
    for i in 0..count {
        let x = -42.0 + sample() * 52.0;
        let z = 2.7 + sample() * 56.0;
        let scale = 0.46 + sample() * 0.49;
        if z > 50.
            || crate::frontier::footway(x, z)
            || (w.generator.is_some()
                && ((x >= -31. && z <= 39.) || paths.trail_distance(x, z) < 1.85))
            || (x > 3.2 && z > 20.0 && z < 40.0)
            || ((-14.4..2.0).contains(&x) && (9.5..30.0).contains(&z))
            || ((-9.9..-3.1).contains(&x) && z < 10.1)
            || ((-43.0..-32.0).contains(&x) && (40.0..53.0).contains(&z))
        {
            continue;
        }
        let Some(y) = world_floor(w, x, z) else {
            continue;
        };
        let start = o.len();
        if x < -31. || z > 39. {
            solids.round([x, y - 0.18, z], 0.2 * scale, 2.7 * scale);
        }
        T::tree(o, if w.generator.is_some() { 1. } else { scale }, i as u32);
        T::anchor(&mut o[start..], [x, y, z], sample() * TAU, scale);
    }
    for (i, [x, z, s]) in [
        [8.9, -13.6, 1.81],
        [8.65, -7.83, 0.95],
        [6.76, 3.8, 1.09],
        [-13.3, -4.1, 1.06],
        [11.09, 3.0, 0.80],
        [30.8, -8.7, 1.26],
        [-11.9, 19.7, 1.02],
        [6.05, 30.27, 1.53],
        [18.33, 30.24, 1.27],
    ]
    .into_iter()
    .enumerate()
    {
        // The channel moves beneath these authored accents. Never plant
        // a tree over the new pool or in the west ledge bypass.
        if w.generator.is_some()
            && (world_floor(w, x, z).is_none()
                || ((z - CROSSING_Z).abs() <= LEDGES[0].half_depth
                    && (LEDGES[0].west..=LEDGES[0].east).contains(&x)))
        {
            continue;
        }
        let start = o.len();
        let y = world_floor(w, x, z).unwrap_or(0.);
        if w.generator.is_some() {
            solids.round([x, y - 0.1, z], 0.18 * s, 2.8 * s);
        }
        T::tree(
            o,
            if w.generator.is_some() { s.max(1.) } else { s },
            i as u32,
        );
        T::anchor(&mut o[start..], [x, y, z], 0.0, s);
    }
    if w.detail.landscape >= 1 {
        for i in 0..74 {
            let z = -18.7 + sample() * 8.55;
            let x = if i % 2 == 0 {
                5.9 + sample() * 3.04
            } else {
                0.36 + sample() * 1.89
            };
            if (x - 5.9).hypot(z + 16.3) < 0.89 {
                continue;
            }
            let y = height(w, x, z);
            let scale = 0.06 + 0.19 * sample();
            beam(
                o,
                R::Leaf,
                [x, y, z],
                [x + scale * 0.47, y + scale, z - 0.066],
                0.05,
                0.045,
            );
            if i % 3 == 0 {
                orb(o, R::Accent, [x + 0.039, y + scale, z], [scale * 0.61; 3]);
            }
        }
    }
    if w.detail.landscape >= 2 && !T::RUINS && !T::BLOCKS && !T::HAZE {
        countryside::arcade(o, [-22.7, 3.55, 38.7], 5, 4.18, 2.52, solids);
    }
    if w.detail.landscape >= 3 {
        for (i, [x, z]) in [
            [7.56, -17.24],
            [4.72, -17.81],
            [8.16, -14.5],
            [1.06, -14.4],
            [2.08, -11.9],
        ]
        .into_iter()
        .enumerate()
        {
            let y = height(w, x, z);
            place(
                o,
                MeshId::BEVEL_CUBE,
                R::Rock,
                [x, y + 0.14, z],
                [0.71, 0.64, 0.69],
                0.9 + i as f32 * 0.06,
            );
            for j in 0..3 {
                orb(
                    o,
                    R::Leaf,
                    [x + 0.2 * j as f32, y + 0.21, z - 0.32],
                    [0.31, 0.29, 0.42],
                );
            }
        }
    }
    if T::PAINTED_SKY {
        return;
    }
    for (x, y, z, s) in [
        (-5.3, 14.4, 56.0, 8.2),
        (-31.0, 12.88, 62.0, 5.1),
        (-63.1, 19.9, 73.0, 11.3),
        (15.0, 13.2, 54.0, 5.9),
    ] {
        for j in -2..=2 {
            let f = j as f32;
            place(
                o,
                MeshId::SPHERE,
                R::Mist,
                [x + f * s * 0.47, y - f.abs() * s * 0.09, z + f * 0.4],
                [s * 1.04, s * (0.39 - 0.087 * f.abs()), s * 0.42],
                1.0,
            );
        }
    }
}

fn circuit<T: Interpretation>(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    layout: &Layout,
    w: &Definition,
    solids: &mut ScenerySolids,
) {
    let level = w.detail.road;
    let mut m = Mesh::default();
    let pts = &layout.track.samples;
    let samples: Vec<_> = pts
        .iter()
        .map(|p| [p.pos[0], p.pos[2], p.tangent[0], p.tangent[1]])
        .collect();
    let mut contacts = Vec::new();
    let bespoke = T::verge_with_contacts(o, lib, &samples, &|x, z| height(w, x, z), &mut contacts);
    if bespoke {
        solids.install(contacts);
    }
    for (i, p) in pts.iter().enumerate() {
        let q = &pts[(i + 1) % pts.len()];
        let at = |s: &evani_kit_kart_racer::track::Sample, d: f32, y| {
            [s.pos[0] + s.tangent[1] * d, y, s.pos[2] - s.tangent[0] * d]
        };
        for side in [1.0, -1.0] {
            let [x, y, z] = at(p, layout.track.half_width * side, 0.08);
            m.vertices.push([x, y, z, 0.0, 1.0, 0.0]);
            if bespoke {
                continue;
            }
            let a = at(p, side * 3., 0.48);
            let b = at(q, side * 3., 0.48);
            let access = evani_world_engram::style::road_access;
            if !access(a) && !access(b) {
                beam(
                    o,
                    R::Trim,
                    at(p, side * 2.67, 0.094),
                    at(q, side * 2.67, 0.094),
                    0.073,
                    0.018,
                );
                beam(o, T::BRIDGE_ROLE, a, b, 0.13, 0.15);
                solids.rail(a, b, 0.075);
            }
            if i % 5 == 0 && !access(a) {
                let post = at(p, side * 3., 0.334);
                let size = [0.27, 0.66, 0.27];
                block(o, R::Rock, post, size);
                solids.add(post, size);
            }
            if (level >= 1 || T::FOUNTAIN) && i % 10 == 0 {
                let mut base = at(p, side * 5.38, 0.0);
                if evani_world_engram::style::sunbend_outlet(base[0], base[2], 1.7)
                    || pts
                        .iter()
                        .any(|q| (q.pos[0] - base[0]).hypot(q.pos[2] - base[2]) < 4.2)
                    || (base[0] - 24.12).hypot(base[2] + 22.49) < 4.61
                {
                    continue;
                }
                base[1] = height(w, base[0], base[2]) - 0.039;
                let idx = o.len();
                T::tree(o, 1.0, i as u32);
                T::anchor(&mut o[idx..], base, i as f32, 0.80 + (i % 7) as f32 * 0.055);
            }
            if (level >= 2 || T::FOUNTAIN) && !T::HAZE && i % 14 == 0 && !access(a) {
                let post = at(p, side * 3.24, 1.17);
                let size = [0.092, 2.38, 0.095];
                block(o, R::Wood, post, size);
                solids.add(post, size);
                if T::BLOCKS || T::HAZE {
                    block(o, R::Glow, at(p, side * 3.24, 2.25), [0.29, 0.42, 0.29]);
                    block(o, R::Ink, at(p, side * 3.24, 2.5), [0.39, 0.11, 0.39]);
                } else {
                    block(o, R::Accent, at(p, side * 3.24, 1.87), [0.63, 0.91, 0.071]);
                    block(o, R::Trim, at(p, side * 3.24, 1.48), [0.64, 0.08, 0.086]);
                }
            }
        }
        let a = i as u32 * 2;
        let b = ((i + 1) % pts.len()) as u32 * 2;
        m.indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
    }
    solids.asphalt(&m.vertices, &m.indices);
    if let Some(id) = lib.add(m) {
        place(o, id, R::Road, [0.; 3], [1.; 3], 1.0);
    }
    if T::RUINS && !T::FOUNTAIN {
        countryside::arcade(o, [12.56, 3.22, 4.27], 2, 7.88, 3.59, solids);
    }
}

fn crossing<T: Interpretation>(
    o: &mut Parts,
    level: u8,
    bespoke: bool,
    solids: &mut ScenerySolids,
) {
    for (side, b) in LEDGES.iter().enumerate() {
        let x = (b.west + b.east) * 0.5;
        let w = b.east - b.west;
        let z = CROSSING_Z;
        let y = b.height;
        let cliff = if T::BLOCKS { 1.86 } else { 0.87 };
        let lower = [x, y - 0.16 - cliff * 0.5, z];
        block(
            o,
            R::Rock,
            lower,
            [w - 0.13, cliff, b.half_depth * 2.0 - 0.3],
        );
        block(
            o,
            R::Ground,
            [x, y - 0.11, z],
            [w, 0.22, b.half_depth * 2.0],
        );
        if level >= 1 {
            for i in 0..11 {
                let tx = b.west + (i as f32 + 0.5) * w / 11.0;
                let h = 0.56 + ((i * 3 + side) % 5) as f32 * 0.13;
                block(
                    o,
                    R::Rock,
                    [tx, y - 0.29 - h * 0.5, z + b.half_depth],
                    [w / 11.0, h, 0.39],
                );
                block(
                    o,
                    R::Trim,
                    [tx, y - 0.21, z + b.half_depth + 0.18],
                    [w / 11.0, 0.105, 0.12],
                );
                let end = [tx - 0.097, y - h - 0.49, z + b.half_depth + 0.34];
                beam(
                    o,
                    R::Leaf,
                    [tx, y - 0.053, z + b.half_depth + 0.21],
                    end,
                    0.07,
                    0.067,
                );
                if i % 2 == 1 {
                    orb(o, T::CANOPY, end, [0.31, 0.37, 0.25]);
                }
            }
        }
    }
    if level >= 2 {
        let start = o.len();
        T::tree(o, 1.0, 11);
        let root = [-10.74, 0.61, 18.75];
        T::anchor(&mut o[start..], root, 0.2, 1.38);
        solids.round(root, 0.32, 3.8);
        for i in 0..14 {
            let x = if i < 7 {
                -11.08 + i as f32 * 0.32
            } else {
                -1.94 + (i - 7) as f32 * 0.32
            };
            orb(
                o,
                T::CANOPY,
                [x, 0.79, 19.5 + (i % 3) as f32 * 0.30],
                [0.33, 0.42, 0.42],
            );
        }
    }
    if !T::BLOCKS {
        for b in LEDGES {
            for j in 0..16 {
                let t = j as f32 / 15.;
                let x = b.west + (b.east - b.west) * t;
                let h = 0.49 + (1. - (t - 0.5).abs() * 1.99) * 0.82;
                let z = CROSSING_Z + b.half_depth + 0.13;
                beam(
                    o,
                    R::Rock,
                    [x, 0.42, z],
                    [x + (0.5 - t) * 0.56, 0.21 - h, z],
                    0.44,
                    0.37,
                );
                if j % 3 != 0 {
                    beam(
                        o,
                        R::Leaf,
                        [x, 0.56, z + 0.16],
                        [x + 0.086, -0.43 - (j % 5) as f32 * 0.116, z + 0.19],
                        0.031,
                        0.032,
                    );
                }
            }
        }
    }
    if T::CAVE {
        for i in 0..20 {
            let x = -14.0 + i as f32 * 0.8;
            let h = 1.5 + (i % 5) as f32 * 0.15;
            let roof = 4.37 + 0.15 * h;
            block(o, R::Rock, [x, roof, 16.9], [0.811, h, 2.34]);
            block(o, R::Ground, [x, roof + h * 0.5, 16.9], [0.83, 0.375, 2.43]);
            block(o, R::Leaf, [x, roof + h * 0.5, 17.92], [0.62, 0.53, 0.62]);
            block(
                o,
                R::Ink,
                [x, 4.96 + (i % 3) as f32 * 0.33, 12.1],
                [0.81, h, 1.05],
            );
        }
        block(o, R::Trim, [-2.15, 0.88, 19.11], [0.96, 0.48, 0.61]);
        block(o, R::Wood, [-2.15, 1.16, 19.11], [1.0, 0.18, 0.69]);
        block(o, R::Glow, [-2.15, 1.14, 19.46], [0.21, 0.19, 0.06]);
    }
    if T::RUINS || T::HAZE {
        // The middle arch, rather than a solid pier, frames the launch.
        let y = if T::HAZE { 4.81 } else { 3.94 };
        if T::FOUNTAIN && bespoke {
            countryside::arcade(o, [2.12, 3.54, 8.04], 2, 5.16, 2.14, solids);
        } else {
            countryside::arcade(o, [-16.11, y, 6.17], 3, 7.0, 3.27, solids);
        }
    }
}

fn resident<T: Interpretation>(jump: f32) -> Parts {
    let mut o = vec![];
    if T::CUSTOM_BODY {
        T::dress(&mut o, jump);
        return o;
    }
    for side in [-1., 1.] {
        let hip = [0.107 * side, 0.72, 0.];
        let knee = [
            0.134 * side,
            0.419 + 0.151 * jump,
            0.30 * jump * side + 0.062,
        ];
        let ankle = [
            0.13 * side,
            0.11 + 0.23 * jump,
            0.43 * jump * side - 0.09 * jump,
        ];
        beam(&mut o, R::Ink, hip, knee, 0.149, 0.155);
        beam(&mut o, R::Cloth, knee, ankle, 0.123, 0.122);
        block(
            &mut o,
            R::Wood,
            [ankle[0], ankle[1], ankle[2] + 0.066],
            [0.157, 0.218, 0.254],
        );
        let elbow = [0.29 * side, 0.825 + 0.164 * jump, -0.292 * side * jump];
        let hand = [0.28 * side, 0.645 + jump * 0.42, 0.091 - 0.47 * side * jump];
        beam(
            &mut o,
            R::Cloth,
            [0.19 * side, 1.083, 0.0],
            elbow,
            0.143,
            0.16,
        );
        beam(&mut o, R::Wood, elbow, hand, 0.10, 0.12);
        orb(&mut o, R::Skin, hand, [0.127, 0.153, 0.133]);
        orb(
            &mut o,
            R::Ink,
            [0.091 * side, 1.384, 0.185],
            [0.053, 0.088, 0.042],
        );
    }
    block(&mut o, R::Cloth, [0., 0.933, 0.], [0.415, 0.493, 0.284]);
    block(&mut o, R::Trim, [0., 0.768, 0.], [0.439, 0.087, 0.309]);
    orb(&mut o, R::Skin, [0., 1.372, 0.0], [0.474, 0.488, 0.416]);
    T::dress(&mut o, jump);
    o
}

fn vehicle<T: Interpretation>(level: u8) -> Parts {
    let mut o = vec![];
    block(&mut o, R::Ink, [0., 0.29, 0.], [1.16, 0.23, 1.91]);
    for s in [-1.0, 1.0] {
        for z in [-0.66, 0.67] {
            for (x, r, w, role) in [
                (0.711, 0.634, 0.312, R::Ink),
                (0.869, 0.379, 0.046, R::Trim),
                (0.898, 0.228, 0.036, R::Wood),
            ] {
                place(
                    &mut o,
                    MeshId::CYLINDER,
                    role,
                    [s * x, 0.325, z],
                    [r, w, r],
                    1.,
                );
                if let Some(m) = o.last_mut() {
                    m.rotation = quat_axis_angle([0., 0., 1.], FRAC_PI_2);
                }
            }
        }
        if level >= 3 {
            for z in [-0.84, -0.44] {
                beam(
                    &mut o,
                    R::Trim,
                    [0.24 * s, 0.72, z],
                    [0.898 * s, 0.68, z - 0.189],
                    0.125,
                    0.08,
                );
            }
            block(
                &mut o,
                R::Glow,
                [0.56 * s, 0.538, -1.03],
                [0.24, 0.12, 0.116],
            );
            beam(
                &mut o,
                R::Ink,
                [0.18 * s, 0.22, -0.99],
                [0.37 * s, 0.21, -1.13],
                0.18,
                0.18,
            );
        }
    }
    T::car(&mut o, 1.0);
    o
}

fn waterfall(o: &mut Parts, w: &Definition) {
    for j in 0..7 {
        let z = -9.34 + j as f32 * 1.16;
        let x = w.river.warp(-17.45, z);
        let h = 2.7 + 0.19 * ((j * 5) % 4) as f32;
        block(o, R::Rock, [x - 2.1, h * 0.43, z], [3.92, h * 1.18, 1.21]);
        block(o, R::Ground, [x - 2.1, h, z], [4.12, 0.34, 1.36]);
    }
    for i in 0..11 {
        let z = -7.65 + i as f32 * 0.313;
        let x = w.river.warp(-17.45, z);
        let dx = 0.11 * (i as f32 * 4.82).cos();
        beam(
            o,
            if i % 4 == 0 { R::Mist } else { R::Water },
            [x + dx, 3.38, z],
            [x + dx + 0.87, -0.51, z],
            0.356,
            0.275,
        );
        orb(o, R::Mist, [x + dx + 0.86, -0.46, z], [0.92, 0.81, 0.56]);
    }
}

/// Optional look-specific construction. Return the wall footprint for a
/// complete model, or add regional details to the standard gallery house.
pub type Workshop = fn(
    &mut Vec<MeshInstance>,
    &mut MeshLibrary,
    &Definition,
    &evani_world_engram::building::House,
) -> Option<[f32; 2]>;

pub use crate::frontier::Region;

fn empty_workshop(
    _: &mut Parts,
    _: &mut MeshLibrary,
    _: &Definition,
    _: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    None
}

pub fn install<T: Interpretation + 'static>(app: &mut App) {
    install_with::<T>(app, empty_workshop);
}

pub fn install_with<T: Interpretation + 'static>(app: &mut App, workshop: Workshop) {
    install_island::<T>(app);
    if let Err(message) = countryside::stream::<T>(app, workshop) {
        app.world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
    }
}

fn install_island<T: Interpretation + 'static>(app: &mut App) {
    if app.world.try_res::<MeshLibrary>().is_none() {
        app.context(T::ID).resource(MeshLibrary::default());
    }
    let layout = app.world.res::<Layout>();
    let mut lib = app.world.res_mut::<MeshLibrary>();
    let w = app.world.res::<Definition>();
    let mut scenery = vec![];
    let mut contacts = Vec::new();
    let bespoke = T::landscape_with_contacts(
        &mut scenery,
        &mut lib,
        &w,
        &|x, z| {
            if w.generator.is_some() && world_floor(&w, x, z).is_none() {
                -0.72
            } else {
                height(&w, x, z)
            }
        },
        &mut contacts,
    );
    let paths = app.world.res::<IslesPlan>();
    let mut deck = DeckLevel::new::<T>(&w);
    let mut solids = app.world.res_mut::<ScenerySolids>();
    if bespoke {
        solids.install(contacts);
    }
    terrain::<T>(
        &mut scenery,
        &mut lib,
        &w,
        bespoke,
        &paths,
        &mut deck,
        &mut solids,
    );
    if !bespoke {
        garden::<T>(&mut scenery, &w, &paths, &mut solids);
    }
    // Bespoke landscapes also receive the shared playable groves.
    for tree in &paths.trees {
        let [x, z] = tree.at;
        if let Some(y) = world_floor(&w, x, z) {
            let at = scenery.len();
            T::tree(&mut scenery, 1., tree.seed);
            T::anchor(
                &mut scenery[at..],
                [x, deck.surface(x, z, y), z],
                tree.yaw,
                tree.size,
            );
        }
    }
    waterfall(&mut scenery, &w);
    circuit::<T>(&mut scenery, &mut lib, &layout, &w, &mut solids);

    for district in [
        District::Overlook,
        District::Bend,
        District::Crossing,
        District::Market,
    ] {
        let first = scenery.len();
        // The layout is a gameplay contract. An enabled look can build the
        // entire neighbourhood or add detail on top of the shared terrain.
        let mut contacts = Vec::new();
        let sculpted = T::sculpt_with_contacts(&mut scenery, &mut lib, district, &w, &mut contacts);
        if !sculpted {
            contacts.clear();
            match district {
                District::Market => market::village::<T>(&mut scenery, &w, &mut solids),
                District::Crossing => {
                    crossing::<T>(&mut scenery, w.detail.crossing, bespoke, &mut solids)
                }
                _ => {}
            }
            T::details_with_contacts(&mut scenery, district, &w, &mut contacts);
        }
        solids.install(contacts);
        // Keep the walk envelope tied to the emitted block runs, including
        // seed-dependent wall thickness and openings beneath overhangs.
        if T::CAVE && district == District::Crossing {
            for m in &scenery[first..] {
                if m.mesh == MeshId::CUBE
                    && (m.material == R::Rock as u32 || m.material == R::Wood as u32)
                {
                    solids.add(m.position, m.scale);
                }
            }
        }
        if T::BLOCKS && sculpted && district == District::Market {
            surfaces::market(&mut solids, &lib, &scenery[first..]);
        }
    }
    drop(paths);
    drop(solids);
    let mut car = Vec::new();
    let custom_car = T::sculpt_vehicle(&mut car, &mut lib);
    if !custom_car {
        car = vehicle::<T>(w.detail.road);
    }
    // Record the groups before a look changes primitive type or snaps
    // positions. Each stock wheel consists of tyre, rim and hub.
    let mut wheels = if custom_car {
        (0..car.len())
            .filter_map(|index| {
                T::wheel_axis(index).map(|(pivot, radius)| Wheel {
                    index,
                    pivot,
                    radius,
                })
            })
            .collect()
    } else {
        stock_wheels(&car)
    };
    let mut actor = Vec::new();
    if !T::sculpt_actor(&mut actor, &mut lib, 0.) {
        actor = resident::<T>(0.0);
    }
    let stride = if w.detail.crossing >= 3 { 1.0 } else { 0.51 };
    let mut pose = Vec::new();
    if !T::sculpt_actor(&mut pose, &mut lib, stride) {
        pose = resident::<T>(stride);
    }
    let mut pickup = vec![];
    for side in [1., -1.] {
        place(
            &mut pickup,
            MeshId::CONE,
            R::Trim,
            [0., side * 0.139, 0.],
            [0.34, 0.283, 0.34],
            1.28,
        );
        if side < 0.
            && let Some(m) = pickup.last_mut()
        {
            m.rotation = [1., 0., 0., 0.];
        }
    }
    if w.detail.crossing >= 3 {
        for s in [-1., 1.] {
            beam(
                &mut pickup,
                R::Glow,
                [s * 0.027, 0.23, 0.],
                [s * 0.164, 0.34, 0.],
                0.032,
                0.03,
            );
        }
    }
    for list in [&mut scenery, &mut car, &mut actor, &mut pose, &mut pickup] {
        for m in list {
            T::finish(m);
            if w.detail.harmonize {
                let tint = if m.material == R::Trim as u32 || m.material == R::Glow as u32 {
                    [1.23, 1.15, 1.06]
                } else if m.material == R::Rock as u32 || m.material == R::Wood as u32 {
                    [0.83, 0.81, 0.89]
                } else {
                    [1.035, 1., 1.028]
                };
                for (v, t) in m.color.iter_mut().zip(tint) {
                    *v *= t;
                }
            }
        }
    }
    drop(lib);
    drop(w);
    drop(layout);
    {
        let mut player = app.world.res_mut::<Player>();
        if player.grounded {
            let [x, y, z] = player.pos;
            player.pos[1] = deck.surface(x, z, y);
            player.safe = player.pos;
        }
    }
    let mut game = app.context(T::ID);
    game.resource(deck);
    if !custom_car {
        for group in wheels.as_chunks_mut::<3>().0 {
            let tyre = &car[group[0].index];
            for wheel in group {
                wheel.pivot = tyre.position;
                wheel.radius = tyre.scale[0] * 0.5;
            }
        }
    }
    game.resource(StageArt {
        scenery,
        car,
        wheels,
        actor,
        pose,
        pickup,
    });
    game.system(SystemDesc::new("world_engram.draw", Stage::Frame, draw::<T>).order(-50));
}

fn assemble(o: &mut Parts, src: &Parts, p: [f32; 3], yaw: f32, size: f32) {
    let i = o.len();
    o.extend_from_slice(src);
    transform(&mut o[i..], p, yaw, size);
}

struct Wheel {
    index: usize,
    pivot: [f32; 3],
    radius: f32,
}
fn stock_wheels(car: &[MeshInstance]) -> Vec<Wheel> {
    car.iter()
        .enumerate()
        .filter_map(|(index, wheel)| {
            let [x, _, z] = wheel.position;
            (wheel.mesh == MeshId::CYLINDER && (z == 0.67 || z == -0.66) && x.abs() >= 0.71)
                .then_some(Wheel {
                    index,
                    pivot: wheel.position,
                    radius: 0.317,
                })
        })
        .take(12)
        .collect()
}
fn roll_wheels(car: &mut [MeshInstance], wheels: &[Wheel], travel: f64, steering: f32) {
    for &Wheel {
        index,
        pivot,
        radius,
    } in wheels
    {
        let steer = if pivot[2] > 0. { -steering } else { 0. };
        let roll = (travel / f64::from(radius) % std::f64::consts::TAU) as f32;
        let turn = evani_render::math::quat_mul(
            quat_axis_angle([0., 1., 0.], steer),
            quat_axis_angle([1., 0., 0.], roll),
        );
        crate::drive::rotate_about(&mut car[index], pivot, turn);
    }
}
#[test]
fn wheels_turn_after_voxel_conversion() {
    let mut car = vec![MeshInstance::new(MeshId::CUBE, [0.; 3])];
    for z in [-0.66, 0.67] {
        for x in [0.711, 0.869, 0.898] {
            car.push(MeshInstance::new(MeshId::CYLINDER, [x, 0.325, z]));
        }
    }
    let wheels = stock_wheels(&car);
    assert_eq!(wheels.len(), 6);
    for m in &mut car {
        m.mesh = MeshId::CUBE;
        m.position = m.position.map(|x| (x * 16.).round() / 16.);
    }
    let before = car.clone();
    roll_wheels(&mut car, &wheels, 0., 0.31);
    assert_eq!(car[1].rotation, before[1].rotation);
    assert_ne!(car[4].rotation, before[4].rotation);
    roll_wheels(&mut car, &wheels, 1., 0.);
    assert_ne!(car[1].rotation, before[1].rotation);
    assert_eq!(car[0].rotation, before[0].rotation);
}
fn draw<T: Interpretation>(world: &mut World) {
    let art = world.res::<StageArt>();
    let p = world.res::<Player>();
    let w = world.res::<Definition>();
    let time = if world.res::<Preview>().frozen {
        1.25
    } else {
        world.res::<Time>().render_seconds() as f32
    };
    let mut r = world.res_mut::<RenderWorld>();
    r.camera = p.chase(world, &w, &world.res::<ScenerySolids>());
    crate::frontier::draw(world, &mut r, &art.scenery);
    if let Some(slot) = T::PATTERN_ORIGIN
        && let Some(mut surface) = world.try_res_mut::<evani_render::kit_material::KitMaterial>()
        && surface.has_code()
    {
        let origin = world.res::<crate::frontier::Region>().pattern_origin();
        if surface.data().len() <= slot {
            surface.data_mut().resize(slot + 1, [0.; 4]);
        }
        if surface.data()[slot][..2] != origin {
            surface.data_mut()[slot][..2].copy_from_slice(&origin);
        }
    }
    for mark in &p.dynamics.marks {
        beam(
            &mut r.meshes,
            R::Ink,
            mark.from,
            mark.to,
            0.075 + mark.strength * 0.095,
            0.009,
        );
    }
    let body = r.meshes.len();
    r.meshes.extend_from_slice(&art.car);
    roll_wheels(
        &mut r.meshes[body..],
        &art.wheels,
        p.axle_travel,
        p.dynamics.suspension.steering,
    );
    transform(&mut r.meshes[body..], p.kart.pos, p.kart.yaw, 1.);
    if p.driving && !T::HAZE && !T::FOUNTAIN {
        let at = r.meshes.len();
        assemble(&mut r.meshes, &art.actor, [0., 0.146, 0.083], 0., 0.742);
        transform(&mut r.meshes[at..], p.kart.pos, p.kart.yaw, 1.);
    }
    p.seat_kart(&mut r.meshes[body..]);
    if !p.driving {
        let y = crate::finished_floor(world, Some(&w), p.pos[0], p.pos[2]);
        let jump = p.pos[1] - y.unwrap_or(-0.7) > 0.21;
        if let Some(h) = y {
            r.blob_strength = 0.9;
            r.draw_blob([p.pos[0], h, p.pos[2]], 0.39);
        }
        assemble(
            &mut r.meshes,
            if jump { &art.pose } else { &art.actor },
            p.pos,
            p.yaw,
            1.,
        );
    }
    for (i, [x, y, z]) in COINS.into_iter().enumerate() {
        if p.coins[i] {
            continue;
        }
        let at = [
            w.river.warp(x, z),
            y + 0.087 * (2. * time + i as f32).sin(),
            z,
        ];
        assemble(
            &mut r.meshes,
            &art.pickup,
            crate::frontier::anchor(world, at),
            time + i as f32,
            0.86,
        );
    }
}
