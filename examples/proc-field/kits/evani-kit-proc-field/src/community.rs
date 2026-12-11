//! A community scene (feature `community`; docs/SCENES.md "Community
//! scenes"): the owner's own scene, described in an `evani-scene/1` file and
//! composed by `cargo xtask commons scene compose` into the render app. The
//! app hands the kit the scene's run lines ([`RUN_FORMAT`], written by xtask
//! from the definition) as the [`CommunityScene`] resource before the kit is
//! built; the field then places each block where the scene says (a composite
//! assembled from its own typed links, as a game gets it), sets each block's
//! settings once, and flies a free camera over it: keys and mouse, and on
//! touch a move stick, a look pad and Up/Down buttons. No character, no
//! goals, timer or fail state.
//!
//! A block this build doesn't compile in is never stood in for: it is left
//! out and named in [`CommunityReport::left_out`] (and logged as a warning),
//! so the tab can start it as a community block.

use evani_core::ecs::World;
use evani_core::params::{ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::{Composition, Options};
use evani_procedural::{Path, ProcScene, Registry};

/// The first line of a scene's run lines.
pub const RUN_FORMAT: &str = "evani-scene-run/1";

/// One block of the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneBlock {
    /// Its id inside the scene (the definition's `ref`).
    pub id: String,
    /// The library block (`trees-oak-trees`).
    pub block: String,
    pub at: [f32; 3],
    /// Turn about y (degrees).
    pub turn: f32,
    pub scale: f32,
}

/// A community scene as the kit runs it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommunityScene {
    pub id: String,
    pub blocks: Vec<SceneBlock>,
    /// Block settings: (registered param name, value).
    pub settings: Vec<(String, f32)>,
    /// The start camera (eye, look-at).
    pub camera: Option<([f32; 3], [f32; 3])>,
    /// Whether the field's floor is drawn under the scene: as the scene says
    /// (`ground 0|1`), else on unless a block it places lays a sea over it
    /// ([`ground`]).
    pub ground: Option<bool>,
    /// The library style its blocks are made in (`WK01`..`WK24`; Realism when unset).
    pub style: Option<String>,
    /// Its time of day and sun.
    pub light: Light,
    /// Whether the engine's stats overlay starts shown (the page's
    /// `?overlay=1`; off by default: a scene is for looking at). The
    /// `kit.proc_field.fly_overlay` param switches it at any time.
    pub overlay: bool,
}

/// A scene's time of day: its name and the sun (degrees; the azimuth from
/// +z towards +x, as `render.light.direction`). A scene that names none is
/// lit at noon: a clear daytime look.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub time: String,
    pub elevation: f32,
    pub azimuth: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self { time: "noon".into(), elevation: 55.0, azimuth: 150.0 }
    }
}

impl Light {
    /// A low warm sun (dawn, dusk): the sky's golden-hour recipe lights it
    /// (its grade, warm weak light, dusk ambient and haze). Any other time
    /// is lit by the studio's daylight under the sky's own colours.
    pub fn golden(&self) -> bool {
        matches!(self.time.as_str(), "dawn" | "dusk")
    }

    /// The sun is under the horizon: the moon lights the land.
    pub fn night(&self) -> bool {
        self.elevation < 0.0
    }

    /// The light's direction (towards the light): the sun's, or at night
    /// the moon's, high over the far side of the sky.
    pub fn direction(&self) -> [f32; 3] {
        let (el, az) = if self.night() { (38.0f32, self.azimuth + 180.0) } else { (self.elevation.max(1.0), self.azimuth) };
        let (el, az) = (el.to_radians(), az.to_radians());
        [el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]
    }
}

/// What the scene placed and left out (for the native `evani-scene` line).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommunityReport {
    /// Scene ids placed.
    pub placed: Vec<String>,
    /// Scene ids an engine module draws (the sky dome, the sea, grass),
    /// each handed to its module and drawn there.
    pub module: Vec<String>,
    /// (scene id, block, why) placed blocks an engine module draws that it
    /// draws nothing for (its module isn't installed, or a scene has no
    /// hand-over for it): logged as an error, and `compose --verify` refuses
    /// the scene, so nothing is ever placed silently with nothing to show.
    pub undrawn: Vec<(String, String, String)>,
    /// Whether a handed-over block lays a sea over the ground (the floor is
    /// dropped then unless the scene keeps it).
    pub covered: bool,
    /// (scene id, block, why) left out.
    pub left_out: Vec<(String, String, String)>,
    /// Settings this build has no param for.
    pub unset: Vec<String>,
    /// Grass covers laid by evani-grass on a block's own ground: (scene id, block).
    pub grass: Vec<(String, String)>,
    /// Grass covers that couldn't be laid: (scene id, block, why). Never
    /// stood in for (no flat patch, no painted texture).
    pub no_grass: Vec<(String, String, String)>,
    pub done: bool,
}

