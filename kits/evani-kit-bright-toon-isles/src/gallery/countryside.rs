//! Paths and horizon landmarks on the same terrain used by the controller.
use super::{
    Definition, Interpretation, Mesh, MeshId, MeshLibrary, Parts, R, TAU, beam, block, height, orb,
    place, transform, world_floor,
};
use evani_world_engram::style::arc;

/// Each side of the ribbon follows the surface independently. The voxel
/// version uses level pavers rather than slicing inclined prisms into steps.
fn trail<T: Interpretation>(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    w: &Definition,
    nodes: &[[f32; 2]],
) {
    let mut m = Mesh::default();
    let mut last = None::<[f32; 2]>;
    let mut repeat = 0;
    for i in 0..nodes.len() - 1 {
        let a = nodes[i.saturating_sub(1)];
        let b = nodes[i];
        let c = nodes[i + 1];
        let d = nodes[(i + 2).min(nodes.len() - 1)];
        let at = |t: f32| {
            std::array::from_fn::<_, 2, _>(|k| {
                let (a, b, c, d) = (a[k], b[k], c[k], d[k]);
                b + 0.5
                    * t
                    * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)))
            })
        };
        let steps = ((c[0] - b[0]).hypot(c[1] - b[1]) * 5.6).ceil() as usize;
        for j in 0..=steps {
            if i > 0 && j == 0 {
                continue;
            }
            let t = j as f32 / steps as f32;
            let [x, z] = at(t);
            let u = at(t - 0.01);
            let v = at(t + 0.01);
            let angle = (v[0] - u[0]).atan2(v[1] - u[1]);
            let (s, c) = angle.sin_cos();
            let radius = 0.61 + 0.085 * (z * 0.67).cos();
            if T::BLOCKS {
                if last.is_some_and(|p| (p[0] - x).hypot(p[1] - z) < 0.31) {
                    continue;
                }
                last = Some([x, z]);
                repeat += 1;
                for k in -1..=1 {
                    let offset = k as f32 * 0.40;
                    let z = z - offset * s;
                    let x = w.river.warp(x + offset * c, z);
                    let top = (height(w, x, z) * 4.).round() * 0.25;
                    place(
                        o,
                        MeshId::CUBE,
                        R::Road,
                        [
                            (x * 4.).round() * 0.25,
                            top - 0.125,
                            (z * 4.).round() * 0.25,
                        ],
                        [0.5, 0.375, 0.50],
                        0.88 + (repeat % 4) as f32 * 0.063,
                    );
                }
            } else {
                let b = m.vertices.len() as u32;
                for k in 0..=4 {
                    let offset = (1. - k as f32 * 0.5) * radius;
                    let z = z - offset * s;
                    let x = w.river.warp(x + offset * c, z);
                    let y = height(w, x, z);
                    m.vertices.push([x, y + 0.038, z, 0., 1., 0.]);
                    if b > 0 && k > 0 {
                        let p = b + k;
                        m.indices
                            .extend_from_slice(&[p - 6, p - 5, p - 1, p - 5, p, p - 1]);
                    }
                }
            }
        }
    }
    if !T::BLOCKS
        && let Some(id) = lib.add(m)
    {
        let role = if T::HAZE { R::Road } else { R::Wall };
        place(
            o,
            id,
            role,
            [0.; 3],
            [1.; 3],
            if T::HAZE { 1.5 } else { 0.87 },
        );
    }
}

/// A repeated, supported aqueduct. Every end, including the last, has a pier.
pub(super) fn arcade(
    o: &mut Parts,
    [x, y, z]: [f32; 3],
    bays: usize,
    pitch: f32,
    rise: f32,
    solids: &mut super::ScenerySolids,
) {
    for i in 0..=bays {
        let px = x + pitch * i as f32;
        let width = pitch * 0.136;
        for (role, center, size) in [
            (
                R::Rock,
                [px, (y - 0.42) * 0.5, z],
                [width, y + 0.42, pitch * 0.21],
            ),
            (R::Wall, [px, y, z], [width * 1.35, 0.26, pitch * 0.252]),
        ] {
            block(o, role, center, size);
            solids.add(center, size);
        }
        if i < bays {
            arc(
                o,
                R::Wall,
                [px + pitch * 0.5, y, z],
                pitch * 0.50,
                rise,
                width * 0.68,
                pitch * 0.208,
            );
        }
    }
    let deck = [x + pitch * bays as f32 * 0.5, y + rise + 0.15, z];
    block(
        o,
        R::Wall,
        deck,
        [pitch * (bays as f32 + 0.11), 0.38, pitch * 0.25],
    );
    block(
        o,
        R::Trim,
        [deck[0], deck[1] + 0.202, z],
        [pitch * (bays as f32 + 0.14), 0.093, pitch * 0.26],
    );
}

