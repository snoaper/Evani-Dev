//! `evani-mechanics`: the starter mechanics of Evani.commons
//! (docs/MECHANICS.md, catalog/mechanics/mechanics.json).
//!
//! A mechanic is how a kind of game plays, with no art: walking and jumping
//! about, driving a car, stats and interaction. Each one here is a small
//! starter to begin a game from, in the manner of an engine's starter
//! templates: pick one, see it play on the grey zone, then build on it.
//!
//! * Every starter is a Cargo feature of this crate with the same id
//!   (`explore`, `driving`, `rpg`, ...) and one module ([`explore`],
//!   [`driving`], [`rpg`], ...). A game compiles in the one it starts from.
//! * They all play on the grey zone ([`zone`]): a flat grey ground with a
//!   grid, a ramp, steps and grey rigid boxes to jump on, push and knock
//!   over, with a primitive placeholder for the player ([`placeholder`]: a
//!   very simple biped, a box-and-wheels vehicle, a plane, a submarine, a
//!   boat, a spaceship, a hover craft), and the starter's own props (the
//!   resource nodes of Gather and craft). A starter that needs its own scene
//!   (an airfield, water, ground to dig, open space, a running track) has it
//!   in [`scenes`], built the same way.
//! * [`build`] puts one starter into a kit under the kit's own parameter
//!   prefix (`kit.<id>`); [`MechanicsKit`] is the ready kit the zone app
//!   uses (prefix `kit.mechanics`). `cargo xtask new-game <id> --mechanic
//!   <m>` writes a game whose kit calls [`build`].
//! * Every key-driven action has a touch control on the same action, and
//!   every value worth tuning is a parameter `<prefix>.<mechanic>.<name>`.
//! * The automatic run: setting `<prefix>.autoplay` to 1 puts the zone back
//!   as built and plays the starter's own script (a fixed list of inputs by
//!   step); when it ends the run's numbers ([`telemetry::Telemetry`]) are
//!   final. The same script gives the same numbers every time: the fixed
//!   60 Hz step only, no clock, no randomness.
//!
//! A kit never depends on a look: the zone draws through whatever look the
//! game has, in greys that cancel the look's own colour ([`zone::Paint`]).

pub mod camera;
#[cfg(any(feature = "driving", feature = "enterexit"))]
pub mod car;
pub mod foot;
pub mod placeholder;
pub mod scenes;
pub mod telemetry;
pub mod zone;

#[cfg(feature = "abilities")]
pub mod abilities;
#[cfg(feature = "ballgame")]
pub mod ballgame;
#[cfg(feature = "boat")]
pub mod boat;
#[cfg(feature = "building")]
pub mod building;
#[cfg(feature = "climbing")]
pub mod climbing;
#[cfg(feature = "crafting")]
pub mod crafting;
#[cfg(feature = "digging")]
pub mod digging;
#[cfg(feature = "driving")]
pub mod driving;
#[cfg(feature = "enterexit")]
pub mod enterexit;
#[cfg(feature = "explore")]
pub mod explore;
#[cfg(feature = "fallingblocks")]
pub mod fallingblocks;
#[cfg(feature = "firstperson")]
pub mod firstperson;
#[cfg(feature = "flight")]
pub mod flight;
#[cfg(feature = "hover")]
pub mod hover;
#[cfg(feature = "melee")]
pub mod melee;
#[cfg(feature = "platformer")]
pub mod platformer;
#[cfg(feature = "rpg")]
pub mod rpg;
#[cfg(feature = "runner")]
pub mod runner;
#[cfg(feature = "shooting")]
pub mod shooting;
#[cfg(feature = "spaceship")]
pub mod spaceship;
#[cfg(feature = "strategy")]
pub mod strategy;
#[cfg(feature = "submersible")]
pub mod submersible;
#[cfg(feature = "topdown")]
pub mod topdown;

use evani_core::ecs::{Stage, SystemDesc, World};
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{KitPlugin, LookData, PluginContext, PluginError};
use evani_core::pointer_lock::PointerLock;
use evani_core::scene::Scene as GameScene;
use evani_core::time::Time;
use evani_core::touch::TouchControls;
use evani_render::RenderWorld;

use telemetry::{Player, Telemetry};
use zone::{Paint, Scene, Zone};