fn nums<const N: usize>(parts: &[&str]) -> Option<[f32; N]> {
    let mut out = [0.0; N];
    if parts.len() != N {
        return None;
    }
    for (o, p) in out.iter_mut().zip(parts) {
        *o = p.parse::<f32>().ok().filter(|v| v.is_finite())?;
    }
    Some(out)
}

/// Read a scene's run lines: the format line, then one per line
/// `scene <id>`, `block <id> <block> <x> <y> <z> <turn> <scale>`,
/// `set <param> <value>`, `camera <ex> <ey> <ez> <lx> <ly> <lz>`,
/// `ground 0|1`, `style <WKnn>`, `light <time> <sun elevation> <sun azimuth>`.
/// Blank lines and `#` lines are skipped.
pub fn parse(text: &str) -> Result<CommunityScene, String> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next() != Some(RUN_FORMAT) {
        return Err(format!("the scene's run lines don't start with {RUN_FORMAT}"));
    }
    let mut s = CommunityScene::default();
    for (n, l) in lines.enumerate() {
        let w: Vec<&str> = l.split_whitespace().collect();
        let bad = || format!("line {}: `{l}` is not a scene run line", n + 2);
        match w.first().copied() {
            Some("scene") if w.len() == 2 => s.id = w[1].to_string(),
            Some("block") if w.len() == 8 => {
                let v = nums::<5>(&w[3..8]).ok_or_else(bad)?;
                s.blocks.push(SceneBlock { id: w[1].to_string(), block: w[2].to_string(), at: [v[0], v[1], v[2]], turn: v[3], scale: v[4] });
            }
            Some("set") if w.len() == 3 => s.settings.push((w[1].to_string(), nums::<1>(&w[2..3]).ok_or_else(bad)?[0])),
            Some("camera") if w.len() == 7 => {
                let v = nums::<6>(&w[1..7]).ok_or_else(bad)?;
                s.camera = Some(([v[0], v[1], v[2]], [v[3], v[4], v[5]]));
            }
            Some("ground") if w.len() == 2 => s.ground = Some(w[1] != "0"),
            Some("style") if w.len() == 2 && evani_procedural::style::is_style(w[1]) => s.style = Some(w[1].to_string()),
            Some("light") if w.len() == 4 => {
                let v = nums::<2>(&w[2..4]).ok_or_else(bad)?;
                s.light = Light { time: w[1].to_string(), elevation: v[0].clamp(-90.0, 90.0), azimuth: v[1] };
            }
            _ => return Err(bad()),
        }
    }
    Ok(s)
}

/// The distance fog in a community scene (when its build has the fog): it
/// starts 60 m out, sees 1.2 km, and keeps only a light haze aloft so the
/// sky stays the dome's (flat.rs `FOG` chose the aloft share by pictures).
pub const SCENE_FOG: [(&str, f32); 3] = [("procedural.sky.distance_fog.start", 60.0), ("procedural.sky.distance_fog.visibility", 1200.0), ("procedural.distance_fog.aloft", 0.08)];

/// The scene's light, when a community scene runs.
pub fn light(world: &World) -> Option<Light> {
    world.try_res::<CommunityScene>().map(|s| s.light.clone())
}

/// The field's sun for the scene's time of day (`(yaw, pitch)` degrees, as
/// the field's `sun_free` sun): the sun's, or at night the moon's.
pub fn sun(world: &World) -> Option<(f32, f32)> {
    light(world).map(|l| {
        let d = l.direction();
        (d[0].atan2(d[2]).to_degrees(), d[1].clamp(-1.0, 1.0).asin().to_degrees())
    })
}

