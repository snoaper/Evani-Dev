use evani_core::{
    App,
    ecs::{Stage, SystemDesc, World},
};
#[cfg(feature = "sculpt")]
use evani_kit_cinematic_isles::HILL;
use evani_kit_cinematic_isles::{self as valley, BEND, Layout, Player, ROAD};
#[cfg(any(feature = "surface", feature = "sculpt"))]
use evani_kit_cinematic_isles::{MILL, YARD};
use evani_look_cinematic_realism::{
    self as art,
    assembly::{self, Coach, install_batch},
    atelier::*,
};
use evani_render::world::RenderWorld;
use std::f32::consts::PI;

struct Scene {
    fixed: Parts,
    car: Coach,
    #[cfg(feature = "sculpt")]
    moving: Moving,
}
#[cfg(feature = "sculpt")]
struct Moving {
    verge: art::overlook::Verge,
    person: art::walker::Walker,
    wheel: Parts,
    spray: Parts,
}

fn place_parts(
    lib: &mut MeshLibrary,
    out: &mut Parts,
    origin: P,
    fill: impl FnOnce(&mut Batch),
) -> Result<(), String> {
    let mut batch = Batch::new();
    fill(&mut batch);
    install_batch(lib, out, batch, origin)
}

pub fn install(app: &mut App) -> Result<(), String> {
    let mut lib = MeshLibrary::default();
    #[cfg(feature = "sculpt")]
    let mut trunks = vec![];
    #[cfg(feature = "sculpt")]
    let mut barriers = vec![];
    let mut fixed = vec![assembly::sky(&mut lib)?];
    let layout = app.world.res::<Layout>();
    let w = &layout.world;
    let seed = w.seed;
    #[cfg(not(feature = "sculpt"))]
    place_parts(&mut lib, &mut fixed, [0.; 3], |b| {
        art::connections::connectors(b, w.stream("trail"), &valley::land)
    })?;
    let points: Vec<[f32; 4]> = layout
        .track
        .samples
        .iter()
        .map(|q| {
            [
                q.pos[0] - BEND[0],
                q.pos[2] - BEND[2],
                q.tangent[0],
                q.tangent[1],
            ]
        })
        .collect();
    #[cfg(feature = "sculpt")]
    let (moving, patch, road) = {
        let land = layout.country.as_ref().ok_or("Missing terrain survey")?;
        let patch = art::connections::install_surveyed(
            &mut lib,
            &mut fixed,
            w.stream("trail"),
            &|x, z| {
                if x <= -48. && z <= 16. {
                    HILL[1] + land.height(x, -z)
                } else {
                    valley::land(x, z)
                }
            },
            &mut trunks,
        )?;
        #[cfg(feature = "surface")]
        art::surface::survey(app, land, &patch)?;
        place_parts(&mut lib, &mut fixed, HILL, |b| {
            art::overlook::build_plan(b, land, &mut trunks)
        })?;
        #[cfg(feature = "physics-simple")]
        let first = fixed.len();
        place_parts(&mut lib, &mut fixed, BEND, |b| {
            art::bend::build_surveyed(
                b,
                w.stream("pass"),
                &points,
                ROAD,
                &mut barriers,
                &valley::land,
            );
            art::bend::inlet(b, land, w.stream("pass"));
        })?;
        #[cfg(feature = "physics-simple")]
        {
            // The alpine watershed rolls under the elevated orchard. Remove
            // buried specimens (all parts in a prototype share one root)
            // before publishing that same geometry to either consumer.
            let mut k = 0;
            fixed.retain(|part| {
                k += 1;
                if k <= first {
                    return true;
                }
                let [x, y, z] = part.position;
                !(z < -90.
                    && x > 35.
                    && (part.scale[0] != part.scale[2] || part.position != BEND)
                    && y + 0.38 < HILL[1] + land.height(x, -z))
            });
        }
        #[cfg(feature = "physics-simple")]
        let road = Some(crate::road::on_road(&lib, &fixed[first..], &mut trunks)?);
        #[cfg(not(feature = "physics-simple"))]
        let road = None;
        place_parts(&mut lib, &mut fixed, MILL, |b| {
            art::mill::build(b, w.stream("gorge"));
            art::mill::tailrace(b, w.stream("gorge"))
        })?;
        place_parts(&mut lib, &mut fixed, YARD, |b| {
            art::village::build(b, w.stream("market"))
        })?;
        let mut wheel = Batch::new();
        art::mill::wheel(&mut wheel, w.stream("mill"));
        let mut spray = Batch::new();
        art::mill::spray(&mut spray, w.stream("foam"));
        let mut verge = art::overlook::Verge::grow(&mut lib, w.stream("groundcover"))?;
        verge.survey(land);
        (
            Moving {
                verge,
                person: art::walker::Walker::new(&mut lib, w.stream("traveller"))?,
                wheel: wheel.install(&mut lib)?,
                spray: spray.install(&mut lib)?,
            },
            patch,
            road,
        )
    };
    #[cfg(not(feature = "sculpt"))]
    place_parts(&mut lib, &mut fixed, BEND, |b| {
        let at = |[x, z, u, v]: [f32; 4], d: f32| [x + d * v, 0., z - d * u];
        for (i, p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            b.quad(
                Mat::Asphalt,
                0x5e5956,
                at(*p, ROAD),
                at(*p, -ROAD),
                at(q, -ROAD),
                at(q, ROAD),
            );
        }
    })?;
    #[cfg(feature = "sculpt")]
    let countryside = {
        let region = valley::range::Region::new(seed);
        art::seam::join(&mut lib, &mut fixed, &|x, z| {
            region.height(f64::from(x), f64::from(z))
        })?;
        // The seam is joined below the painted surface of the connecting road.
        place_parts(&mut lib, &mut fixed, [0.; 3], crate::countryside::link)?;
        crate::countryside::install(app, &mut lib, region)?
    };
    let car = Coach::build(&mut lib, seed)?;
    drop(layout);
    #[cfg(feature = "sculpt")]
    {
        let mut layout = app.world.res_mut::<Layout>();
        layout
            .country
            .as_mut()
            .ok_or("Missing trunk registry")?
            .groves = trunks;
        layout.barriers = barriers;
        layout.district = Some(Box::new(move |x, z| {
            patch.sample(x, z).map(|(y, d)| valley::Contact {
                y,
                surface: if d < 1. {
                    valley::Surface::Gravel
                } else {
                    valley::Surface::Grass
                },
            })
        }));
        layout.road_surface = road;
        layout.submerged = Some(art::bend::submerged_inlet);
        layout.enable_expanse();
        layout.survey();
        // Camera obstruction follows the actual road-side crowns at all yaw
        // angles. Sparse samples fit a 0.5 m grid with one neighbouring cell
        // of safety. Ground plants are excluded using the surveyed elevation.
        let mut occupied = std::collections::BTreeMap::<(i32, i32), f32>::new();
        for part in &fixed {
            if part.material != Mat::Leaf.slot() {
                continue;
            }
            let Some(m) = lib.get(part.mesh) else {
                continue;
            };
            for a in m.vertices.iter().step_by(83) {
                let p = placed(part, [a[0], a[1], a[2]]);
                let [x, y, z] = p;
                if !(29. ..=159.).contains(&x) || !(-71. ..54.).contains(&z) || y < 1.38 {
                    continue;
                }
                let key = ((x * 2.).floor() as i32, (z * 2.).floor() as i32);
                let floor = *occupied
                    .entry(key)
                    .or_insert_with(|| layout.floor(x, z).unwrap_or(0.));
                if y > floor + 1.39 {
                    layout.crown.leaf(p);
                }
            }
        }
    }
    #[cfg(feature = "sculpt")]
    let field = crate::turf::TurfWindow::new(&mut lib, seed)?;
    let mut ctx = app.context("cinematic-isles");
    ctx.resource(lib);
    #[cfg(feature = "sculpt")]
    ctx.resource(countryside);
    #[cfg(feature = "sculpt")]
    ctx.resource(field);
    ctx.resource(Scene {
        fixed,
        car,
        #[cfg(feature = "sculpt")]
        moving,
    });
    ctx.system(SystemDesc::new("valdora.draw", Stage::Frame, draw).order(-50));
    Ok(())
}