fn stronghold<T: Interpretation>(
    o: &mut Parts,
    w: &Definition,
    x: f32,
    z: f32,
    solids: &mut super::ScenerySolids,
) {
    let base = height(w, x, z);
    for j in -5..=5 {
        let d = j as f32;
        let l = 6.4 - (0.19 * d * d);
        let y = base + l;
        let xx = x + d * 1.83;
        let base = [xx, y * 0.5 - 0.28, z];
        let size = [2.01, y + 0.53, 7.6 + 0.42 * d.cos()];
        solids.add(base, size);
        place(
            o,
            if T::BLOCKS {
                MeshId::CUBE
            } else {
                MeshId::BEVEL_CUBE
            },
            R::Rock,
            base,
            size,
            0.87 + d.sin() * 0.08,
        );
        block(
            o,
            R::Ground,
            [xx, y - 0.07, z],
            [2.05, 0.53, 7.9 + 0.43 * d.cos()],
        );
    }
    if T::BLOCKS {
        for j in -2..=2 {
            let d = j as f32;
            let xx = x + d * 1.78;
            let h = 3.0 + (d * 3.).cos() + if j == 0 { 2.0 } else { 0.0 };
            let y = base + 5.1;
            block(o, R::Wall, [xx, y + h * 0.5, z], [1.92, h, 2.38]);
            for k in 0..3 {
                let a = k as f32;
                block(
                    o,
                    R::Roof,
                    [xx, y + h + a * 0.39, z],
                    [2.45 - a * 0.69, 0.47, 2.78 - a * 0.82],
                );
            }
            for side in [-0.38, 0.38] {
                block(
                    o,
                    R::Glow,
                    [xx + side, y + h - 0.69, z - 1.21],
                    [0.25, 0.57, 0.12],
                );
            }
        }
    } else {
        let first = o.len();
        T::landmark(o, 1.0);
        transform(&mut o[first..], [x, base + 6.42, z], 0., 1.02);
    }
}

fn verge<T: Interpretation>(o: &mut Parts, w: &Definition, paths: &super::IslesPlan) {
    let mut seed = w.stream("verge");
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for k in 0..(190. * w.density) as usize {
        let x = 0.2 + 9.34 * rnd();
        let z = -18.83 + rnd() * 7.09;
        let small = 0.08 + 0.19 * rnd();
        if (x - 5.9).hypot(z + 16.3) < 0.84
            || (w.generator.is_some() && paths.trail_distance(w.river.unwarp(x, z), z) < 0.89)
            || paths.trails[0].windows(2).any(|s| {
                let t = ((z - s[0][1]) / (s[1][1] - s[0][1])).clamp(0., 1.);
                let [px, pz] = std::array::from_fn(|i| s[0][i] + t * (s[1][i] - s[0][i]));
                (x - px).hypot(z - pz) < 0.89
            })
        {
            continue;
        }
        let Some(y) = world_floor(w, x, z) else {
            continue;
        };
        if T::BLOCKS {
            if k % 4 == 0 {
                let h = (y * 4.).round() * 0.25;
                block(o, R::Leaf, [x, h + 0.09, z], [0.19, 0.24, 0.12]);
                block(o, R::Accent, [x, h + 0.26, z], [0.19; 3]);
            }
            continue;
        }
        let sway = (k as f32 * 2.39).sin();
        for j in [-1., 1.] {
            let mut stem =
                MeshInstance::new(MeshId::LOW_SPHERE, [x, y + small * 0.31, z + j * 0.053]);
            stem.scale = [small * 0.34, small * 1.41, small * 0.18];
            stem.rotation =
                evani_render::math::quat_axis_angle([0., 0., 1.], sway * 0.28 + j * 0.57);
            stem.material = R::Leaf as u32;
            stem.color = [0.89 + 0.37 * sway, 1. + 0.32 * sway, 0.8, 1.];
            o.push(stem);
        }
        if k % 3 == 1 && !T::HAZE {
            let radius = small * 0.29;
            beam(o, R::Leaf, [x, y, z], [x, y + small, z], 0.018, 0.018);
            for i in 0..5 {
                let (s, c) = (TAU * i as f32 / 5.).sin_cos();
                orb(
                    o,
                    if k % 2 == 0 { T::CANOPY } else { R::Mist },
                    [x + s * radius, y + small + c * radius, z],
                    [radius * 1.4, radius * 1.5, radius],
                );
            }
            orb(o, R::Trim, [x, y + small, z - radius * 0.62], [radius; 3]);
        }
    }
    if T::BLOCKS {
        for (x, z) in [
            (7.42, -14.5),
            (6.92, -12.9),
            (5.9, -11.3),
            (2.14, -14.4),
            (1.54, -12.7),
        ] {
            let h = (height(w, x, z) * 4.).round() * 0.25;
            block(o, R::Wood, [x, h + 0.42, z], [0.24, 0.96, 0.26]);
            block(o, R::Trim, [x, h + 0.89, z], [0.31, 0.14, 0.31]);
        }
        let h = height(w, 7.42, -14.5);
        block(o, R::Wood, [7.42, h + 1.07, -14.5], [0.185, 2.35, 0.19]);
        block(o, R::Wood, [7.08, h + 2.17, -14.5], [0.86, 0.18, 0.19]);
        block(o, R::Glow, [6.81, h + 1.79, -14.5], [0.38, 0.51, 0.38]);
        for dy in [1.525, 2.03] {
            block(o, R::Ink, [6.81, h + dy, -14.5], [0.48, 0.102, 0.48]);
        }
    }
}
use evani_render::world::MeshInstance;