/// The land beyond the scene's own ground (the field's floor) by day and by
/// night; at dawn and dusk the golden-hour recipe's own dark fields.
pub const DAY_LAND: [f32; 4] = [0.21, 0.24, 0.13, 1.0];
pub const NIGHT_LAND: [f32; 4] = [0.035, 0.04, 0.05, 1.0];

/// What a night scene sets over the studio's daylight: the moon's cold weak
/// light, a dark blue ambient and haze.
pub const NIGHT: [(&str, ParamValue); 4] = [
    ("render.light.color", ParamValue::Color([0.55, 0.65, 1.0])),
    ("render.light.intensity", ParamValue::F32(0.35)),
    ("render.ambient", ParamValue::Color([0.05, 0.06, 0.1])),
    ("render.clear_color", ParamValue::Color([0.01, 0.013, 0.03])),
];

/// The sky's params for the scene's time of day, set after the sky's own
/// recipe (which lights only a golden-hour scene): by day the moon is put
/// away; at night the dome's sun sinks under the horizon, the moon stands
/// where the light comes from and [`NIGHT`] dims the land.
pub fn time_params(l: &Light) -> Vec<(&'static str, ParamValue)> {
    let mut out = Vec::new();
    if l.night() {
        let d = l.direction();
        let (mel, maz) = (d[1].clamp(-1.0, 1.0).asin().to_degrees(), d[0].atan2(d[2]).to_degrees());
        out.extend([
            ("sky.follow_light", ParamValue::Bool(false)),
            ("sky.sun_elevation", ParamValue::F32(l.elevation)),
            ("sky.sun_azimuth", ParamValue::F32(l.azimuth)),
            ("sky.moon", ParamValue::Bool(true)),
            ("sky.moon_elevation", ParamValue::F32(mel)),
            ("sky.moon_azimuth", ParamValue::F32(maz)),
        ]);
        out.extend(NIGHT.iter().cloned());
    } else if !l.golden() {
        out.push(("sky.moon", ParamValue::Bool(false)));
    }
    out
}

/// Whether a community scene runs in this world.
pub fn active(world: &World) -> bool {
    world.try_res::<CommunityScene>().is_some()
}

/// Whether the field's floor is drawn (always, without a community scene):
/// as the scene says, else on unless a block it placed lays a sea over it
/// (a floor a hair under the water would read as a puddle's bed).
pub fn ground(world: &World) -> bool {
    let covered = world.try_res::<CommunityReport>().is_some_and(|r| r.covered);
    world.try_res::<CommunityScene>().is_none_or(|s| s.ground.unwrap_or(!covered))
}

/// The planes handed-over blocks lay under themselves (Oceans' beach and the
/// open sea's floor; `evani_procedural_lib::hosts::Ground`), drawn every frame.
#[derive(Debug, Clone, Default)]
pub struct HandedGrounds(pub Vec<evani_procedural_lib::hosts::Ground>);

/// Draw the [`HandedGrounds`] in `material` (the floor's).
pub fn draw_grounds(world: &mut World, material: u32) {
    let Some(list) = world.try_res::<HandedGrounds>().map(|g| g.0.clone()) else { return };
    let Some(mut rw) = world.try_res_mut::<evani_render::RenderWorld>() else { return };
    for g in list {
        let mut m = evani_render::MeshInstance::new(evani_render::MeshId::PLANE, g.centre);
        m.rotation = g.rotation;
        m.scale = [g.size, 1.0, g.size];
        m.material = material;
        m.color = [g.color[0], g.color[1], g.color[2], 1.0];
        rw.draw_mesh(m);
    }
}

/// Turn `v` by `deg` about y and scale it.
fn turned(v: [f32; 3], deg: f32, s: f32) -> [f32; 3] {
    let (sn, cs) = deg.to_radians().sin_cos();
    [(v[0] * cs + v[2] * sn) * s, v[1] * s, (-v[0] * sn + v[2] * cs) * s]
}

fn set(reg: &mut ParamRegistry, name: &str, v: f32) -> bool {
    let Some(id) = reg.id(name) else { return false };
    if let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, ParamValue::F32(v))) {
        let _ = reg.set(id, v);
    }
    true
}

