// evani-block slot: mountain 18500
// evani-block feature: grain
// The Gothic rain's scene (feature `grain`, Evani.commons column 185, Gothic
// Hand-Drawn): in the mountains scene's slot (its modules).

//! Rain in Gothic Hand-Drawn, built from its blocks (feature `grain`,
//! Evani.commons column 185, round 1, 2026-12-05): the procedural library's
//! rain (`sky-rain`, drawn in art style `WK16` by its pass,
//! `rain_gothic::RainPass`) falling over open country, as the reference
//! shows it from a standing player's eye (1.7 m), tilted down about six
//! degrees through a sixty-degree lens, the horizon on the upper third,
//! under an overcast grey daylight.
//!
//! The rain is the subject; everything it falls on is a linked block in its
//! folded Gothic version (catalog/procedural/blocks.json `needs["sky-rain"]`),
//! never drawn here:
//!
//! * the rolling hills (a merged base): the land, with its own Turf (the
//!   Gothic dark loam and short grass) and its Stony soil scar's rocks;
//! * the meadow (a layer on gentle, low ground): the long grass block's
//!   Gothic meadow laid by evani-grass round the stand;
//! * the dirt road (a scatter): one length of the Gothic rutted road with
//!   its puddles, laid level along the player's view; its puddles are the
//!   water the rain rings ([`rain_gothic::water_sheets`]);
//! * the wildflowers, large boulders, oak and pine trees (scatters): copies
//!   at their links' densities, capped to what the view holds, inside their
//!   slope bands and off the road;
//! * the fences (a part): one run beside the road;
//! * the mountain ranges (a merged base): far off, behind the hills;
//! * the cloud layers, ground mist, distance fog and dynamic sky dome
//!   (parts): placed at the stand with their Gothic recipes.
//!
//! The puddle layer and the moss's growth layer have no engine path yet (a
//! condition layer the renderer lacks): the composition reports them and
//! they are logged, never stood in for.
//!
//! `kit.proc_field.grain_view`: 0 the reference's view, 1 down onto the
//! nearest puddle and its rings, 2 low along the road into the rain.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::compose::{Instance, Options};
use evani_procedural::{Output, ProcScene, Registry, Values, noise};
use evani_procedural_lib::evani_grass::{Grass, Kind};
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::terrain::Hills;
use evani_procedural_lib::{dirt_road_gothic as road, linked, rain_gothic, skydome};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "sky-rain";
const HILLS: &str = "terrain-rolling-hills";
const HILLS_PREFIX: &str = "procedural.terrain.rolling_hills";
const ROAD: &str = "roads-dirt-roads";
const ROAD_PREFIX: &str = "procedural.roads.dirt_roads";
const FLOWERS: &str = "vegetation-wildflowers";
const BOULDERS: &str = "rocks-large-boulders";
const OAK: &str = "trees-oak-trees";
const PINE: &str = "trees-pine-trees";
const FENCE: &str = "architecture-fences";
const RANGES: &str = "terrain-mountain-ranges";
const CLOUDS: &str = "sky-cloud-layers";
const MIST: &str = "sky-ground-mist";
/// The art style every block is drawn in.
const STYLE: &str = "WK16";
/// The reference's frame (1672 x 941) and its camera: sixty degrees across,
/// tilted down six.
const ASPECT: f32 = 1672.0 / 941.0;
const HFOV: f32 = 60.0;
const PITCH: f32 = 6.0;
/// The hills, as the Gothic rolling hills' scene sets them (a walker's
/// scale), a little gentler round a stand in a valley.
const LAND: [(&str, f32); 10] = [
    ("size", 400.0),
    ("height", 40.0),
    ("feature_size", 160.0),
    ("roughness", 0.4),
    ("octaves", 5.0),
    ("resolution", 160.0),
    ("edge", 0.0),
    ("outcrops", 0.0),
    ("horizon", 9000.0),
    ("scars", 0.35),
];
/// The road laid along the view: its length, width (the rutted earth either
/// side of the ruts) and how many puddles (the reference's track holds a
/// string of them).
const ROAD_SET: [(&str, f32); 3] = [("length", 60.0), ("width", 9.0), ("puddles", 2.2)];
/// The road's earth: darker than its block's own grey, mud after rain.
const ROAD_COLOR: [f32; 3] = [0.3, 0.3, 0.32];
/// The distance fog in rain: clear for the first 60 m, the far hills fading
/// into the grey over a kilometre or two.
pub const FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 60.0),
    ("procedural.sky.distance_fog.visibility", 1500.0),
    ("procedural.sky.distance_fog.height", 140.0),
    ("procedural.distance_fog.aloft", 0.04),
];
/// The overcast deck: almost all of the sky, its base about 600 m up.
const CLOUD_SET: [(&str, f32); 1] = [("procedural.sky.cloud_layers.cover", 1.0)];
const CLOUD_SCALE: f32 = 75.0;
/// How many copies of each scattered block the view holds at most (their
/// links' densities over the square give far more than a walker sees).
const MAX_FLOWERS: usize = 70;
const MAX_BOULDERS: usize = 26;
const MAX_OAKS: usize = 6;
const MAX_PINES: usize = 70;