/// The island and its outer country use the same tree and home builders.
/// Register one set of local models for the whole stream.
pub(super) fn stream<T: Interpretation + 'static>(
    app: &mut evani_core::App,
    workshop: super::Workshop,
) -> Result<(), String> {
    use crate::frontier::{self, Models};
    use evani_world_engram::building::{Form, House};
    let w = app.world.res::<Definition>();
    let mut lib = app.world.res_mut::<MeshLibrary>();
    let mut models = Models::new(&w.style);
    for i in 0..4 {
        let mut pieces = Vec::new();
        let seed = w.stream("windward-grove").rotate_left(i * 7) % 32531 + i;
        T::tree(&mut pieces, if i == 0 { 0.876 } else { 1. }, seed);
        if T::BLOCKS {
            T::anchor(&mut pieces, [0.; 3], 0., 1.);
        }
        for p in &mut pieces {
            T::finish(p);
        }
        let diameter = if T::BLOCKS {
            0.50
        } else if T::HAZE {
            0.483
        } else {
            0.424
        };
        models.tree(&mut lib, pieces, diameter)?;
    }
    for (form, width) in [
        (Form::Cottage, 5.25),
        (Form::Shop, 6.25),
        (Form::Tower, 3.75),
    ] {
        let home = House {
            id: "roadside".into(),
            form,
            at: [0., 0.],
            width,
        };
        let mut parts = Vec::new();
        let custom = workshop(&mut parts, &mut lib, &w, &home);
        if custom.is_none() {
            super::market::homestead::<T>(&mut parts, &home);
        }
        for p in &mut parts {
            T::finish(p);
        }
        let source = custom.unwrap_or([width, House::DEPTH]);
        let temporary: Vec<_> = if custom.is_some() {
            parts
                .iter()
                .filter(|p| lib.is_live(p.mesh))
                .map(|p| p.mesh)
                .collect()
        } else {
            Vec::new()
        };
        models.home(&mut lib, parts, source, form == Form::Tower)?;
        for id in temporary {
            lib.remove(id);
        }
    }
    let ground = if T::HAZE {
        [0.78, 0.86, 0.92]
    } else {
        [0.91, 0.939, 0.86]
    };
    let gold = if T::BLOCKS {
        [1., 1., 1.]
    } else {
        [1.11, 1.065, 0.97]
    };
    let palette = [
        (R::Ground as u32, ground),
        (R::Ground as u32, [1.128, 1.063, 0.946]),
        (R::Road as u32, [0.91, 0.942, 0.99]),
        (R::Wall as u32, [0.834, 0.718, 0.604]),
        (R::Rock as u32, [1.101, 1.102, 1.044]),
        (R::Rock as u32, [0.804, 0.828, 0.909]),
        (R::Trim as u32, gold),
        (R::Rock as u32, [0.982, 0.959, 0.912]),
        (R::Leaf as u32, [0.943, 1.024, 0.912]),
        (
            if T::HAZE { R::Trim } else { T::CANOPY } as u32,
            [1.077, 0.972, 1.021],
        ),
        (R::Accent as u32, [1.101, 0.987, 0.929]),
    ];
    drop(w);
    drop(lib);
    frontier::install(app, models, palette, T::BLOCKS)
}

pub(super) fn panorama<T: Interpretation>(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    w: &Definition,
    bespoke: bool,
    paths: &super::IslesPlan,
    deck: &mut super::DeckLevel,
    solids: &mut super::ScenerySolids,
) {
    let start = o.len();
    for nodes in &paths.trails {
        if nodes.len() > 1 {
            trail::<T>(o, lib, w, nodes);
        }
    }
    deck.record_pavers(&o[start..]);
    if bespoke {
        return;
    }
    verge::<T>(o, w, paths);
    stronghold::<T>(o, w, -33.45, 47., solids);
    if T::RUINS || T::HAZE {
        arcade(o, [-33.12, 3.83, 39.6], 6, 4.53, 2.27, solids);
    }
    if T::FOUNTAIN {
        for i in 0..6 {
            let x = -35. + i as f32 * 2.33;
            let y = 5.0 + ((i * 3) % 5) as f32 * 0.66;
            block(o, R::Wall, [x, y * 0.5, 41.], [2.52, y, 2.4]);
            place(
                o,
                MeshId::CONE,
                R::Roof,
                [x, y + 0.72, 41.],
                [3.32, 2.62, 3.32],
                0.89,
            );
        }
    }
}