/// Place the scene once: settings first (so each block is made once with
/// them), then every block where the scene says.
pub fn place(world: &mut World) {
    if world.try_res::<CommunityReport>().is_some_and(|r| r.done) {
        return;
    }
    let Some(scene) = world.try_res::<CommunityScene>().map(|s| s.clone()) else { return };
    let mut report = CommunityReport::default();
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        // A scene you fly through, not the fog's own staging: its folded
        // recipe hides everything 50 m out (flat.rs `FOG`), so the haze
        // starts further out and sees far; a scene's own fog settings win.
        for (name, v) in SCENE_FOG {
            let _ = set(&mut reg, name, v);
        }
        for (name, v) in &scene.settings {
            if !set(&mut reg, name, *v) {
                report.unset.push(name.clone());
            }
        }
    }
    let graph = world.try_res::<Composition>().map(|c| c.graph);
    let mut covers: Vec<SceneBlock> = Vec::new();
    // Blocks an engine module draws: handed to it below, once the scene's
    // own placements are in.
    let mut modules: Vec<SceneBlock> = Vec::new();
    {
        let (Some(lib), reg) = (world.try_res::<Registry>(), world.res::<ParamRegistry>()) else { return };
        let Some(mut s) = world.try_res_mut::<ProcScene>() else { return };
        // What this build holds: a scatter of a module-drawn block (the
        // turf's grass) comes back as a cover for its module, and a block
        // not compiled in is not scattered.
        let has = |f: &str| lib.get(f).is_some();
        let module = |f: &str| evani_procedural::compose::module_drawn(&lib, f);
        let no_surface = |_: &str| -> Option<evani_procedural::Surface> { None };
        let build = evani_procedural::compose::Build { has: &has, module: &module, surface: &no_surface, strict: false };
        s.clear();
        // Every block in the scene's style (xtask left out those not built in it).
        s.style = scene.style.clone().unwrap_or_else(|| evani_procedural::REALISM.to_string());
        for b in &scene.blocks {
            let Some(asset) = lib.get(&b.block) else {
                report.left_out.push((b.id.clone(), b.block.clone(), "it isn't in this build (no version of it on this PC to build in)".into()));
                continue;
            };
            // Its engine module draws it (the sea, the sky dome, grass), or it
            // is a CPU stand-in for a module part (the sun and moon discs,
            // drawn by the sky dome): never placed as a mesh.
            if matches!(asset.info().path, Path::Gpu { .. }) || evani_procedural_lib::hosts::is_stand_in(&b.block) {
                modules.push(b.clone());
                continue;
            }
            let n0 = s.placements.len();
            let placed = match graph {
                Some(g) => match evani_procedural::compose::place_in(g, &lib, &reg, &b.block, b.at, &build, &Options::default(), &mut s) {
                    Some(a) => {
                        // A cover an engine module lays over the block's own
                        // ground (grass): handed to that module below.
                        if a.covers.iter().any(|c| matches!(lib.get(c.block).map(|x| x.info().path), Some(Path::Gpu { host: "grass", .. }))) {
                            covers.push(b.clone());
                        }
                        true
                    }
                    None => false,
                },
                None => {
                    s.place(&b.block, b.at);
                    true
                }
            };
            if !placed {
                report.left_out.push((b.id.clone(), b.block.clone(), "the library could not make it".into()));
                continue;
            }
            // Its parts and scattered copies turn and scale with it.
            for p in s.placements.iter_mut().skip(n0) {
                let off = [p.position[0] - b.at[0], p.position[1] - b.at[1], p.position[2] - b.at[2]];
                let o = turned(off, b.turn, b.scale);
                p.position = [b.at[0] + o[0], b.at[1] + o[1], b.at[2] + o[2]];
                p.yaw += b.turn.to_radians();
                p.scale *= b.scale;
            }
            report.placed.push(b.id.clone());
        }
    }
    hand_modules(world, &scene, &modules, &mut report);
    // Grass on each block's own ground, by the library's own call for that
    // ground (the hills: their height grid), or the plain reason it can't,
    // in the scene's style.
    let style = scene.style.clone().unwrap_or_else(|| evani_procedural::REALISM.to_string());
    for b in &covers {
        match evani_procedural_lib::hosts::lay_grass(world, &b.block, b.at, b.turn, b.scale, &style) {
            Ok(_) => report.grass.push((b.id.clone(), b.block.clone())),
            Err(why) => report.no_grass.push((b.id.clone(), b.block.clone(), why)),
        }
    }
    for (id, block, why) in &report.left_out {
        world.res_mut::<evani_core::overlay::ErrorLog>().note(format!("community scene: block {id} ({block}) left out: {why}"));
    }
    for (id, block, why) in &report.no_grass {
        world.res_mut::<evani_core::overlay::ErrorLog>().note(format!("community scene: block {id} ({block}) has no grass: {why}"));
    }
    for (id, block, why) in &report.undrawn {
        world.res_mut::<evani_core::overlay::ErrorLog>().error(format!("community scene: block {id} ({block}) is placed but nothing of it shows: {why}"));
    }
    report.done = true;
    world.insert_resource(report);
}

