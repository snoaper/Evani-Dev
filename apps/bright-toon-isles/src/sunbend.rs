//! Decorative road surface and guardrails derived from the playable centreline.
use super::{Finish, Mesh, MeshId, MeshInstance, MeshLibrary, WHITE, mesh, quat_axis_angle};
use evani_kit_bright_toon_isles::ScenerySolids;
use evani_kit_kart_racer::track::Track;
use evani_look_bright_toon::geometry::coachwork::loft;
use evani_world_engram::contour::sweep;
use evani_world_engram::style::{guard_runs, road_access, sunbend_outlet};
use std::f32::consts::TAU;

type Point = [f32; 3];
type Tint = [f32; 4];

fn upload(
    library: &mut MeshLibrary,
    out: &mut Vec<MeshInstance>,
    data: Mesh,
    finish: Finish,
    tint: Tint,
) {
    if !data.indices.is_empty()
        && let Some(id) = library.add(data)
    {
        out.push(mesh(id, finish, [0.; 3], [1.; 3], tint));
    }
}

// Use the envelope of neighbouring road sections at a hairpin. A simple
// tangent offset crosses back over itself when the radius falls below the
// verge width. This keeps both paint and rail on the grass side of the turn.
fn boundary(track: &Track, side: f32, offset: f32) -> Vec<Point> {
    let count = track.len();
    let mut raw = Vec::with_capacity(count);
    let radius = track.half_width + offset;
    for (i, p) in track.samples.iter().enumerate() {
        let back = track.point_at(p.s - 3.85, 0.);
        let front = track.point_at(p.s + 3.85, 0.);
        let dx = front[0] - back[0];
        let dz = front[2] - back[2];
        let norm = side / dx.hypot(dz).max(0.001);
        let nx = dz * norm;
        let nz = -dx * norm;
        let mut reach = radius;
        let steps = (radius * 1.65 / track.spacing).ceil() as isize;
        for d in -steps..=steps {
            let other = track.samples[track.wrap_idx(i as isize + d)].pos;
            let x = other[0] - p.pos[0];
            let z = other[2] - p.pos[2];
            let chord = radius * radius - (x * nz - z * nx).powi(2);
            if chord > 0. {
                reach = reach.max(x * nx + z * nz + chord.sqrt());
            }
        }
        raw.push([p.pos[0] + nx * reach, p.pos[1], p.pos[2] + nz * reach]);
    }
    // Subdivision produces a continuous tangent as the rail passes each post.
    for _ in 0..3 {
        let mut refined = Vec::with_capacity(raw.len() * 2);
        for (i, &a) in raw.iter().enumerate() {
            let b = raw[(i + 1) % raw.len()];
            for t in [0.25, 0.75] {
                refined.push(std::array::from_fn(|k| a[k] + t * (b[k] - a[k])));
            }
        }
        raw = refined;
    }
    raw
}

fn band(m: &mut Mesh, path: impl IntoIterator<Item = (Point, Point)>) {
    let start = m.vertices.len() as u32;
    for (a, b) in path {
        let n = m.vertices.len() as u32;
        for [x, y, z] in [a, b] {
            m.vertices.push([x, y, z, 0., 1., 0.]);
        }
        if n > start {
            m.indices.extend([n - 2, n - 1, n, n - 1, n + 1, n]);
        }
    }
}

fn strip(path: &[Point], width: f32, height: f32) -> Mesh {
    let mut data = Mesh::default();
    let n = path.len();
    band(
        &mut data,
        (0..=n).map(|i| {
            let a = path[(i + n - 1) % n];
            let b = path[(i + 1) % n];
            let dx = b[0] - a[0];
            let dz = b[2] - a[2];
            let k = 0.5 * width / dx.hypot(dz).max(0.001);
            let [x, y, z] = path[i % n];
            (
                [x + dz * k, y + height, z - dx * k],
                [x - dz * k, y + height, z + dx * k],
            )
        }),
    );
    data
}

fn noise(i: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e3779b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85ebca6b);
    (h >> 8) as f32 / 16_777_216.
}