/// Every starter in catalogue order, and whether this build has it.
///
/// Only the starters with code are here. The catalogue also lists starters
/// awaiting their round-1 build (`"status": "awaiting round 1"`, no feature
/// and no module yet: docs/MECHANICS_GAPS.md); each gets its row here, its
/// feature, its module and its arm in `make` in the round that writes it.
pub const STARTERS: &[(&str, bool)] = &[
    ("explore", cfg!(feature = "explore")),
    ("driving", cfg!(feature = "driving")),
    ("rpg", cfg!(feature = "rpg")),
    ("flight", cfg!(feature = "flight")),
    ("submersible", cfg!(feature = "submersible")),
    ("digging", cfg!(feature = "digging")),
    ("platformer", cfg!(feature = "platformer")),
    ("topdown", cfg!(feature = "topdown")),
    ("firstperson", cfg!(feature = "firstperson")),
    ("climbing", cfg!(feature = "climbing")),
    ("boat", cfg!(feature = "boat")),
    ("spaceship", cfg!(feature = "spaceship")),
    ("runner", cfg!(feature = "runner")),
    ("strategy", cfg!(feature = "strategy")),
    ("hover", cfg!(feature = "hover")),
    ("shooting", cfg!(feature = "shooting")),
    ("building", cfg!(feature = "building")),
    ("melee", cfg!(feature = "melee")),
    ("crafting", cfg!(feature = "crafting")),
    ("abilities", cfg!(feature = "abilities")),
    ("ballgame", cfg!(feature = "ballgame")),
    ("fallingblocks", cfg!(feature = "fallingblocks")),
    ("enterexit", cfg!(feature = "enterexit")),
];

/// The starters this build has, in catalogue order.
pub fn compiled() -> Vec<&'static str> {
    STARTERS.iter().filter(|s| s.1).map(|s| s.0).collect()
}

/// One starter mechanic, as the kit drives it.
pub trait Mechanic: 'static {
    /// Its id in the catalogue (and its Cargo feature).
    fn id(&self) -> &'static str;
    /// The scene it plays on.
    fn scene(&self) -> Scene {
        Scene::Shared
    }
    /// Put the player back at the start (the zone is as built; add the
    /// mechanic's own blocks and props to it here).
    fn reset(&mut self, zone: &mut Zone);
    /// One fixed step: read the input, or the script's while the automatic
    /// run plays ([`Step::auto`]), move the player and push the boxes.
    fn step(&mut self, s: &mut Step<'_>);
    /// Where the player is now.
    fn player(&self) -> Player;
    /// How many steps the script lasts.
    fn script_steps(&self) -> u32;
    /// Set the camera and draw the placeholder (the zone is drawn already).
    fn draw(&self, d: &mut Draw<'_>);
    /// The mechanic's own numbers for the run report.
    fn report(&self) -> Vec<(&'static str, f32)> {
        Vec::new()
    }
    /// A panel of its own is open that the pointer clicks on (an
    /// inventory): no pointer lock is asked for meanwhile, and one held is
    /// given back, as on pause.
    fn free_pointer(&self) -> bool {
        false
    }
}

/// What a mechanic gets each fixed step.
pub struct Step<'a> {
    /// For the input and the parameters.
    pub world: &'a World,
    pub zone: &'a mut Zone,
    /// The automatic run plays: the script's step to take the input from.
    pub auto: Option<u32>,
    /// The fixed step (s).
    pub dt: f32,
    /// The mechanic sets it when it put the player somewhere else this step
    /// (back to the start of a track): the jump is not counted as distance.
    pub warp: bool,
}

/// What a mechanic gets each frame.
pub struct Draw<'a> {
    pub rw: &'a mut RenderWorld,
    pub paint: Paint,
    pub zone: &'a Zone,
}

/// A script: runs of steps, each holding one input. The input at `step`
/// (none once the script is over).
pub fn script_at<T: Copy>(script: &[(u32, T)], step: u32) -> Option<T> {
    let mut end = 0;
    for (n, v) in script {
        end += n;
        if step < end {
            return Some(*v);
        }
    }
    None
}

/// How many steps a script lasts.
pub fn script_steps<T>(script: &[(u32, T)]) -> u32 {
    script.iter().map(|s| s.0).sum()
}

/// The kit's handles. World resource.
#[derive(Debug, Clone, Copy)]
pub struct Starter {
    pub autoplay: F32Param,
    pub box_gravity: F32Param,
    pub box_friction: F32Param,
    pub box_bounce: F32Param,
    pub pause: ActionId,
    /// The mouse-look button, when the starter has mouse look.
    pub grab: Option<ActionId>,
}