#[derive(Debug, Clone, Copy)]
pub struct GRain {
    view: F32Param,
    pitch: F32Param,
    exposure: F32Param,
    light: F32Param,
    ink: F32Param,
    line: F32Param,
    set: bool,
    wait: u32,
    placed: bool,
    lit_for: [f32; 6],
    again: u32,
    /// The player's eye and heading (degrees from -z towards +x).
    eye: [f32; 3],
    face: f32,
    /// The nearest puddle in view (for view 1).
    puddle: [f32; 3],
    grass: bool,
    grass_wait: u32,
}

/// What was laid, per block (for the tests and the log).
#[derive(Debug, Clone, Default)]
pub struct Laid {
    pub counts: Vec<(&'static str, usize)>,
    pub problems: Vec<String>,
    pub water: usize,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(&format!("kit.proc_field.grain_{name}"), v)
            .range(lo, hi)
            .describe(what)
    };
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the reference's view (the player's eye), 1 down onto the nearest puddle's rings, 2 low along the road into the rain").step(1.0))?;
    let pitch = kit.param_f32(p(
        "pitch",
        PITCH,
        -30.0,
        60.0,
        "How far the player looks down (degrees; 6: the horizon on the upper third)",
    ))?;
    let exposure = kit.param_f32(p("exposure", 1.25, 0.05, 4.0, "The picture's exposure"))?;
    let light = kit.param_f32(p(
        "light",
        1.3,
        0.0,
        6.0,
        "The sun's strength behind the overcast",
    ))?;
    let ink = kit.param_f32(p("ink", 0.7, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(p("line", 1.1, 0.0, 4.0, "The ink outline's width (px)"))?;
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded Gothic recipe.
    let mut pw =
        mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("grain: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg)
            .map_err(|e| PluginError(format!("grain: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(evani_procedural_lib::composition());
    kit.resource(Laid::default());
    kit.resource(GRain {
        view,
        pitch,
        exposure,
        light,
        ink,
        line,
        set: false,
        wait: 0,
        placed: false,
        lit_for: [f32::NAN; 6],
        again: 0,
        eye: [0.0, 20.0, 0.0],
        face: 0.0,
        puddle: [0.0; 3],
        grass: false,
        grass_wait: 0,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees down on heading `yaw` (degrees
/// from -z towards +x), `hfov` degrees across the reference's frame.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, hfov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    let fov_y = 2.0 * ((hfov.to_radians() * 0.5).tan() / ASPECT).atan();
    CameraPose {
        eye,
        target: [
            eye[0] + d[0] * 100.0,
            eye[1] + d[1] * 100.0,
            eye[2] + d[2] * 100.0,
        ],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov_y.to_degrees(),
    }
}

fn land_values(world: &World) -> Option<(Values, u64)> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    r.values(&reg, HILLS)
}

fn slope_deg(l: &Hills, x: f32, z: f32) -> f32 {
    let s = l.steep(x, z).clamp(0.0, 1.0);
    (1.0 - s).clamp(0.0, 1.0).acos().to_degrees()
}

/// The view's frame at the stand: forward and right on the ground plan.
fn frame(face: f32) -> ([f32; 2], [f32; 2]) {
    let (s, c) = face.to_radians().sin_cos();
    ([s, -c], [c, s])
}

/// A plan point `ahead` metres along the view and `side` to its right.
fn at(eye: [f32; 3], face: f32, ahead: f32, side: f32) -> [f32; 2] {
    let (f, r) = frame(face);
    [
        eye[0] + f[0] * ahead + r[0] * side,
        eye[2] + f[1] * ahead + r[1] * side,
    ]
}

/// The player's stand and heading, as a game picks a spawn for a rain scene:
/// level ground for the road's first thirty metres ahead (it lies level),
/// the land ahead opening into a valley with hills rising behind it across
/// the middle distance, the horizon over them.
pub fn find_stand(l: &Hills) -> ([f32; 3], f32) {
    let (mut best, mut out) = (f32::MIN, ([0.0, l.ground(0.0, 0.0), 0.0], 0.0));
    let reach = l.size * 0.25;
    for jz in 0..13 {
        for jx in 0..13 {
            let (x, z) = (
                -reach + 2.0 * reach * jx as f32 / 12.0,
                -reach + 2.0 * reach * jz as f32 / 12.0,
            );
            if slope_deg(l, x, z) > 6.0 {
                continue;
            }
            let g0 = l.ground(x, z);
            for k in 0..24 {
                let yaw = k as f32 * 15.0;
                let eye = [x, g0, z];
                // The road's footprint: how far the land strays from level.
                let mut stray = 0.0f32;
                for a in [4.0f32, 10.0, 16.0, 22.0, 28.0] {
                    for sd in [-4.0f32, 0.0, 4.0] {
                        let p = at(eye, yaw, a, sd);
                        let d = l.ground(p[0], p[1]) - g0;
                        // Land under the road hides it a little; above it
                        // the road sinks into the turf, which is worse.
                        stray = stray.max(if d > 0.0 { d * 1.5 } else { -d });
                    }
                }
                // The hills across the middle distance: rising a few degrees.
                let mut mid = f32::MIN;
                for a in [-20.0f32, 0.0, 20.0] {
                    for d in [90.0f32, 130.0, 170.0] {
                        let p = at(eye, yaw + a, d, 0.0);
                        if l.on_square(p[0], p[1], 10.0) {
                            mid = mid
                                .max(((l.ground(p[0], p[1]) - g0 - 1.7) / d).atan().to_degrees());
                        }
                    }
                }
                if mid == f32::MIN {
                    continue;
                }
                let score = -2.0 * stray - (mid - 4.0).abs();
                if score > best {
                    best = score;
                    out = ([x, g0, z], yaw);
                }
            }
        }
    }
    out
}

/// Where the road lies: its base and its turn, the walker standing on its
/// crown a little in from its near end.
fn road_place(eye_ground: [f32; 3], face: f32) -> ([f32; 3], f32) {
    let length = ROAD_SET[0].1;
    // The road's near end is its +z; its middle is `length / 2 - 0.4` ahead.
    let p = at(eye_ground, face, length * 0.5 - 0.4, 0.0);
    (
        [p[0], eye_ground[1] - road::LIFT * 0.6, p[1]],
        -face.to_radians(),
    )
}

/// Whether a plan point is on the road's earth (with a margin).
fn on_road(eye: [f32; 3], face: f32, x: f32, z: f32, margin: f32) -> bool {
    let (f, r) = frame(face);
    let (dx, dz) = (x - eye[0], z - eye[2]);
    let ahead = dx * f[0] + dz * f[1];
    let side = dx * r[0] + dz * r[1];
    ahead > -1.0 && ahead < ROAD_SET[0].1 && side.abs() < ROAD_SET[1].1 * 0.5 + margin
}

/// The scattered copies in view, as placements (block, position, yaw,
/// scale): each where its link's slope band holds, off the road, seeded.
fn lay(
    l: &Hills,
    eye: [f32; 3],
    face: f32,
    seed: u32,
    counts: [(usize, [f32; 2]); 4],
) -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let mut out = Vec::new();
    let pick = |i: u32, c: u32| noise::hash2(i as i32, c as i32, seed ^ 0x5a17);
    // (block, how many, slope band, nearest and farthest ahead (m), how far
    // either side at its farthest, scale range, how far it sinks)
    let plan: [(&'static str, usize, [f32; 2], [f32; 2], f32, [f32; 2], f32); 4] = [
        (
            FLOWERS,
            counts[0].0,
            counts[0].1,
            [2.5, 26.0],
            24.0,
            [0.8, 1.2],
            0.02,
        ),
        (
            BOULDERS,
            counts[1].0,
            counts[1].1,
            [3.0, 70.0],
            60.0,
            [0.8, 1.2],
            0.25,
        ),
        (
            OAK,
            counts[2].0,
            counts[2].1,
            [30.0, 220.0],
            200.0,
            [0.8, 1.2],
            0.2,
        ),
        (
            PINE,
            counts[3].0,
            counts[3].1,
            [35.0, 170.0],
            130.0,
            [0.8, 1.25],
            0.2,
        ),
    ];
    for (b, (block, n, band, span, wide, scale, sink)) in plan.into_iter().enumerate() {
        let (mut laid, mut tries) = (0usize, 0u32);
        while laid < n && tries < n as u32 * 30 {
            tries += 1;
            let i = tries + b as u32 * 7919;
            // Nearer copies more often (each band of distance about as full
            // on screen); pines in groups on the hills.
            let t = pick(i, 1).powf(1.6);
            let ahead = span[0] + (span[1] - span[0]) * t;
            let side = (pick(i, 2) * 2.0 - 1.0)
                * (3.0 + wide * (ahead - span[0]) / (span[1] - span[0]).max(1.0) + ahead * 0.35);
            let p = at(eye, face, ahead, side);
            if !l.on_square(p[0], p[1], 6.0) || on_road(eye, face, p[0], p[1], 1.2) {
                continue;
            }
            let st = slope_deg(l, p[0], p[1]);
            if st < band[0] || st > band[1] {
                continue;
            }
            // Trees keep out of the open lane the road runs down, so the valley
            // and the hills beyond it stay in view.
            if (block == OAK && side.abs() < 0.3 * ahead + 9.0)
                || (block == PINE && side.abs() < 0.12 * ahead + 6.0)
            {
                continue;
            }
            if block == PINE
                && noise::fbm(p[0] / 60.0, p[1] / 60.0, seed ^ 0x77, 2, 2.0, 0.5) < 0.42
            {
                continue;
            }
            let s = scale[0] + (scale[1] - scale[0]) * pick(i, 3);
            out.push((
                block,
                [p[0], l.ground(p[0], p[1]) - sink * s, p[1]],
                pick(i, 4) * std::f32::consts::TAU,
                s,
            ));
            laid += 1;
        }
    }
    out
}

/// Place the rain and its blocks once every param is set.
fn place(world: &mut World, g: &mut GRain) {
    let mut problems: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    let mut water = Vec::new();
    let mut land_links = None;
    {
        let (Some(r), Some(reg)) = (
            world.try_res::<Registry>(),
            world.try_res::<ParamRegistry>(),
        ) else {
            return;
        };
        let Some((v, seed)) = r.values(&reg, HILLS) else {
            return;
        };
        let l = Hills::new(&v, seed);
        // The rain's own links: its parts and what the build can't draw.
        let opts = Options {
            seed: seed as u32,
            max_instances: 0,
            ..Options::default()
        };
        let a = linked::assemble(&r, &reg, KEY, Output::Module, STYLE, &opts);
        problems.extend(
            a.missing
                .iter()
                .filter(|m| !m.starts_with("scatter LOD"))
                .cloned(),
        );
        for p in &a.parts {
            if *p != FENCE && *p != CLOUDS && *p != MIST {
                placements.push((p, [g.eye[0], g.eye[1], g.eye[2]], 0.0, 1.0));
            }
        }
        // The land's own links (its Stony soil scar's rocks), round the stand.
        if let Some(land_out) = r.generate(&reg, HILLS, STYLE) {
            let la = linked::assemble_near(
                &r,
                &reg,
                HILLS,
                land_out.output,
                STYLE,
                &Options {
                    seed: seed as u32,
                    max_instances: 4000,
                    ..Options::default()
                },
                ([g.eye[0], g.eye[2]], 200.0),
            );
            let rocks: Vec<Instance> = la
                .instances
                .iter()
                .filter(|i| {
                    i.block == "rocks-medium-rocks"
                        && !on_road(g.eye, g.face, i.position[0], i.position[2], 0.8)
                })
                .copied()
                .collect();
            for i in &rocks {
                placements.push((
                    i.block,
                    [
                        i.position[0],
                        l.ground(i.position[0], i.position[2]) - 0.1,
                        i.position[2],
                    ],
                    i.yaw,
                    i.scale,
                ));
            }
            counts.push(("rocks-medium-rocks", rocks.len()));
            land_links = Some(la);
        }
        // The road, level along the view, and its puddles as the rain's water.
        let (rp, ryaw) = road_place(g.eye, g.face);
        placements.push((ROAD, rp, ryaw, 1.0));
        if let Some(ro) = r.generate(&reg, ROAD, STYLE) {
            water = rain_gothic::water_sheets(&ro.output, rp, ryaw, 1.0);
        }
        // The scattered blocks: their links' densities over the square, as
        // many as the view holds.
        let area = l.size * l.size;
        let link = |b: &str| {
            evani_procedural_lib::blocks_table::GRAPH
                .edges(KEY)
                .iter()
                .find(|e| e.block == b)
                .and_then(|e| e.kind.scatter())
        };
        let take = |b: &str, cap: usize| {
            link(b).map_or((0, [0.0, 30.0]), |s| {
                (((s.density * area).round() as usize).min(cap), s.slope)
            })
        };
        let laid = lay(
            &l,
            g.eye,
            g.face,
            seed as u32,
            [
                take(FLOWERS, MAX_FLOWERS),
                take(BOULDERS, MAX_BOULDERS),
                take(OAK, MAX_OAKS),
                take(PINE, MAX_PINES),
            ],
        );
        for b in [FLOWERS, BOULDERS, OAK, PINE] {
            counts.push((b, laid.iter().filter(|p| p.0 == b).count()));
        }
        placements.extend(laid);
        // The fence: one run on the left of the road, its front to the road.
        let fp = at(g.eye, g.face, 14.0, -7.5);
        placements.push((
            FENCE,
            [fp[0], l.ground(fp[0], fp[1]) - 0.1, fp[1]],
            -g.face.to_radians() + std::f32::consts::FRAC_PI_2,
            1.0,
        ));
        // The mountain ranges: far beyond the hills, under the haze.
        let mp_ = at(g.eye, g.face, 48_000.0, 6_000.0);
        placements.push((RANGES, [mp_[0], -350.0, mp_[1]], 0.0, 1.0));
        drop(reg);
        let mut reg = world.res_mut::<ParamRegistry>();
        // The land's own blocks' recipes first (its turf's short grass), then
        // the rain's (the meadow's long grass over them where both set one).
        if let Some(la) = &land_links {
            problems.extend(linked::apply_recipes(&mut reg, la, STYLE));
        }
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        for (n, x) in FOG.iter().chain(CLOUD_SET.iter()) {
            set(&mut reg, n, ParamValue::F32(*x));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("Gothic rain's blocks: {line}"));
        }
    }
    // The nearest puddle in view.
    if let Some(w) = water.iter().min_by(|a, b| {
        let d = |s: &rain_gothic::Sheet| (s.at[0] - g.eye[0]).hypot(s.at[2] - g.eye[2]);
        d(a).total_cmp(&d(b))
    }) {
        g.puddle = w.at;
    }
    let n_water = water.len();
    world.insert_resource(rain_gothic::RainWater { sheets: water });
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_string();
        s.place(HILLS, [0.0; 3]);
        s.place(KEY, g.eye);
        let k = s.place(CLOUDS, [g.eye[0], 0.0, g.eye[2]]);
        if let Some(p) = s.placements.get_mut(k) {
            p.scale = CLOUD_SCALE;
        }
        s.place(MIST, [g.eye[0], g.eye[1], g.eye[2]]);
        for (f, at, yaw, scale) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
            }
        }
    }
    *world.res_mut::<Laid>() = Laid {
        counts,
        problems,
        water: n_water,
    };
    g.placed = true;
}

/// The grass over the square in 16 tiles: the long grass's meadow within
/// the meadow layer's mask (gentle, low ground) round the stand, the hills'
/// own short Turf grass beyond; none on the road's earth or the worn scars.
fn lay_grass(world: &World, eye: [f32; 3], face: f32) -> bool {
    let Some(gr) = world.try_res::<Grass>() else {
        return false;
    };
    let Some((v, seed)) = land_values(world) else {
        return false;
    };
    let l = Hills::new(&v, seed);
    gr.clear_patches();
    let size = v.f("size");
    let (tiles, tile, n) = (4usize, size / 4.0, 129usize);
    let lo = (0..32)
        .map(|i| l.ground(-size * 0.5 + size * i as f32 / 31.0, 0.0))
        .fold(f32::MAX, f32::min);
    let hi = (0..32)
        .map(|i| l.ground(-size * 0.5 + size * i as f32 / 31.0, 0.0))
        .fold(f32::MIN, f32::max);
    for j in 0..tiles {
        for i in 0..tiles {
            let min = [-size * 0.5 + i as f32 * tile, -size * 0.5 + j as f32 * tile];
            let max = [min[0] + tile, min[1] + tile];
            let mut h = Vec::with_capacity(n * n);
            for jj in 0..n {
                for ii in 0..n {
                    let x = min[0] + tile * ii as f32 / (n - 1) as f32;
                    let z = min[1] + tile * jj as f32 / (n - 1) as f32;
                    let g = l.ground(x, z);
                    let bare = l.scar_at(x, z) || on_road(eye, face, x, z, -0.6);
                    h.push(if bare { g - 3.0 } else { g + 0.02 });
                }
            }
            let mid = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
            let low = (l.ground(mid[0], mid[1]) - lo) / (hi - lo).max(1.0) < 0.5;
            let near = (mid[0] - eye[0]).hypot(mid[1] - eye[2]) < tile * 1.2;
            let mut patch =
                evani_procedural_lib::evani_grass::Patch::new(Kind::Lawn, min, max).feather(0.02);
            if near || (low && slope_deg(&l, mid[0], mid[1]) < 20.0) {
                patch.kind = Kind::Meadow;
            }
            let _ = gr.add_patch_on(patch, n, &h);
        }
    }
    true
}

/// Overcast grey daylight in Gothic Hand-Drawn: a weak cold light from high
/// up, a broad even blue-grey fill, slate shadows barely there, no glow, ink
/// outlines on every edge the depth shows.
fn overcast(reg: &mut ParamRegistry, face: f32, light: f32, exposure: f32, ink: f32, line: f32) {
    let (e, a) = (62.0f32.to_radians(), (face - 30.0).to_radians());
    set(reg, "aq.enabled", ParamValue::Bool(false));
    set(
        reg,
        "render.light.direction",
        ParamValue::Vec3([e.cos() * a.sin(), e.sin(), -e.cos() * a.cos()]),
    );
    set(
        reg,
        "render.light.color",
        ParamValue::Color([0.86, 0.9, 0.98]),
    );
    set(reg, "render.light.intensity", ParamValue::F32(light));
    set(reg, "render.ambient", ParamValue::Color([0.72, 0.76, 0.84]));
    set(
        reg,
        "render.shadow_tint",
        ParamValue::Color([0.7, 0.75, 0.86]),
    );
    set(reg, "render.shadow_tint_strength", ParamValue::F32(0.35));
    set(reg, "render.sky.studio", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
    set(reg, "sky.follow_light", ParamValue::Bool(true));
    set(reg, "render.ibl.strength", ParamValue::F32(0.55));
    set(reg, "render.ibl.specular", ParamValue::F32(0.0));
    set(reg, "render.saturation", ParamValue::F32(0.25));
    set(reg, "render.exposure", ParamValue::F32(exposure));
    set(reg, "render.ao.strength", ParamValue::F32(0.45));
    set(reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.wrap", ParamValue::F32(0.35));
    set(reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
    set(reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.haze_near", ParamValue::F32(20_000.0));
    set(reg, "look.stylizedpbr.haze_far", ParamValue::F32(120_000.0));
    set(
        reg,
        "render.clear_color",
        ParamValue::Color([0.3, 0.32, 0.36]),
    );
    set(reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
    set(reg, "fx.outline.thickness", ParamValue::F32(line));
    set(reg, "fx.outline.strength", ParamValue::F32(ink));
    set(reg, "fx.outline.crease", ParamValue::F32(0.4));
    set(reg, "fx.outline.depth_sensitivity", ParamValue::F32(2.0));
    set(
        reg,
        "fx.outline.color",
        ParamValue::Color([0.015, 0.018, 0.026]),
    );
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GRain>();
    let (view, pitch, exposure, light, ink, line) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.pitch),
            reg.f32(g.exposure),
            reg.f32(g.light),
            reg.f32(g.ink),
            reg.f32(g.line),
        )
    };
    if !g.set {
        {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            for (n, v) in LAND {
                set(&mut reg, &format!("{HILLS_PREFIX}.{n}"), ParamValue::F32(v));
            }
            for (n, v) in ROAD_SET {
                set(&mut reg, &format!("{ROAD_PREFIX}.{n}"), ParamValue::F32(v));
            }
            set(
                &mut reg,
                &format!("{ROAD_PREFIX}.color"),
                ParamValue::Color(ROAD_COLOR),
            );
        }
        let Some((v, seed)) = land_values(world) else {
            return;
        };
        let l = Hills::new(&v, seed);
        let (ground, face) = find_stand(&l);
        g.eye = [
            ground[0],
            ground[1] + road::LIFT * 0.4 + road::HUMP + 1.7,
            ground[2],
        ];
        g.face = face;
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
            s.style = STYLE.to_string();
        }
        g.set = true;
        g.wait = 3;
    }
    let tier = world
        .try_res::<Tiers>()
        .map_or(0.0, |t| t.active_index() as f32);
    let lit = [view, exposure, light, ink, line, tier];
    if lit != g.lit_for {
        g.again = 4;
        g.lit_for = lit;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        overcast(&mut reg, g.face, light, exposure, ink, line);
        set(&mut reg, "sky.open_below", ParamValue::Bool(false));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.1));
        set(&mut reg, "render.camera.far", ParamValue::F32(120_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(220.0));
    }
    if g.wait > 0 {
        g.wait -= 1;
    } else if !g.placed {
        let ground = [
            g.eye[0],
            g.eye[1] - 1.7 - road::HUMP - road::LIFT * 0.4,
            g.eye[2],
        ];
        let mut gg = g;
        gg.eye = ground;
        place(world, &mut gg);
        g.placed = gg.placed;
        g.puddle = gg.puddle;
    }
    if g.placed && !g.grass {
        let ground = [g.eye[0], 0.0, g.eye[2]];
        if lay_grass(world, ground, g.face) {
            g.grass = true;
        } else {
            g.grass_wait += 1;
            g.grass = g.grass_wait > 120;
        }
    }
    *world.res_mut::<GRain>() = g;
    let cam = match view as u32 {
        // Down onto the nearest puddle, its rings.
        1 => {
            let (dx, dz) = (g.puddle[0] - g.eye[0], g.puddle[2] - g.eye[2]);
            let d = dx.hypot(dz).max(0.5);
            let yaw = dx.atan2(-dz).to_degrees();
            let back = (d - 2.2).max(0.0) / d;
            let eye = [g.eye[0] + dx * back, g.eye[1], g.eye[2] + dz * back];
            look(eye, yaw, 38.0, 40.0)
        }
        // Low along the road into the rain.
        2 => look(
            [g.eye[0], g.eye[1] - 1.1, g.eye[2]],
            g.face + 4.0,
            -2.0,
            45.0,
        ),
        _ => look(g.eye, g.face, pitch, HFOV),
    };
    // The sky dome round the camera, as a game keeps its sky.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc
            .placements
            .iter_mut()
            .find(|p| p.feature == "sky-dynamic-sky-dome")
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    let ground = RenderWorld::material(&world.res::<LookData>(), "grass");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Past the hills' own horizon: a plain under the haze.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -2.0, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = [0.06, 0.065, 0.075, 1.0];
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land() -> Hills {
        let mut v = Values::defaults(evani_procedural::ProcAsset::params(
            &evani_procedural_lib::terrain::RollingHills,
        ));
        for (n, x) in LAND {
            v.set(n, evani_procedural::Value::F32(x));
        }
        Hills::new(&v, 1)
    }

    /// The stand is on level ground with the road's footprint near level,
    /// and the copies are laid in view, off the road, inside their bands.
    #[test]
    fn the_rain_scene_is_laid_from_its_blocks() {
        let l = land();
        let (eye, face) = find_stand(&l);
        assert!(l.on_square(eye[0], eye[2], 20.0), "{eye:?}");
        assert!(slope_deg(&l, eye[0], eye[2]) <= 6.0);
        let laid = lay(
            &l,
            eye,
            face,
            1,
            [
                (70, [0.0, 30.0]),
                (26, [0.0, 90.0]),
                (6, [0.0, 30.0]),
                (70, [0.0, 35.0]),
            ],
        );
        let n = |b: &str| laid.iter().filter(|p| p.0 == b).count();
        println!(
            "stand {eye:?} face {face}: flowers {}, boulders {}, oaks {}, pines {}",
            n(FLOWERS),
            n(BOULDERS),
            n(OAK),
            n(PINE)
        );
        assert!(n(FLOWERS) > 30 && n(BOULDERS) > 10 && n(OAK) >= 2 && n(PINE) >= 5);
        assert!(
            laid.iter()
                .all(|p| !on_road(eye, face, p.1[0], p.1[2], 1.0))
        );
        let (rp, ryaw) = road_place(eye, face);
        // The road's near end is just behind the walker.
        let near = [
            rp[0] + (ROAD_SET[0].1 * 0.5) * ryaw.sin(),
            rp[2] + (ROAD_SET[0].1 * 0.5) * ryaw.cos(),
        ];
        assert!(
            (near[0] - eye[0]).hypot(near[1] - eye[2]) < 1.0,
            "{near:?} {eye:?}"
        );
    }
}