fn asphalt(
    library: &mut MeshLibrary,
    out: &mut Vec<MeshInstance>,
    track: &Track,
    solids: &mut ScenerySolids,
) {
    let left = boundary(track, 1., 0.);
    let right = boundary(track, -1., 0.);
    let mut road = Mesh::default();
    band(
        &mut road,
        (0..=left.len()).map(|i| (left[i % left.len()], right[i % right.len()])),
    );
    solids.asphalt(&road.vertices, &road.indices);
    upload(
        library,
        out,
        road,
        Finish::Asphalt,
        [0.677, 0.647, 0.81, 1.],
    );
    for edge in [&left, &right] {
        upload(
            library,
            out,
            strip(edge, 0.229, 0.002),
            Finish::Asphalt,
            [0.422, 0.426, 0.563, 1.],
        );
        upload(
            library,
            out,
            strip(edge, 0.131, 0.005),
            Finish::Plaster,
            [1.26, 1.46, 2.38, 1.],
        );
    }
    // Tangential brush marks and darker, polished tyre lines. All of these
    // are ribbons on the road itself, laid on a closed course in metres.
    let mut marks = Mesh::default();
    let mut lit = Mesh::default();
    let mut worn = Mesh::default();
    let mut scuff = Mesh::default();
    let mut key = Mesh::default();
    let mut flecks = Mesh::default();
    let stroke = |target: &mut Mesh,
                  start: f32,
                  len: f32,
                  lateral: f32,
                  width: f32,
                  lift: f32,
                  swerve: f32| {
        let n = (len * 6.).ceil().max(3.) as usize;
        band(
            target,
            (0..=n).map(|k| {
                let t = k as f32 / n as f32;
                let along = start + len * t;
                let d = lateral + swerve * (t - 0.5);
                let half = width * (0.012 + 1.93 * t * (1. - t));
                let place = |lat| {
                    let mut p = track.point_at(along, lat);
                    p[1] += lift;
                    p
                };
                (place(d + half), place(d - half))
            }),
        );
    };
    for i in 0..(track.length * 29.) as usize {
        let h = |j| noise(7 * i + j);
        let s = h(0) * track.length;
        let d = (h(1) - 0.5) * 5.032;
        let len = 0.131 + 1.86 * h(2).powi(2);
        let w = 0.005 + 0.035 * h(3).powi(2);
        let shift = (h(4) - 0.5) * 0.061;
        match i % 7 {
            0 | 1 => stroke(&mut lit, s, len, d, w, 0.0029, shift),
            2 => stroke(&mut worn, s, len * 1.71, d, w * 1.48, 0.0023, shift),
            _ => stroke(&mut scuff, s, len, d, w, 0.0018, shift),
        }
        if i % 11 == 0 {
            stroke(
                &mut flecks,
                s,
                0.105 + h(5) * 0.462,
                d,
                0.011 + h(6) * 0.018,
                0.0034,
                shift,
            );
        }
    }
    for i in 0..(track.length / 3.8) as usize {
        let s = i as f32 * 3.8;
        stroke(&mut marks, s, 1.843, 0., 0.024, 0.0056, 0.);
        for d in [-1.77, -0.767, 0.715, 1.773] {
            let swing = (s * 0.56).cos() * 0.32;
            stroke(&mut worn, s, 4.76, d + swing, 0.088, 0.0015, -swing);
            stroke(
                &mut scuff,
                s + 0.282,
                4.72,
                d + swing + 0.069,
                0.012,
                0.0021,
                -swing,
            );
            if i % 4 == 0 {
                stroke(
                    &mut key,
                    s + 0.962,
                    2.56,
                    d + swing - 0.033,
                    0.036,
                    0.0037,
                    -swing,
                );
            }
        }
    }
    upload(
        library,
        out,
        worn,
        Finish::Asphalt,
        [0.531, 0.506, 0.671, 1.],
    );
    upload(
        library,
        out,
        scuff,
        Finish::Asphalt,
        [0.462, 0.431, 0.593, 1.],
    );
    upload(
        library,
        out,
        lit,
        Finish::Asphalt,
        [0.896, 0.838, 1.031, 1.],
    );
    upload(
        library,
        out,
        flecks,
        Finish::Asphalt,
        [1.24, 1.187, 1.338, 1.],
    );
    upload(library, out, marks, Finish::Gold, [0.712, 0.816, 1.984, 1.]);
    upload(library, out, key, Finish::Steel, [0.481, 0.444, 0.51, 1.]);
}