/// Where the run stands. World resource.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Run {
    /// Paused: everything holds.
    pub paused: bool,
    /// The script is playing.
    pub playing: bool,
    /// The script's next step.
    pub step: u32,
    armed: bool,
    lit: bool,
}

/// The starter this build plays. World resource.
pub struct Active(pub Box<dyn Mechanic>);

fn make(kit: &mut PluginContext, prefix: &str, id: &str) -> Result<Box<dyn Mechanic>, PluginError> {
    #[cfg(feature = "explore")]
    if id == "explore" {
        return Ok(Box::new(explore::build(kit, prefix)?));
    }
    #[cfg(feature = "driving")]
    if id == "driving" {
        return Ok(Box::new(driving::build(kit, prefix)?));
    }
    #[cfg(feature = "rpg")]
    if id == "rpg" {
        return Ok(Box::new(rpg::build(kit, prefix)?));
    }
    #[cfg(feature = "flight")]
    if id == "flight" {
        return Ok(Box::new(flight::build(kit, prefix)?));
    }
    #[cfg(feature = "submersible")]
    if id == "submersible" {
        return Ok(Box::new(submersible::build(kit, prefix)?));
    }
    #[cfg(feature = "digging")]
    if id == "digging" {
        return Ok(Box::new(digging::build(kit, prefix)?));
    }
    #[cfg(feature = "platformer")]
    if id == "platformer" {
        return Ok(Box::new(platformer::build(kit, prefix)?));
    }
    #[cfg(feature = "topdown")]
    if id == "topdown" {
        return Ok(Box::new(topdown::build(kit, prefix)?));
    }
    #[cfg(feature = "firstperson")]
    if id == "firstperson" {
        return Ok(Box::new(firstperson::build(kit, prefix)?));
    }
    #[cfg(feature = "climbing")]
    if id == "climbing" {
        return Ok(Box::new(climbing::build(kit, prefix)?));
    }
    #[cfg(feature = "boat")]
    if id == "boat" {
        return Ok(Box::new(boat::build(kit, prefix)?));
    }
    #[cfg(feature = "spaceship")]
    if id == "spaceship" {
        return Ok(Box::new(spaceship::build(kit, prefix)?));
    }
    #[cfg(feature = "runner")]
    if id == "runner" {
        return Ok(Box::new(runner::build(kit, prefix)?));
    }
    #[cfg(feature = "strategy")]
    if id == "strategy" {
        return Ok(Box::new(strategy::build(kit, prefix)?));
    }
    #[cfg(feature = "hover")]
    if id == "hover" {
        return Ok(Box::new(hover::build(kit, prefix)?));
    }
    #[cfg(feature = "shooting")]
    if id == "shooting" {
        return Ok(Box::new(shooting::build(kit, prefix)?));
    }
    #[cfg(feature = "building")]
    if id == "building" {
        return Ok(Box::new(building::build(kit, prefix)?));
    }
    #[cfg(feature = "melee")]
    if id == "melee" {
        return Ok(Box::new(melee::build(kit, prefix)?));
    }
    #[cfg(feature = "crafting")]
    if id == "crafting" {
        return Ok(Box::new(crafting::build(kit, prefix)?));
    }
    #[cfg(feature = "abilities")]
    if id == "abilities" {
        return Ok(Box::new(abilities::build(kit, prefix)?));
    }
    #[cfg(feature = "ballgame")]
    if id == "ballgame" {
        return Ok(Box::new(ballgame::build(kit, prefix)?));
    }
    #[cfg(feature = "fallingblocks")]
    if id == "fallingblocks" {
        return Ok(Box::new(fallingblocks::build(kit, prefix)?));
    }
    #[cfg(feature = "enterexit")]
    if id == "enterexit" {
        return Ok(Box::new(enterexit::build(kit, prefix)?));
    }
    let _ = (kit, prefix);
    Err(format!("starter mechanic `{id}` is not in this build (it has: {}); turn on the evani-mechanics feature `{id}`", compiled().join(", ")).into())
}

/// Put the starter `id` into a kit: its actions, touch controls and
/// parameters under `prefix` (the kit's own, `kit.<id>`), the grey zone, the
/// step and draw systems and the automatic run. The kit registers its scene
/// (see [`MechanicsKit`]) and says it supports free roam: a starter has no
/// goals, timer, lives or fail state.
pub fn build(kit: &mut PluginContext, prefix: &str, id: &str) -> Result<(), PluginError> {
    build_with(kit, prefix, |kit, prefix| make(kit, prefix, id))
}