#[cfg(feature = "sculpt")]
fn machinery(render: &mut RenderWorld, m: &Moving, t: f32) {
    let pivot = add(MILL, art::mill::WHEEL);
    let angle = -0.286 * t;
    let rot = evani_render::math::quat_axis_angle([0., 0., 1.], angle);
    let (s, c) = angle.sin_cos();
    for &source in &m.wheel {
        let mut part = source;
        let [x, y, z] = part.position;
        part.position = add(pivot, [c * x - s * y, s * x + c * y, z]);
        part.rotation = evani_render::math::quat_mul(rot, part.rotation);
        render.draw_mesh(part);
    }
    for (i, &source) in m.spray.iter().enumerate() {
        let mut part = source;
        let phase = t * 3.2 + i as f32 * 0.68;
        part.position = add(
            add(MILL, [0.054 * phase.sin(), 0.096 * phase.cos(), 0.]),
            part.position,
        );
        render.draw_mesh(part);
    }
}

fn draw(world: &mut World) {
    let p = world.res::<Player>();
    let layout = world.res::<Layout>();
    let scene = world.res::<Scene>();
    let mut r = world.res_mut::<RenderWorld>();
    r.camera = p.camera(&layout);
    let _time = 1.25 + p.travel_clock;
    // The sky stays centred at the eye. The regional geometry is placed
    // relative to the same floating origin as the player and camera.
    let mut sky = scene.fixed[0];
    sky.position = r.camera.eye;
    r.draw_mesh(sky);
    let at_home = p.origin == [0; 2];
    let start = r.meshes.len();
    let [wx, wz] = p.absolute();
    if wx.abs() < 750. && wz.abs() < 825. {
        r.meshes.extend_from_slice(&scene.fixed[1..]);
        if !at_home {
            for m in &mut r.meshes[start..] {
                m.position[0] -= p.origin[0] as f32;
                m.position[2] -= p.origin[1] as f32;
            }
        }
    }
    #[cfg(feature = "sculpt")]
    if let Some(state) = &layout.range {
        crate::countryside::render(world, state, &p, &mut r);
        let window = world.res::<crate::countryside::Window>();
        let lib = world.res::<MeshLibrary>();
        world.res_mut::<crate::turf::TurfWindow>().draw(
            &mut r.meshes,
            &layout,
            state,
            &p,
            &window,
            &lib,
        );
    }

    let ride = p.drive.suspension;
    scene.car.draw_sprung(
        &mut r.meshes,
        p.car.pos,
        p.car.yaw - PI,
        p.travel,
        assembly::Ride {
            steering: ride.steering,
            grade: ride.grade,
            camber: ride.camber,
            roll: ride.roll,
            pitch: ride.pitch,
            tyres: ride.tyres,
        },
    );
    for m in &p.drive.marks {
        assembly::rubber(&mut r.meshes, m.from, m.to, m.strength);
    }
    r.blob_strength = 0.93;
    for z in [-1.12, -0.5, 0.2, 0.95] {
        let (s, c) = p.car.yaw.sin_cos();
        let [x, y, v] = add(p.car.pos, [s * z, ride.grade.tan() * z, c * z]);
        r.draw_blob([x, layout.floor(x, v).unwrap_or(y), v], 1.06);
    }
    #[cfg(feature = "sculpt")]
    {
        if p.show_actor() && (r.camera.eye[0] - p.pos[0]).hypot(r.camera.eye[2] - p.pos[2]) > 0.48 {
            scene.moving.person.draw_motion(
                &mut r.meshes,
                p.pos,
                p.yaw - PI * 0.5,
                p.distance,
                p.speed,
                p.action_phase(),
            );
            if let Some(y) = layout.floor(p.pos[0], p.pos[2]) {
                r.draw_blob_cast([p.pos[0], y, p.pos[2]], 0.39, 1.68);
            }
        }
        if at_home {
            machinery(&mut r, &scene.moving, _time);
        }
        if at_home && let Some(plan) = layout.country.as_ref() {
            let first = r.meshes.len();
            scene
                .moving
                .verge
                .around(&mut r.meshes, plan, HILL, p.location());
            let mut k = 0;
            r.meshes.retain(|part| {
                k += 1;
                if k <= first {
                    return true;
                }
                let [x, _, z] = part.position;
                // The exterior maintains its own grade and matching turf.
                // Keep the original root specimens only on untouched terrain.
                valley::range::district_distance(f64::from(x), f64::from(z)) > 32.
            });
        }
    }
    #[cfg(feature = "surface")]
    {
        use evani_render::kit_material::KitMaterial;
        if at_home {
            art::bounce::draw_bank(
                &mut r,
                MILL,
                &art::bounce::MILL_LIGHTS,
                layout.world.lighting.sun,
            );
        }
        #[cfg(feature = "sculpt")]
        let lamp = add(MILL, art::mill::LANTERN);
        #[cfg(not(feature = "sculpt"))]
        let lamp = add(MILL, [3.76, 1.97, -1.56]);
        let at = |[x, y, z]: P, k: f32| [x + YARD[0], y + YARD[1], z + YARD[2], k];
        let lights = [
            [lamp[0], lamp[1], lamp[2], 1.81],
            at([-2.72, 1.94, -8.06], 1.58),
            at([-4.94, 1.47, -10.04], 3.05),
            at([4.32, 1.29, -6.9], 1.41),
            at([-4.25, 1.14, -8.77], 1.72),
            [0.; 4],
        ];
        let frame = art::surface::Frame {
            eye: r.camera.eye,
            seconds: _time,
            car: p.car.pos,
            yaw: p.car.yaw,
            speed: p.car.speed,
            steering: p.car.steer_vis,
            lights: if at_home { lights } else { [[0.; 4]; 6] },
        };
        {
            let mut mat = world.res_mut::<KitMaterial>();
            frame.write(&mut mat);
            mat.data_mut()[2][2] = p.origin[0] as f32;
            mat.data_mut()[2][3] = p.origin[1] as f32;
        }
        #[cfg(feature = "sculpt")]
        art::river::tick(world, _time, at_home);
        if at_home {
            art::surface::wet_court(&mut world.res_mut::<KitMaterial>(), YARD, 16.);
            art::bounce::draw_bank(
                &mut r,
                YARD,
                &art::bounce::COURT_LIGHTS,
                layout.world.lighting.sun,
            );
        }
        art::shutter::Tracking {
            centre: add(p.car.pos, [0., 0.71, 0.]),
            half_extent: [1.092, 0.704, 2.106],
            yaw: p.car.yaw,
            speed: if p.driving && !p.paused {
                p.car.speed
            } else {
                0.
            },
        }
        .update(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Compare the playable height to actual submitted triangles along the entire
    /// northern lane. A second landform can hide a correct local height field.
    #[cfg(feature = "sculpt")]
    fn verify_route_surfaces(app: &App) {
        let layout = app.world.res::<Layout>();
        let player = app.world.res::<Player>();
        assert!(!layout.barriers.is_empty());
        assert!(layout.permits(&player, 56.15, -9.6), "car access blocked");
        assert!(!layout.permits(&player, 60., -14.), "parked body is solid");
        for &[x, y, u, v] in layout.barriers.iter().step_by(17) {
            assert!(
                !layout.permits(&player, BEND[0] + (x + u) * 0.5, BEND[2] + (y + v) * 0.5),
                "missing contact {x},{y},{u},{v}"
            );
        }
        let plan = layout
            .country
            .as_ref()
            .unwrap_or_else(|| panic!("installed survey"));
        for (x, z) in [(-7.15, -10.96), (-9.8, -9.4), (7.86, -11.6)] {
            assert!(!layout.permits(&player, x, z), "trunk contact {x} {z}");
        }
        let scene = app.world.res::<Scene>();
        let lib = app.world.res::<MeshLibrary>();
        let mut rows: Vec<Vec<[f32; 4]>> = vec![vec![]; 236];
        for pair in plan.route.windows(2) {
            let [x, z] = pair[0];
            let [u, v] = pair[1];
            let n = ((x - u).hypot(z - v) / 0.42).ceil() as i32;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let (x, z) = (x + t * (u - x), z + t * (v - z));
                if z > -22. {
                    continue;
                }
                let h = layout
                    .floor(x, z)
                    .unwrap_or_else(|| panic!("no surface {x} {z}"));
                assert!(
                    !plan.blocked(x, -z),
                    "tree, house or water across path at {x},{z}"
                );
                rows[(-z).floor() as usize].push([x, z, h, f32::NEG_INFINITY]);
            }
        }
        let mut bad = vec![];
        for part in &scene.fixed {
            let slot = part.material;
            if ![
                Mat::Meadow,
                Mat::Rock,
                Mat::Water,
                Mat::Asphalt,
                Mat::Tile,
                Mat::Plaster,
            ]
            .iter()
            .any(|m| m.slot() == slot)
            {
                continue;
            }
            let mesh = lib.get(part.mesh).unwrap_or_else(|| panic!("missing part"));
            let rel = |i: u32| {
                let v = mesh.vertices[i as usize];
                art::atelier::placed(part, [v[0], v[1], v[2]])
            };
            for tri in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(rel);
                let d = -a[2].max(b[2]).max(c[2]);
                let end = -a[2].min(b[2]).min(c[2]);
                if end < 22. || d > 175. {
                    continue;
                }
                let west = a[0].min(b[0]).min(c[0]);
                let east = a[0].max(b[0]).max(c[0]);
                if west > 90. || east < -28. {
                    continue;
                }
                let (u, v) = (sub(b, a), sub(c, a));
                let det = u[0] * v[2] - v[0] * u[2];
                if det.abs() < 1e-8 {
                    continue;
                }
                for row in &mut rows[d.max(0.) as usize..=(end as usize).min(235)] {
                    for q in row {
                        let [x, z, _, _] = *q;
                        if !(west..=east).contains(&x) || !(d..=end).contains(&-z) {
                            continue;
                        }
                        let (x, z) = (x - a[0], z - a[2]);
                        let w = (x * v[2] - z * v[0]) / det;
                        let t = (z * u[0] - x * u[2]) / det;
                        if w >= -0.00001 && t >= -0.00001 && w + t <= 1.00001 {
                            q[3] = q[3].max(a[1] + w * u[1] + t * v[1]);
                        }
                    }
                }
            }
        }
        let count = rows.iter().flatten().count();
        for p in rows.iter().flatten() {
            if (p[2] - p[3]).abs() > 0.115 {
                bad.push(*p);
            }
        }
        println!(
            "TRAIL {count} vertical probes in the actual combined world, {} out of tolerance",
            bad.len()
        );
        assert!(
            count > 400 && bad.is_empty(),
            "walk surface mismatch [x,z,floor,mesh] {:?}",
            bad.iter()
                .step_by((bad.len() / 15).max(1))
                .take(20)
                .collect::<Vec<_>>()
        );
    }

    #[cfg(all(feature = "physics-simple", feature = "sculpt"))]
    fn verify_touring(map: &Layout) {
        use evani_kit_cinematic_isles::vehicle::{Chassis, Controls};
        use evani_kit_cinematic_isles::{Ground, Surface};
        assert!(map.road_surface.is_some());
        // Every station, both lanes, with actual terrain and car footprint.
        let mut contacts = 0;
        for q in &map.track.samples {
            let [u, v] = q.tangent;
            for k in [-1.45f32, 0., 1.45] {
                let [x, _, z] = q.pos;
                let x = x + v * k;
                let z = z - u * k;
                let g = map
                    .contact(x, z)
                    .unwrap_or_else(|| panic!("lane has no ground {x} {z}"));
                assert!(
                    (g.y - 5.).abs() < 0.05 && g.surface == Surface::Asphalt,
                    "lane grade at {x} {z} is {g:?}"
                );
                assert!(
                    map.clear([x, g.y, z], u.atan2(v), [0.998, 2.047]),
                    "blocked lane {x} {z}"
                );
                contacts += 1;
            }
        }
        let mut p = Player::default();
        p.stage(1, false);
        let spec = Chassis::default();
        let gas = Controls {
            steer: 0.,
            throttle: 1.,
            brake: 0.,
            drift: false,
            item: false,
        };
        // Begin at the actual eastern junction, pull off the original
        // centreline and take the exit to the new highway.
        p.car.pos = [128., 5., 0.];
        p.car.yaw = PI * 0.5;
        for _ in 0..192 {
            p.drive.drive(&mut p.car, gas, &spec, map, 1. / 60.);
            assert!(
                !p.drive.impact,
                "east exit {:?} {:?}",
                p.car.pos, p.drive.suspension
            );
        }
        let east = p.car.pos;
        assert!(east[0] > 150. && east[0] < 160., "{east:?}");
        // Try each verge from every second metre of the real road, recording
        // how many free grassy patches can be driven onto and backed out of.
        let mut grass = vec![];
        let mut solid = 0;
        let mut recovered = 0;
        for q in map.track.samples.iter().step_by(4) {
            for sign in [-1., 1.] {
                p.stage(1, false);
                p.car.pos = q.pos;
                let [a, b] = q.tangent;
                p.car.yaw = (sign * b).atan2(-sign * a);
                p.car.speed = 6.2;
                for _ in 0..90 {
                    p.drive.drive(&mut p.car, gas, &spec, map, 1. / 60.);
                    let [x, y, z] = p.car.pos;
                    assert!(
                        map.clear([x, y, z], p.car.yaw, spec.half),
                        "collision overlap at {x} {z}"
                    );
                    if p.drive.impact {
                        solid += 1;
                        break;
                    }
                    if (x - q.pos[0]).hypot(z - q.pos[2]) > 5.33
                        && p.drive.suspension.surface == Surface::Grass
                    {
                        grass.push(p.car.pos);
                        p.drive.park(&mut p.car);
                        let reverse = Controls {
                            throttle: 0.,
                            brake: 1.,
                            ..gas
                        };
                        let origin = p.car.pos;
                        for _ in 0..210 {
                            p.drive.drive(&mut p.car, reverse, &spec, map, 1. / 60.);
                            if p.drive.suspension.surface == Surface::Asphalt {
                                recovered += 1;
                                break;
                            }
                        }
                        if p.drive.suspension.surface != Surface::Asphalt {
                            println!(
                                "GRASS RECOVERY {:?} to {:?} speed {} grade {} hit {}",
                                origin,
                                p.car.pos,
                                p.car.speed,
                                p.drive.suspension.grade,
                                p.drive.impact
                            );
                        }
                        break;
                    }
                }
            }
        }
        println!(
            "TOURING {contacts} lane/footprint checks, east {east:?}, {} grass departures, {recovered} returned to asphalt, {solid} physical stops",
            grass.len()
        );
        assert!(
            solid > 0 && grass.len() >= 60 && recovered == grass.len(),
            "grass {:?}",
            grass.first()
        );
    }

    #[test]
    fn actual_scene_inventory() {
        let mut app = crate::build_app();
        app.run_headless(2, 1000. / 60.);
        let lib = app.world.res::<MeshLibrary>();
        let verts = lib.meshes().iter().map(|m| m.vertices.len()).sum::<usize>();
        let indices = lib.meshes().iter().map(|m| m.indices.len()).sum::<usize>();
        #[cfg(feature = "sculpt")]
        let (vb, ib) = evani_render::mesh::MeshStore::initial_sizes(&lib);
        #[cfg(not(feature = "sculpt"))]
        let (vb, ib) = (
            (verts + 1024).next_power_of_two() * 24,
            (indices + 4096).next_power_of_two() * 4,
        );
        println!(
            "SCENE mesh_slots={} vertices={verts} triangles={} vertex_buffer_bytes={vb} index_buffer_bytes={ib}",
            lib.live_count(),
            indices / 3
        );
        assert!(lib.live_count() >= 4);
        for m in lib.meshes() {
            assert!(m.vertices.iter().flatten().all(|v| v.is_finite()));
            assert!(m.indices.iter().all(|v| (*v as usize) < m.vertices.len()));
        }
        assert!(app.world.try_res::<Scene>().is_some());
        #[cfg(not(feature = "sculpt"))]
        {
            let layout = app.world.res::<Layout>();
            let p = app.world.res::<Player>();
            assert!(layout.country.is_none());
            assert!(!layout.permits(&p, 0., -12.1));
            assert!(layout.floor(0., -56.).is_none());
        }
        #[cfg(feature = "sculpt")]
        verify_route_surfaces(&app);
        #[cfg(all(feature = "physics-simple", feature = "sculpt"))]
        verify_touring(&app.world.res::<Layout>());
    }
}