fn guard(
    library: &mut MeshLibrary,
    out: &mut Vec<MeshInstance>,
    track: &Track,
    solids: &mut ScenerySolids,
) {
    let post = library
        .add(loft(
            &[
                [-0.081, 0., 0., 0.157, 0.165],
                [0.028, 0., 0., 0.193, 0.196],
                [0.121, 0., 0., 0.19, 0.191],
                [0.493, 0., 0., 0.186, 0.186],
                [0.522, 0., 0., 0.181, 0.179],
                [0.531, 0., 0., 0.174, 0.178],
                [0.542, 0., 0., 0.187, 0.19],
                [0.584, 0., 0., 0.191, 0.193],
                [0.638, 0., 0., 0.179, 0.184],
                [0.687, 0., 0., 0.146, 0.157],
                [0.714, 0., 0., 0.084, 0.097],
                [0.72, 0., 0., 0.037, 0.039],
            ],
            2.91,
            true,
        ))
        .unwrap_or(MeshId::BEVEL_CUBE);
    for side in [-1., 1.] {
        let edge = boundary(track, side, 0.464);
        let path: Vec<_> = edge
            .iter()
            .chain(edge.first())
            .map(|&[x, y, z]| ([x, y + 0.399, z], 0.108))
            .collect();
        let points: Vec<_> = path.iter().map(|p| p.0).collect();
        for run in guard_runs(&points) {
            let beam = &path[run];
            upload(
                library,
                out,
                sweep(beam, 32),
                Finish::Lacquer,
                [1.16, 0.72, 0.79, 1.],
            );
            for pair in beam.windows(2) {
                solids.rail(pair[0].0, pair[1].0, pair[0].1);
            }
        }
        let mut lengths = vec![0.];
        for pair in path.windows(2) {
            let [x, _, z] = pair[0].0;
            let [u, _, v] = pair[1].0;
            lengths.push(lengths[lengths.len() - 1] + (x - u).hypot(z - v));
        }
        let length = lengths[lengths.len() - 1];
        let count = (length / 2.09).round() as usize;
        for i in 0..count {
            let s = i as f32 * length / count as f32;
            let j = lengths
                .partition_point(|&v| v <= s)
                .saturating_sub(1)
                .min(edge.len() - 1);
            let f = (s - lengths[j]) / (lengths[j + 1] - lengths[j]).max(1e-5);
            let [x, y, z] = edge[j];
            let [u, _, v] = edge[(j + 1) % edge.len()];
            let mut item = mesh(
                post,
                Finish::Plaster,
                [x + (u - x) * f, y - 0.049, z + (v - z) * f],
                [1.; 3],
                WHITE,
            );
            if road_access(item.position) {
                continue;
            }
            solids.round(item.position, 0.19, 0.72);
            item.rotation = quat_axis_angle([0., 1., 0.], (u - x).atan2(v - z));
            out.push(item);
        }
        // A rolled turf shoulder closes the seam between the raised road
        // and the level grass. Fine blades vary in height along its crest.
        let mut turf = Mesh::default();
        for (a, b) in [(0.136, 0.379), (0.379, 0.753), (0.753, 1.19)] {
            let inside = boundary(track, side, a);
            let outside = boundary(track, side, b);
            let lift = |[x, y, z]: Point, d: f32| {
                let crown = y + 0.075 - (d - 0.531).powi(2) * 0.432;
                let fade = if sunbend_outlet(x, z, 1.25) {
                    ((z.abs() - 3.8) / 0.95).clamp(0., 1.)
                } else {
                    1.
                };
                [x, -0.04 + (crown + 0.04) * fade, z]
            };
            band(
                &mut turf,
                (0..=edge.len()).map(|i| {
                    let p = lift(inside[i % edge.len()], a);
                    let q = lift(outside[i % edge.len()], b);
                    if side > 0. { (q, p) } else { (p, q) }
                }),
            );
        }
        upload(library, out, turf, Finish::Grass, [1.041, 1.281, 0.513, 1.]);
        let mut blades = Mesh::default();
        for (i, &p) in edge.iter().enumerate() {
            let b = edge[(i + 1) % edge.len()];
            let turn = (b[0] - p[0]).atan2(b[2] - p[2]);
            let (sn, cs) = turn.sin_cos();
            let d = 0.26 * (noise(i * 3) - 0.5);
            let root = [p[0] - cs * side * d, 0.129, p[2] + sn * side * d];
            if sunbend_outlet(root[0], root[2], 0.5) {
                continue;
            }
            for j in 0..4 {
                let (s, c) = (noise(i * 4 + j) * TAU).sin_cos();
                let h = 0.067 + noise(581 * i + 17 * j) * 0.129;
                let id = blades.vertices.len() as u32;
                for [u, y, w] in [[-0.014, 0., 0.], [0.014, 0., 0.], [0., h, 0.094]] {
                    blades.vertices.push([
                        root[0] + u * c + w * s,
                        root[1] + y,
                        root[2] - u * s + w * c,
                        0.6 * s,
                        0.8,
                        0.6 * c,
                    ]);
                }
                blades
                    .indices
                    .extend([id, id + 1, id + 2, id + 2, id + 1, id]);
            }
        }
        upload(library, out, blades, Finish::Grass, [1.49, 1.177, 0.51, 1.]);
    }
}