/// Hand each block an engine module draws to that module, as a game does
/// (`evani_procedural_lib::hosts::hand`: a sea its spectral sea in the
/// block's own recipe, a grass block its patch; the sky dome and the sun and
/// moon discs are the installed sky module's), place the CPU parts its
/// layout puts down and keep the planes it lays; then check its module
/// really draws something for it. One it can't hand over, or that draws
/// nothing, goes to [`CommunityReport::undrawn`]. The scene's own settings
/// are set again afterwards: they win over a block's recipe.
fn hand_modules(world: &mut World, scene: &CommunityScene, modules: &[SceneBlock], report: &mut CommunityReport) {
    if modules.is_empty() {
        return;
    }
    let style = scene.style.clone().unwrap_or_else(|| evani_procedural::REALISM.to_string());
    let mut grounds = Vec::new();
    for b in modules {
        match evani_procedural_lib::hosts::hand(world, &b.block, b.at, b.turn, b.scale, &style) {
            Ok(h) => {
                if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                    for p in &h.parts {
                        let k = s.place(p.feature, p.at);
                        if let Some(pl) = s.placements.get_mut(k) {
                            pl.yaw = p.yaw;
                            pl.normal = p.normal;
                        }
                    }
                }
                for line in &h.missing {
                    world.res_mut::<evani_core::overlay::ErrorLog>().note(format!("community scene: block {} ({}): {line}", b.id, b.block));
                }
                if evani_procedural_lib::hosts::drawing(world, &b.block) {
                    grounds.extend(h.grounds);
                    report.covered |= h.covers_ground;
                    report.module.push(b.id.clone());
                } else {
                    report.undrawn.push((b.id.clone(), b.block.clone(), format!("it was handed to the engine's `{}` module, which draws nothing for it", h.host)));
                }
            }
            Err(why) => report.undrawn.push((b.id.clone(), b.block.clone(), why)),
        }
    }
    // The scene's own settings win over a block's recipe.
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in &scene.settings {
            let _ = set(&mut reg, name, *v);
        }
    }
    world.insert_resource(HandedGrounds(grounds));
}

/// The engine's free-fly camera (evani-core `fly`), the one every scene build
/// flies with.
pub use evani_core::fly::Flyer;

/// The free-fly camera, its touch layout and params, and the overlay switch;
/// only when the app handed in a scene. A scene that names its camera starts
/// there; one that doesn't is framed from its bounds once they are measured
/// (`scenefly::frame`).
pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let Some(start) = kit.world.try_res::<CommunityScene>().map(|s| s.camera) else { return Ok(()) };
    evani_core::fly::install(kit, evani_core::fly::FlySetup { prefix: crate::scenefly::FLY_PREFIX, start, bounds: evani_core::fly::FlyBounds::OPEN, engaged: true })?;
    // The engine's stats overlay (evani-core `Overlay`, shown by default in
    // every app) covers the scene: a scene starts with it hidden, as the
    // games and viewers do, unless the page asked for it (`?overlay=1`).
    let shown = kit.world.try_res::<CommunityScene>().is_some_and(|s| s.overlay);
    let overlay = kit.param_bool(ParamDef::bool(OVERLAY_PARAM, shown).describe("Community scene: show the engine's stats overlay (fps, GPU passes, grass) over the scene"))?;
    kit.resource(OverlaySwitch { param: overlay, applied: None });
    kit.system(evani_core::ecs::SystemDesc::new("proc_field.community.overlay", evani_core::ecs::Stage::Frame, overlay_system));
    Ok(())
}

/// The param that shows the stats overlay over a community scene.
pub const OVERLAY_PARAM: &str = "kit.proc_field.fly_overlay";