/// [`build`] for a mechanic of the game's own: `make` registers its actions,
/// touch controls and parameters under `prefix` and gives the mechanic. A
/// game that has outgrown a starter copies the starter's module, changes it
/// and hands it in here; the zone, the pause, the automatic run and its
/// numbers stay the same.
pub fn build_with(kit: &mut PluginContext, prefix: &str, make: impl FnOnce(&mut PluginContext, &str) -> Result<Box<dyn Mechanic>, PluginError>) -> Result<(), PluginError> {
    let pause = camera::action(kit, ActionDef::button("pause", &["key:Escape", "key:KeyP", "pad:button:9"]), "Pause: hold everything.")?;
    let mut mechanic = make(kit, prefix)?;
    let p = |n: &str| format!("{prefix}.{n}");
    let starter = Starter {
        autoplay: kit.param_f32(ParamDef::f32(&p("autoplay"), 0.0).range(0.0, 1.0).step(1.0).describe("1 puts the zone back as built and plays the starter's own script (the automatic run: the same every time); 0 gives the controls back"))?,
        box_gravity: kit.param_f32(ParamDef::f32(&p("zone.box_gravity"), 9.81).range(0.0, 30.0).unit("m/s2").describe("The pull on the zone's free boxes"))?,
        box_friction: kit.param_f32(ParamDef::f32(&p("zone.box_friction"), 0.6).range(0.0, 1.5).describe("How much the free boxes grip the ground and each other"))?,
        box_bounce: kit.param_f32(ParamDef::f32(&p("zone.box_bounce"), 0.05).range(0.0, 0.9).describe("How much the free boxes bounce (0: not at all)"))?,
        pause,
        grab: kit.world.res::<Input>().action_id("grab"),
    };
    let mut zone = Zone::new(mechanic.scene());
    mechanic.reset(&mut zone);
    kit.resource(starter);
    kit.resource(Run::default());
    kit.resource(Telemetry::start(mechanic.id(), false));
    kit.resource(zone);
    kit.resource(Active(mechanic));
    kit.system(SystemDesc::new("mechanics.step", Stage::Update, step_system));
    kit.system(SystemDesc::new("mechanics.draw", Stage::Frame, draw_system));
    Ok(())
}

/// Put the zone and the player back at the start (a kit's scene calls it on
/// entry).
pub fn reset(world: &World) {
    let (Some(mut zone), Some(mut active), Some(mut tel)) = (world.try_res_mut::<Zone>(), world.try_res_mut::<Active>(), world.try_res_mut::<Telemetry>()) else {
        return;
    };
    zone.reset();
    active.0.reset(&mut zone);
    *tel = Telemetry::start(active.0.id(), false);
}

/// The run's numbers as one JSON object (the zone app shows it to the page
/// and prints it natively).
pub fn telemetry_json(world: &World) -> Option<String> {
    world.try_res::<Telemetry>().map(|t| t.json())
}

/// One fixed step: pause, the automatic run, the mechanic, the boxes, the
/// run's numbers. Deterministic.
pub fn step_system(world: &mut World) {
    let world: &World = world;
    let Some(s) = world.try_res::<Starter>().map(|s| *s) else {
        return;
    };
    let dt = world.res::<Time>().fixed_dt;
    let pause = world.res::<Input>().just_pressed(s.pause);
    let (on, gravity, friction, bounce) = {
        let r = world.res::<ParamRegistry>();
        (r.f32(s.autoplay) > 0.5, r.f32(s.box_gravity), r.f32(s.box_friction), r.f32(s.box_bounce))
    };
    let mut run = world.res_mut::<Run>();
    let mut zone = world.res_mut::<Zone>();
    let mut active = world.res_mut::<Active>();
    let mut tel = world.res_mut::<Telemetry>();
    zone.config.gravity = [0.0, -gravity, 0.0];
    zone.config.friction = friction;
    zone.config.restitution = bounce;
    if on != run.armed {
        // The automatic run starts from a fresh zone; switched off, the
        // controls come back where things are.
        run.armed = on;
        run.playing = on;
        run.step = 0;
        if on {
            run.paused = false;
            zone.reset();
            active.0.reset(&mut zone);
            *tel = Telemetry::start(active.0.id(), true);
        }
    }
    if pause && !run.playing {
        run.paused = !run.paused;
    }
    if run.paused {
        return;
    }
    let auto = run.playing.then_some(run.step);
    let mut step = Step { world, zone: &mut zone, auto, dt, warp: false };
    active.0.step(&mut step);
    if step.warp {
        tel.forget_last();
    }
    zone.step(dt);
    tel.observe(&zone, &active.0.player());
    if run.playing {
        run.step += 1;
        if run.step >= active.0.script_steps() {
            run.playing = false;
            tel.finish(&zone, active.0.report());
        }
    }
}