// Scalloped sandstone buttresses follow the infield rather than cutting
// through the guard. The overhanging turf has a shaded undercut, a round
// leading lip and a nearly flat crown to take the orchard trees.
fn bluffs(library: &mut MeshLibrary, out: &mut Vec<MeshInstance>) {
    let stone = library.add(loft(
        &[
            [-0.18, 0.07, 0.02, 0.69, 0.71],
            [0.07, 0.024, 0.018, 0.941, 0.911],
            [0.153, 0.016, 0.022, 0.972, 0.936],
            [0.324, 0.02, 0.014, 0.947, 0.911],
            [0.409, 0.012, 0.012, 0.919, 0.918],
            [0.449, 0.017, 0.009, 0.899, 0.907],
            [0.474, 0.008, 0.01, 0.93, 0.925],
            [0.58, 0.013, 0., 0.954, 0.931],
            [0.733, -0.01, 0., 0.919, 0.914],
            [0.844, -0.022, -0.019, 0.873, 0.901],
            [0.929, -0.032, -0.021, 0.851, 0.879],
        ],
        3.32,
        true,
    ));
    let cap = library.add(loft(
        &[
            [0.816, -0.022, 0., 0.842, 0.853],
            [0.84, -0.016, 0., 0.931, 0.929],
            [0.864, -0.011, 0., 0.986, 0.982],
            [0.901, -0.008, 0., 1., 0.99],
            [0.945, -0.003, 0., 0.974, 0.967],
            [0.978, 0., 0., 0.893, 0.902],
            [0.994, 0., 0., 0.738, 0.744],
            [1.0, 0., 0., 0.291, 0.311],
        ],
        2.86,
        true,
    ));
    let Some((stone, cap)) = stone.zip(cap) else {
        return;
    };
    for (i, (x, z, w, h, d)) in [
        (30.02, -14.297, 0.612, 1.51, 0.756),
        (30.11, -13.45, 0.912, 1.64, 1.056),
        (30.34, -12.24, 1.356, 1.91, 1.399),
        (30.019, -10.98, 1.373, 1.967, 1.288),
        (30.4, -9.41, 1.706, 2.411, 1.48),
        (31.46, -8.07, 1.826, 2.592, 1.7),
        (29.724, -7.11, 1.415, 2.481, 1.614),
        (31.811, -5.27, 2.569, 2.724, 2.618),
        (29.45, -4.88, 2.053, 2.715, 1.621),
        (30.5, -2.61, 3.52, 3.842, 2.367),
        (27.186, -0.46, 2.255, 3.751, 1.775),
        (30.34, 0.55, 3.251, 3.94, 3.482),
        (32.426, 2.451, 2.18, 3.421, 2.406),
        (28.51, 3.357, 2.339, 3.542, 2.229),
        (18.35, -11.93, 1.64, 1.124, 2.275),
        (17.08, -9.22, 1.468, 1.263, 1.921),
        (24.921, 21.653, 2.323, 3.24, 1.685),
        (28.637, 22.94, 2.937, 4.145, 2.641),
        (32.187, 22.438, 2.413, 4.56, 2.448),
        (36.025, 20.251, 3.186, 4.51, 2.473),
    ]
    .into_iter()
    .enumerate()
    {
        let q = quat_axis_angle([0., 1., 0.], (noise(i + 9) - 0.5) * 0.46);
        for (id, finish, tint) in [
            (
                stone,
                Finish::Soil,
                [
                    0.786 + 0.211 * noise(i),
                    0.66 + 0.118 * noise(i + 15),
                    0.697,
                    1.,
                ],
            ),
            (
                cap,
                Finish::Grass,
                [0.818 + 0.25 * noise(i + 18), 1.136, 0.773, 1.],
            ),
        ] {
            let mut item = mesh(id, finish, [x, -0.078, z], [w, h, d], tint);
            item.rotation = q;
            out.push(item);
        }
    }
}