/// The overlay switch and the value last applied (`None`: not yet).
#[derive(Debug, Clone, Copy)]
struct OverlaySwitch {
    param: evani_core::params::BoolParam,
    applied: Option<bool>,
}

/// Apply [`OVERLAY_PARAM`] to the engine's overlay when it changes (and on
/// the first frame), so anything else that shows or hides the overlay in
/// between keeps its say until the param moves.
pub fn overlay_system(world: &mut World) {
    let Some(sw) = world.try_res::<OverlaySwitch>().map(|s| *s) else { return };
    let want = world.res::<ParamRegistry>().bool(sw.param);
    if sw.applied != Some(want) {
        world.res_mut::<evani_core::overlay::Overlay>().enabled = want;
        world.res_mut::<OverlaySwitch>().applied = Some(want);
    }
}

/// Whether a page address's query (`?a=1&overlay=1`) asks for the stats
/// overlay: `overlay` with no value or any value but `0`/`false`/`off`.
pub fn overlay_asked(query: &str) -> bool {
    query.trim_start_matches('?').split('&').any(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        k == "overlay" && !matches!(v, "0" | "false" | "off")
    })
}

/// The native run's report line (`evani-scene {json}`), read by `cargo
/// xtask commons scene compose --verify`.
pub fn report_line(world: &World) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace(['"', '\\'], ""));
    let list = |v: &[String]| v.iter().map(|s| q(s)).collect::<Vec<_>>().join(",");
    let r = world.try_res::<CommunityReport>().map(|r| r.clone()).unwrap_or_default();
    let undrawn: Vec<String> = r.undrawn.iter().map(|(id, b, why)| format!("{{\"ref\":{},\"block\":{},\"why\":{}}}", q(id), q(b), q(why))).collect();
    let left: Vec<String> = r.left_out.iter().map(|(id, b, why)| format!("{{\"ref\":{},\"block\":{},\"why\":{}}}", q(id), q(b), q(why))).collect();
    let n = world.try_res::<ProcScene>().map_or(0, |s| s.placements.len());
    let id = world.try_res::<CommunityScene>().map(|s| s.id.clone()).unwrap_or_default();
    let grass: Vec<String> = r.grass.iter().map(|(id, b)| format!("{{\"ref\":{},\"block\":{}}}", q(id), q(b))).collect();
    let no_grass: Vec<String> = r.no_grass.iter().map(|(id, b, why)| format!("{{\"ref\":{},\"block\":{},\"why\":{}}}", q(id), q(b), q(why))).collect();
    format!(
        "{{\"scene\":{},\"placed\":[{}],\"module\":[{}],\"undrawn\":[{}],\"floor\":{},\"left_out\":[{}],\"unset\":[{}],\"grass\":[{}],\"no_grass\":[{}],\"placements\":{n},\"camera\":\"{}\",\"character\":false}}",
        q(&id),
        list(&r.placed),
        list(&r.module),
        undrawn.join(","),
        ground(world),
        left.join(","),
        list(&r.unset),
        grass.join(","),
        no_grass.join(","),
        if evani_core::fly::engaged(world) { "free-fly" } else { "studio" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "evani-scene-run/1\nscene misty-lake\n# a comment\nblock a terrain-flat-terrain 0 0 0 0 1\nblock b rocks-pebbles 4 0 -3 90 2\nset procedural.rocks.pebbles.count 12\ncamera 0 20 60 0 0 0\nground 0\n";

    #[test]
    fn run_lines_read_back() {
        let s = parse(RUN).unwrap();
        assert_eq!(s.id, "misty-lake");
        assert_eq!(s.blocks.len(), 2);
        assert_eq!(s.blocks[1], SceneBlock { id: "b".into(), block: "rocks-pebbles".into(), at: [4.0, 0.0, -3.0], turn: 90.0, scale: 2.0 });
        assert_eq!(s.settings, vec![("procedural.rocks.pebbles.count".to_string(), 12.0)]);
        assert_eq!(s.camera, Some(([0.0, 20.0, 60.0], [0.0, 0.0, 0.0])));
        assert_eq!(s.ground, Some(false));
        assert_eq!(parse("evani-scene-run/1\nground 1\n").map(|s| s.ground), Ok(Some(true)));
        assert_eq!(parse("evani-scene-run/1\n").map(|s| s.ground), Ok(None), "left to the blocks: on unless a sea covers it");
    }

    #[test]
    fn bad_run_lines_are_refused() {
        assert!(parse("block a b 0 0 0 0 1").is_err());
        assert!(parse("evani-scene-run/1\nblock a b 0 0 x 0 1").is_err());
        assert!(parse("evani-scene-run/1\nblock a b 0 0 NaN 0 1").is_err());
        assert!(parse("evani-scene-run/1\nfly away").is_err());
    }

    #[test]
    fn a_turned_block_turns_its_parts() {
        let o = turned([1.0, 0.0, 0.0], 90.0, 2.0);
        assert!((o[0]).abs() < 1e-5 && (o[2] + 2.0).abs() < 1e-5, "{o:?}");
    }

    /// The style and time of day read back; a scene without them is Realism at noon.
    #[test]
    fn style_and_time_of_day_read_back() {
        let plain = parse(RUN).unwrap();
        assert_eq!((plain.style.as_deref(), plain.light.time.as_str()), (None, "noon"));
        assert!(!plain.light.golden() && !plain.light.night());
        let s = parse("evani-scene-run/1\nstyle WK08\nlight dusk 3 285\n").unwrap();
        assert_eq!(s.style.as_deref(), Some("WK08"));
        assert_eq!(s.light, Light { time: "dusk".into(), elevation: 3.0, azimuth: 285.0 });
        assert!(s.light.golden());
        assert!(parse("evani-scene-run/1\nstyle WK99").is_err(), "not one of the 24 styles");
        assert!(parse("evani-scene-run/1\nlight noon high 3").is_err());
    }

    /// Noon's light comes from high up, where the sun stands; the night's
    /// from the moon, high over the far side; dusk's from just over the horizon.
    #[test]
    fn the_light_comes_from_the_time_of_days_sun() {
        let noon = Light::default();
        let d = noon.direction();
        assert!((d[1] - 55f32.to_radians().sin()).abs() < 1e-5, "{d:?}");
        let night = Light { time: "night".into(), elevation: -14.0, azimuth: 150.0 };
        let n = night.direction();
        assert!(n[1] > 0.5, "the moon lights from above: {n:?}");
        assert!(n[0] * d[0] + n[2] * d[2] < 0.0, "from the other side of the sky: {n:?} {d:?}");
        let dusk = Light { time: "dusk".into(), elevation: 3.0, azimuth: 285.0 };
        assert!(dusk.direction()[1] < 0.06);
        // By day the moon is put away, the recipe's light kept out; at night
        // the dome's sun sinks and the land dims; at dusk the recipe rules alone.
        let day = time_params(&noon);
        assert_eq!(day, vec![("sky.moon", ParamValue::Bool(false))]);
        let nt = time_params(&night);
        assert!(nt.contains(&("sky.sun_elevation", ParamValue::F32(-14.0))) && nt.contains(&("sky.follow_light", ParamValue::Bool(false))));
        assert!(nt.iter().any(|(n, v)| *n == "render.light.intensity" && matches!(v, ParamValue::F32(x) if *x < 1.0)));
        assert!(time_params(&dusk).is_empty());
    }

    #[test]
    fn the_flyer_looks_where_it_is_told() {
        let f = Flyer::looking([0.0, 10.0, 10.0], [0.0, 0.0, 0.0]);
        let fw = f.forward();
        assert!(fw[2] < -0.6 && fw[1] < -0.6, "{fw:?}");
    }

    /// The render app with the kit and, when given, a community scene (the
    /// stats overlay asked for or not), a few frames in.
    fn app(scene: Option<bool>) -> evani_core::App {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural::ProcModule::new(Registry::new()));
        if let Some(overlay) = scene {
            let s = parse("evani-scene-run/1\nscene t").unwrap_or_default();
            a.world.insert_resource(CommunityScene { overlay, ..s });
        }
        let mut a = a.with_kit(crate::ProcFieldKit);
        a.start();
        a.run_headless(3, 1000.0 / 60.0);
        a
    }

    fn shown(a: &evani_core::App) -> bool {
        a.world.res::<evani_core::overlay::Overlay>().enabled
    }

    /// A scene opens with the stats overlay hidden; its param shows it and
    /// hides it again; a page that asks for it (`?overlay=1`) opens with it.
    #[test]
    fn a_scene_opens_without_the_stats_overlay_and_can_show_it() {
        let mut a = app(Some(false));
        assert!(!shown(&a), "the overlay covers the scene");
        let id = a.world.res::<ParamRegistry>().id(OVERLAY_PARAM);
        let Some(id) = id else { panic!("no {OVERLAY_PARAM}") };
        let _ = a.world.res_mut::<ParamRegistry>().set(id, ParamValue::Bool(true));
        a.run_headless(1, 1000.0 / 60.0);
        assert!(shown(&a), "switched on");
        let _ = a.world.res_mut::<ParamRegistry>().set(id, ParamValue::Bool(false));
        a.run_headless(1, 1000.0 / 60.0);
        assert!(!shown(&a), "switched off again");
        assert!(shown(&app(Some(true))), "asked for by the page");
    }

    /// Without a scene (round pictures, the stats capture) nothing changes:
    /// the engine's overlay keeps its default and no switch is registered.
    #[test]
    fn without_a_scene_the_overlay_keeps_the_engines_default() {
        let a = app(None);
        assert!(shown(&a));
        assert!(a.world.res::<ParamRegistry>().id(OVERLAY_PARAM).is_none());
    }

    /// Module-drawn blocks a scene can't hand over because they don't stand
    /// alone (a material that dresses another block's panes).
    const NOT_STANDING_ALONE: &[&str] = &["textures-glass"];

    /// The render app's modules (the render module, the library's procedural
    /// module with its hosted modules, the composition) and the kit, running
    /// `run` a few frames.
    fn scene_app(run: &str) -> evani_core::App {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module());
        a.world.insert_resource(evani_procedural_lib::composition());
        a.world.insert_resource(parse(run).unwrap_or_default());
        let mut a = a.with_kit(crate::ProcFieldKit);
        a.start();
        a.run_headless(3, 1000.0 / 60.0);
        a
    }

    /// The guard (2026-11-28: Oceans in a community scene was listed as
    /// drawn by its module, but its sea was handed nothing, so the field's
    /// plain floor showed where the water should be): every module-drawn
    /// block this build compiles in, placed in a scene, is drawn by its
    /// module; one that can't be (only a block that doesn't stand alone) is
    /// named in `undrawn` with an error logged, never counted as drawn.
    /// Run it with the blocks' features to cover them, e.g.
    /// `--features community,evani-procedural-lib/water-oceans,...`.
    #[test]
    fn every_module_drawn_block_a_scene_places_is_drawn() {
        let mut checked = 0;
        for (f, _) in evani_procedural_lib::hosts::module_drawn(&evani_procedural_lib::registry()) {
            let a = scene_app(&format!("evani-scene-run/1\nscene t\nblock b {f} 0 0 -20 0 1\n"));
            let r = a.world.res::<CommunityReport>().clone();
            let shows = evani_procedural_lib::hosts::drawing(&a.world, &f);
            if NOT_STANDING_ALONE.contains(&f.as_str()) {
                assert!(r.undrawn.iter().any(|(id, _, why)| id == "b" && !why.is_empty()), "{f}: {r:?}");
                assert!(a.world.res::<evani_core::overlay::ErrorLog>().entries().any(|e| e.severity == evani_core::overlay::Severity::Error && e.message.contains(&f)), "{f}: refused without an error");
            } else {
                assert!(r.undrawn.is_empty(), "{f} is placed in a scene but nothing of it shows: {:?}", r.undrawn);
                assert!(r.module == vec!["b".to_string()] && shows, "{f}: counted as drawn ({:?}) but its module draws {}", r.module, if shows { "it" } else { "nothing" });
            }
            assert!(r.placed.is_empty(), "{f} is never placed as a mesh (a module draws it): {r:?}");
            checked += 1;
        }
        eprintln!("{checked} module-drawn blocks checked");
    }

    #[test]
    fn the_page_address_asks_for_the_overlay() {
        for q in ["?overlay=1", "?mode=free&overlay=1", "overlay", "?overlay=yes&x=2"] {
            assert!(overlay_asked(q), "{q}");
        }
        for q in ["", "?mode=free", "?overlay=0", "?overlay=false", "?overlay=off", "?overlays=1", "?stats=1"] {
            assert!(!overlay_asked(q), "{q}");
        }
    }
}