/// The light a grey zone is seen in: an even grey sky and a white light
/// from high up. Set once, at the first frame, so live tools can change it.
const LIGHTING: [(&str, [f32; 3]); 4] = [("render.clear_color", [0.45, 0.46, 0.48]), ("render.ambient", [0.26, 0.26, 0.27]), ("render.light.color", [1.0, 1.0, 1.0]), ("render.light.direction", [0.35, 1.0, 0.3])];

/// Once a frame: the pointer lock, the zone, then the mechanic's camera and
/// placeholder.
pub fn draw_system(world: &mut World) {
    let world: &World = world;
    let Some(s) = world.try_res::<Starter>().map(|s| *s) else {
        return;
    };
    let run = *world.res::<Run>();
    // Mouse look: the pointer lock is asked for only when the player clicks
    // inside the game, and given back on pause and while the starter's own
    // panel is open. The engine drops it on its own on Esc, blur and a hidden
    // tab; those losses are read and dropped.
    if let Some(grab) = s.grab {
        let clicked = world.res::<Input>().just_pressed(grab);
        let touch = world.try_res::<TouchControls>().is_some_and(|t| t.active());
        let free = world.try_res::<Active>().is_some_and(|a| a.0.free_pointer());
        if let Some(mut lock) = world.try_res_mut::<PointerLock>() {
            let _ = lock.take_loss();
            if run.paused || free {
                if lock.wanted() {
                    lock.release();
                }
            } else if clicked && !touch && !lock.wanted() && !lock.is_locked() {
                lock.request();
            }
        }
    }
    // Headless runs have no renderer.
    if world.try_res::<RenderWorld>().is_none() || world.try_res::<LookData>().is_none() {
        return;
    }
    if !run.lit {
        world.res_mut::<Run>().lit = true;
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in LIGHTING {
            let value = if name.ends_with("direction") { ParamValue::Vec3(v) } else { ParamValue::Color(v) };
            let _ = reg.set_by_name(name, value);
        }
        let _ = reg.set_by_name("render.light.intensity", ParamValue::F32(2.2));
    }
    let paint = Paint::new(&world.res::<LookData>());
    let zone = world.res::<Zone>();
    let active = world.res::<Active>();
    let mut rw = world.res_mut::<RenderWorld>();
    zone.draw(&mut rw, &paint);
    active.0.draw(&mut Draw { rw: &mut rw, paint, zone: &zone });
}

/// Scene pushed at start by [`MechanicsKit`].
pub const MAIN_SCENE: &str = "mechanics.main";

/// The scene a starter's kit pushes: entering it puts the zone and the
/// player back at the start.
pub struct MainScene(pub &'static str);

impl GameScene for MainScene {
    fn name(&self) -> &str {
        self.0
    }

    fn on_enter(&mut self, world: &mut World) {
        reset(world);
    }
}

/// The ready kit (the zone app's): one starter under the prefix
/// `kit.mechanics`.
#[derive(Debug, Clone, Copy)]
pub struct MechanicsKit {
    /// The starter to play; none: the first one this build has.
    pub starter: Option<&'static str>,
}

impl MechanicsKit {
    /// The kit playing starter `id`.
    pub fn starter(id: &'static str) -> Self {
        Self { starter: Some(id) }
    }
}

impl Default for MechanicsKit {
    /// The first starter this build has.
    fn default() -> Self {
        Self { starter: compiled().first().copied() }
    }
}

impl KitPlugin for MechanicsKit {
    fn name(&self) -> &'static str {
        "mechanics"
    }

    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }

    fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
        let Some(id) = self.starter else {
            return Err("no starter mechanic in this build: turn on one evani-mechanics feature (explore, driving, rpg, ...)".to_string().into());
        };
        build(kit, "kit.mechanics", id)?;
        kit.scene(MAIN_SCENE, || Box::new(MainScene(MAIN_SCENE)));
        Ok(())
    }

    fn start_scene(&self) -> Option<&'static str> {
        Some(MAIN_SCENE)
    }

    /// Free roam (docs/PLAYGROUNDS.md): a starter has no goals, timer, lives
    /// or fail state, so it is the same in both modes.
    fn free_roam(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;