pub(super) fn build(
    library: &mut MeshLibrary,
    track: &Track,
    solids: &mut ScenerySolids,
) -> Vec<MeshInstance> {
    let mut out = Vec::new();
    asphalt(library, &mut out, track, solids);
    guard(library, &mut out, track, solids);
    bluffs(library, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn east_drive_has_headroom_through_the_first_planted_tiles() {
        use evani_kit_bright_toon_isles::{finished_floor, frontier::Region};
        use evani_world_engram::{Definition, expanse::Expanse};
        for seed in [None, Some(7), Some(42)] {
            let app = crate::build_app_with_seed(seed);
            let world = &app.world;
            let w = world.res::<Definition>();
            let land = Expanse::new(w.seed);
            let solids = world.res::<ScenerySolids>();
            let region = world.res::<Region>();
            for i in 156..=352 {
                let x = i as f32 * 0.25;
                let centre = land.road_center(x as f64) as f32 * ((x - 65.) / 17.).clamp(0., 1.);
                for j in -12..=12 {
                    let z = centre + j as f32 * 0.25;
                    let h = finished_floor(world, Some(&w), x, z).unwrap();
                    for y in [h, h + 0.8] {
                        let at = [x, y, z];
                        assert!(
                            !solids.blocks(at),
                            "Sunbend blocked at {at:?} seed={seed:?}"
                        );
                        assert!(!region.occupied(at, 0.2), "parcel at {at:?} seed={seed:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn sunbend_outlet_removes_only_the_eastern_guard_and_its_turf() {
        let layout = evani_kit_bright_toon_isles::Layout::new().unwrap();
        let mut library = MeshLibrary::default();
        let mut solids = ScenerySolids::default();
        let parts = build(&mut library, &layout.track, &mut solids);
        for mesh in &parts {
            if mesh.position == [0.; 3] {
                for &[x, y, z, ..] in &library.get(mesh.mesh).unwrap().vertices {
                    if (39. ..=52.).contains(&x) && z.abs() <= 3.5 {
                        assert!(y < 0.09375, "exposed verge at {x},{y},{z}");
                    }
                }
            }
        }
        let guard = |x, z| solids.blocks([x, 0.08, z]);
        for i in 156..=208 {
            for j in -14..=14 {
                assert!(!guard(i as f32 * 0.25, j as f32 * 0.25));
            }
        }
        for z in [-5., 5.] {
            assert!((400..=440).any(|x| guard(x as f32 * 0.1, z)));
        }
        assert!((345..=375).any(|x| guard(x as f32 * 0.1, 0.)));
    }

    #[test]
    fn sunbend_offsets_never_cut_across_the_track() {
        let layout = evani_kit_bright_toon_isles::Layout::new().unwrap();
        for side in [-1., 1.] {
            for [x, _, z] in boundary(&layout.track, side, 0.464) {
                for p in &layout.track.samples {
                    assert!((x - p.pos[0]).hypot(z - p.pos[2]) > layout.track.half_width + 0.196);
                }
            }
        }
    }
}
