//! Shooting: aim and fire a gun in first person, with hitscan and projectile
//! shots, a magazine and a reload, recoil and spread. The start of a shooter.
//!
//! * Two grey placeholder guns. The **rifle** fires hitscan rays: the first
//!   box or block on the line (or the ground) is hit at once, out to the
//!   hitscan range. The **launcher** fires grey balls that fly at the
//!   projectile speed, fall by the projectile drop and hit what they reach.
//! * A hit on a free box pushes it at the point struck, along the shot (the
//!   shot impulse), so a tall box tips and a stack comes apart. A fixed block
//!   (the ramp, the platform, a step) is never moved: the hit leaves a mark.
//! * Each gun has its own magazine: a shot uses a round, an empty magazine
//!   fires nothing (a pull on it is counted as dry), R reloads over the
//!   reload time and refills it. Switching guns (Q) puts the gun away (a
//!   reload under way is dropped) and takes the switch time to bring the
//!   other one up.
//! * Each shot kicks the aim up by the recoil kick, which settles back at the
//!   recoil return. The spread (the half angle of the cone a shot leaves in)
//!   is the base spread, plus the moving spread at walking speed or in the
//!   air, plus a bloom that every shot adds to and that settles when the gun
//!   rests: it grows while moving and firing fast and shrinks when still.
//!   Aiming down the sight (right click) narrows the spread and zooms the
//!   view by the sight zoom.
//! * The camera is First person's: at the biped's eyes, mouse look by the
//!   pointer lock (asked for only after a click inside the game; that click
//!   is not a shot), the arrow keys, the pad's right stick, and on touch a
//!   look pad and a turn stick. A centre crosshair opens with the spread.
//!
//! Walking, running and jumping are [`crate::foot`], as in First person.
//! Deterministic: the fixed step, the engine's own sin and cos, and a seeded
//! [`Pcg32`] of this starter's own, seeded again at every reset, for where
//! each shot goes inside its cone. No enemies, health, damage numbers,
//! pickups or cover: a game adds those.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::pointer_lock::PointerLock;
use evani_core::rng::Pcg32;
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchControls, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Bodies, Quat, V3};
use evani_physics::collide::trig::{atan2, cos, radians, sin};
use evani_render::atlas::cell;
use evani_render::math::{quat_axis_angle, quat_mul};
use evani_render::{MeshId, MeshInstance, RenderWorld, Sprite};

use crate::camera::{LOOK_PAD_SENSITIVITY, LookActions, action, inside, look_actions, ray_box, wrap};
use crate::foot::{Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::{Frame, biped, rotate};
use crate::telemetry::Player;
use crate::zone::{BODY, FREE, MARK, Paint, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: 2.5 m left of the middle line, facing +z, so the
/// line from where it stops to the tall box runs past the low box and on
/// past the pyramid.
pub const START: V3 = [-2.5, 0.0, -8.0];
/// How far it can look up and down (degrees from level).
pub const TILT_LIMIT: f32 = 85.0;
/// The seed of the starter's own generator (where shots go in their cone).
pub const SEED: u64 = 0x5e00_7135;
/// The most balls in flight and hit marks kept; the oldest go first.
pub const MAX_BALLS: usize = 32;
pub const MAX_MARKS: usize = 24;
/// How long a ball flies before it is dropped unhit (s).
pub const BALL_LIFE: f32 = 4.0;
/// How long a hitscan shot's line and the muzzle flash show (s).
pub const TRACER_TIME: f32 = 0.06;
pub const FLASH_TIME: f32 = 0.05;
/// Where the gun is held, in the camera's space (x right, y up, -z ahead; m):
/// low and to the right from the hip; down the sight, under the eye with the
/// top of its sight just under the crosshair, so what it aims at stays in
/// view ([`sighted`]).
const HIP: V3 = [0.2, -0.2, -0.45];
/// How far ahead of the eye the gun is down the sight (m), and how far under
/// the line of sight the top of its sight stays (m).
const SIGHT_AHEAD: f32 = 0.42;
const SIGHT_UNDER: f32 = 0.02;

/// Where the gun is held down the sight: its sight's top (a height in the
/// gun's own space) just under the eye's line.
fn sighted(kind: Kind) -> V3 {
    let top = match kind {
        Kind::Hitscan => 0.065,
        Kind::Projectile => 0.0725,
    };
    [0.0, -(top + SIGHT_UNDER), -SIGHT_AHEAD]
}
/// The crosshair's grey and the HUD's sprite layers.
const HUD_GREY: f32 = 0.92;
const HUD_LAYER: i16 = 40;

/// The two guns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Hitscan rays: the first thing on the line is hit at once.
    Hitscan,
    /// Grey balls that fly, fall and hit what they reach.
    Projectile,
}

/// One gun as it stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gun {
    pub kind: Kind,
    /// Rounds in the magazine.
    pub ammo: u32,
    /// Time until it may fire again (s; at or under 0: it may).
    pub cooldown: f32,
    /// Time left of a reload (s; 0: not reloading).
    pub reload: f32,
}

impl Gun {
    fn new(kind: Kind, ammo: u32) -> Self {
        Self { kind, ammo, cooldown: 0.0, reload: 0.0 }
    }
}

/// The guns' values, as numbers (angles in degrees, as the parameters).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guns {
    /// The least time between two shots (s): held fire shoots at this rate.
    pub fire_interval: f32,
    /// Rounds a magazine holds.
    pub magazine: u32,
    /// How long a reload takes (s).
    pub reload_time: f32,
    /// How far a hitscan ray reaches (m).
    pub range: f32,
    /// A ball's speed as it leaves the gun (m/s) and its fall (m/s2).
    pub speed: f32,
    pub drop: f32,
    /// The push a hit gives a free box, along the shot (N s).
    pub impulse: f32,
    /// The kick up of each shot (deg) and how fast it settles back (deg/s).
    pub kick: f32,
    pub kick_return: f32,
    /// The spread at rest, the spread added at walking speed or in the air,
    /// the bloom each shot adds and how fast it settles, and the most spread
    /// there can be (deg; the half angle of the cone).
    pub base_spread: f32,
    pub moving_spread: f32,
    pub fire_spread: f32,
    pub spread_settle: f32,
    pub max_spread: f32,
    /// Down the sight: the view's zoom (x), the spread's share (x) and the
    /// time to bring the sight up (s).
    pub zoom: f32,
    pub sight_spread: f32,
    pub sight_time: f32,
    /// The time to bring the other gun up (s).
    pub switch_time: f32,
    /// A ball's radius (m).
    pub radius: f32,
    /// How long a hit's mark stays (s).
    pub mark_time: f32,
}

impl Default for Guns {
    fn default() -> Self {
        Self {
            fire_interval: 0.15,
            magazine: 12,
            reload_time: 1.5,
            range: 80.0,
            speed: 30.0,
            drop: 9.81,
            // Two or three hits high up tip the tall box (12 kg); a burst
            // of balls tips a stack's top box off.
            impulse: 14.0,
            // Held fire climbs: the kick settles 1.2 degrees of each 1.4 by
            // the next shot, and the spread 0.3 of each 0.45 added.
            kick: 1.4,
            kick_return: 8.0,
            base_spread: 0.3,
            moving_spread: 2.5,
            fire_spread: 0.45,
            spread_settle: 2.0,
            max_spread: 6.0,
            zoom: 1.6,
            sight_spread: 0.35,
            sight_time: 0.15,
            switch_time: 0.45,
            radius: 0.09,
            mark_time: 4.0,
        }
    }
}

/// The guns' values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct GunTune {
    fire_interval: F32Param,
    magazine: F32Param,
    reload_time: F32Param,
    range: F32Param,
    speed: F32Param,
    drop: F32Param,
    impulse: F32Param,
    kick: F32Param,
    kick_return: F32Param,
    base_spread: F32Param,
    moving_spread: F32Param,
    fire_spread: F32Param,
    spread_settle: F32Param,
    max_spread: F32Param,
    zoom: F32Param,
    sight_spread: F32Param,
    sight_time: F32Param,
    switch_time: F32Param,
    radius: F32Param,
    mark_time: F32Param,
}

/// Register the guns' parameters under `prefix` (`<kit prefix>.shooting`),
/// starting from `d`.
pub fn gun_tune(kit: &mut PluginContext, prefix: &str, d: Guns) -> Result<GunTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    let mut f = |name: &str, v: f32, lo: f32, hi: f32, unit: &str, what: &str| kit.param_f32(ParamDef::f32(&p(name), v).range(lo, hi).unit(unit).describe(what));
    Ok(GunTune {
        fire_interval: f("fire_interval", d.fire_interval, 0.03, 1.5, "s", "The least time between two shots: held fire shoots at this rate")?,
        magazine: kit.param_f32(ParamDef::f32(&p("magazine_size"), d.magazine as f32).range(1.0, 60.0).step(1.0).unit("rounds").describe("Rounds each gun's magazine holds"))?,
        reload_time: kit.param_f32(ParamDef::f32(&p("reload_time"), d.reload_time).range(0.1, 6.0).unit("s").describe("How long a reload takes before the magazine is full"))?,
        range: kit.param_f32(ParamDef::f32(&p("hitscan_range"), d.range).range(5.0, 300.0).unit("m").describe("How far the hitscan gun's ray reaches"))?,
        speed: kit.param_f32(ParamDef::f32(&p("projectile_speed"), d.speed).range(5.0, 150.0).unit("m/s").describe("How fast a ball leaves the projectile gun"))?,
        drop: kit.param_f32(ParamDef::f32(&p("projectile_drop"), d.drop).range(0.0, 40.0).unit("m/s2").describe("How fast a ball falls in flight (0: it flies straight)"))?,
        impulse: kit.param_f32(ParamDef::f32(&p("shot_impulse"), d.impulse).range(0.0, 80.0).unit("N s").describe("The push a hit gives a free box at the point struck, along the shot"))?,
        kick: kit.param_f32(ParamDef::f32(&p("recoil_kick"), d.kick).range(0.0, 12.0).unit("deg").describe("How far each shot kicks the aim up"))?,
        kick_return: kit.param_f32(ParamDef::f32(&p("recoil_return"), d.kick_return).range(0.5, 90.0).unit("deg/s").describe("How fast the kick settles back"))?,
        base_spread: kit.param_f32(ParamDef::f32(&p("base_spread"), d.base_spread).range(0.0, 10.0).unit("deg").describe("The spread standing still with a rested gun (the half angle of the cone a shot leaves in)"))?,
        moving_spread: kit.param_f32(ParamDef::f32(&p("moving_spread"), d.moving_spread).range(0.0, 15.0).unit("deg").describe("The spread added at walking speed and above, and in the air"))?,
        fire_spread: kit.param_f32(ParamDef::f32(&p("fire_spread"), d.fire_spread).range(0.0, 6.0).unit("deg").describe("The spread each shot adds (firing fast opens it up)"))?,
        spread_settle: kit.param_f32(ParamDef::f32(&p("spread_settle"), d.spread_settle).range(0.1, 60.0).unit("deg/s").describe("How fast the spread shots added settles back"))?,
        max_spread: kit.param_f32(ParamDef::f32(&p("max_spread"), d.max_spread).range(0.5, 25.0).unit("deg").describe("The most spread there can be"))?,
        zoom: kit.param_f32(ParamDef::f32(&p("sight_zoom"), d.zoom).range(1.0, 6.0).unit("x").describe("How much aiming down the sight zooms the view in"))?,
        sight_spread: kit.param_f32(ParamDef::f32(&p("sight_spread"), d.sight_spread).range(0.05, 1.0).unit("x").describe("The share of the spread left aiming down the sight"))?,
        sight_time: kit.param_f32(ParamDef::f32(&p("sight_time"), d.sight_time).range(0.02, 1.0).unit("s").describe("How long the sight takes to come up and go down"))?,
        switch_time: kit.param_f32(ParamDef::f32(&p("switch_time"), d.switch_time).range(0.0, 2.0).unit("s").describe("How long the other gun takes to come up after a switch"))?,
        radius: kit.param_f32(ParamDef::f32(&p("projectile_radius"), d.radius).range(0.02, 0.5).unit("m").describe("The size of a ball (what it can hit)"))?,
        mark_time: kit.param_f32(ParamDef::f32(&p("mark_time"), d.mark_time).range(0.0, 30.0).unit("s").describe("How long a hit's mark stays"))?,
    })
}

impl GunTune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Guns {
        Guns {
            fire_interval: r.f32(self.fire_interval).max(0.03),
            magazine: r.f32(self.magazine).round().max(1.0) as u32,
            reload_time: r.f32(self.reload_time).max(0.0),
            range: r.f32(self.range),
            speed: r.f32(self.speed),
            drop: r.f32(self.drop),
            impulse: r.f32(self.impulse),
            kick: r.f32(self.kick),
            kick_return: r.f32(self.kick_return),
            base_spread: r.f32(self.base_spread),
            moving_spread: r.f32(self.moving_spread),
            fire_spread: r.f32(self.fire_spread),
            spread_settle: r.f32(self.spread_settle),
            max_spread: r.f32(self.max_spread),
            zoom: r.f32(self.zoom).max(1.0),
            sight_spread: r.f32(self.sight_spread),
            sight_time: r.f32(self.sight_time).max(0.01),
            switch_time: r.f32(self.switch_time).max(0.0),
            radius: r.f32(self.radius),
            mark_time: r.f32(self.mark_time),
        }
    }
}

/// What a ray or a flying ball met.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// How far along the line (m).
    pub t: f32,
    /// Where (for a ball: its centre as it touches).
    pub at: V3,
    /// The box it met (a free one or a fixed block); none: the ground.
    pub body: Option<usize>,
}

/// A stick's (x, y) as a direction on the ground for a player looking along
/// heading `yaw` (stick up is ahead, stick right is to its right), as in
/// First person.
pub fn steer(yaw: f32, x: f32, y: f32) -> [f32; 2] {
    let (fx, fz) = (sin(yaw), cos(yaw));
    [fx * -y - fz * x, fz * -y + fx * x]
}

/// The turn of a box `q` undone: marks are kept in a box's own space.
fn conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}

fn along(from: V3, dir: V3, t: f32) -> V3 {
    [from[0] + dir[0] * t, from[1] + dir[1] * t, from[2] + dir[2] * t]
}

fn unit(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-6 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}

/// The first box, block or ground a line from `from` along unit `dir` meets
/// within `range` metres, for a ray (`pad` 0) or a ball of radius `pad`. A
/// box the line starts inside is not met (the eye or a ball inside a box is
/// handled by its caller).
pub fn trace(bodies: &Bodies, from: V3, dir: V3, range: f32, pad: f32) -> Option<Hit> {
    let mut best = None;
    let mut reach = range;
    if let Some(g) = bodies.ground
        && dir[1] < -1e-6
    {
        let t = (g + pad - from[1]) / dir[1];
        if (0.0..=reach).contains(&t) {
            reach = t;
            best = Some(Hit { t, at: along(from, dir, t), body: None });
        }
    }
    for (i, b) in bodies.bodies.iter().enumerate() {
        if let Some(t) = ray_box(from, dir, reach, b, pad) {
            reach = t;
            best = Some(Hit { t, at: along(from, dir, t), body: Some(i) });
        }
    }
    best
}

/// A hit at `at` on `body` (none: the ground) by a shot going along unit
/// `dir`: a free box is pushed there with `impulse` (N s) along the shot,
/// so a hit high on a tall box tips it; a fixed block or the ground is left
/// as it is. The free box pushed, if any.
pub fn push(zone: &mut Zone, at: V3, body: Option<usize>, dir: V3, impulse: f32) -> Option<usize> {
    let free = body.filter(|&i| zone.bodies.bodies.get(i).is_some_and(|b| !b.is_fixed()))?;
    zone.bodies.apply_impulse(free, at, [dir[0] * impulse, dir[1] * impulse, dir[2] * impulse]);
    Some(free)
}

/// The way a shot leaves for a view at heading `yaw` and tilt `pitch`, moved
/// `right` and `up` radians inside its cone (a unit vector).
pub fn aim_dir(yaw: f32, pitch: f32, right: f32, up: f32) -> V3 {
    let (sy, cy, sp, cp) = (sin(yaw), cos(yaw), sin(pitch), cos(pitch));
    let f = [sy * cp, sp, cy * cp];
    // The view's right is -x looking along +z; its up leans back as it tilts.
    let r = [-cy, 0.0, sy];
    let u = [-sy * sp, cp, -cy * sp];
    unit([f[0] + r[0] * right + u[0] * up, f[1] + r[1] * right + u[1] * up, f[2] + r[2] * right + u[2] * up])
}

/// The spread's half angle now (radians): the base, the moving spread by
/// `moving` (0 still to 1 at walking speed or in the air) and the bloom,
/// held to the most there can be, then narrowed by the sight (`sight` 0 at
/// the hip to 1 down the sight).
pub fn spread(g: &Guns, moving: f32, bloom: f32, sight: f32) -> f32 {
    let open = (radians(g.base_spread) + radians(g.moving_spread) * moving.clamp(0.0, 1.0) + bloom).min(radians(g.max_spread));
    open * (1.0 + (g.sight_spread - 1.0) * sight.clamp(0.0, 1.0))
}

/// A ball in flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ball {
    pub pos: V3,
    pub vel: V3,
    pub age: f32,
}

/// One fixed step of a ball of radius `radius`: it falls by `drop` (m/s2),
/// moves on, and meets the first box, block or ground on its way. The hit
/// gives the point struck (the ball's front as it touches; its velocity is
/// then the way it was going); none: it flew on.
pub fn fly_ball(bodies: &Bodies, b: &mut Ball, drop: f32, radius: f32, dt: f32) -> Option<Hit> {
    b.vel[1] -= drop * dt;
    let seg = [b.vel[0] * dt, b.vel[1] * dt, b.vel[2] * dt];
    let len = (seg[0] * seg[0] + seg[1] * seg[1] + seg[2] * seg[2]).sqrt();
    let dir = unit(seg);
    // A box that moved onto it hits it where it is.
    let hit = match bodies.bodies.iter().position(|x| inside(b.pos, x, radius)) {
        Some(i) => Some(Hit { t: 0.0, at: b.pos, body: Some(i) }),
        None => trace(bodies, b.pos, dir, len, radius),
    };
    match hit {
        Some(h) => Some(Hit { at: along(h.at, dir, radius), ..h }),
        None => {
            b.pos = along(b.pos, seg, 1.0);
            b.age += dt;
            None
        }
    }
}

/// A hit's mark: on a free box it moves with the box (kept in its own
/// space), else it stays where it is in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mark {
    body: Option<usize>,
    at: V3,
    age: f32,
}

/// What the run counts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stats {
    pub hitscan_shots: u32,
    pub projectile_shots: u32,
    /// Hits on free boxes, and on fixed blocks and the ground.
    pub box_hits: u32,
    pub block_hits: u32,
    /// Pulls of the trigger on an empty magazine (nothing fired).
    pub dry: u32,
    pub reloads: u32,
    pub switches: u32,
    /// The most spread a shot left with (radians) and the highest kick.
    pub widest: f32,
    pub top_kick: f32,
}

/// This step's controls, from the player or the script.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Controls {
    walk: FootInput,
    /// The look's turn and its fall this step (radians).
    turn: f32,
    down: f32,
    fire: bool,
    aim: bool,
    reload: bool,
    switch: bool,
}

/// The starter's actions of its own.
#[derive(Debug, Clone, Copy)]
pub struct GunActions {
    pub fire: ActionId,
    pub aim: ActionId,
    pub reload: ActionId,
    pub switch: ActionId,
}

/// The starter's state.
pub struct Shooting {
    actions: FootActions,
    look: LookActions,
    gun_actions: GunActions,
    foot: FootTune,
    tune: GunTune,
    sens: F32Param,
    rate: F32Param,
    eye_height: F32Param,
    eye_ahead: F32Param,
    fov: F32Param,
    pub walker: Walker,
    /// The heading it looks along, and how far it looks up (radians).
    pub yaw: f32,
    pub tilt: f32,
    /// The kick on top of the tilt (radians): where it looks and shoots is
    /// `tilt + recoil`.
    pub recoil: f32,
    /// The spread shots added (radians), and the spread a shot leaves with
    /// now (radians, the half angle of the cone).
    pub bloom: f32,
    pub spread: f32,
    /// 0 at the hip to 1 down the sight.
    pub sight: f32,
    /// The rifle (hitscan) and the launcher (projectile).
    pub guns: [Gun; 2],
    /// The gun in hand (an index into `guns`).
    pub current: usize,
    /// Time until the gun in hand is up after a switch (s).
    pub ready: f32,
    pub balls: Vec<Ball>,
    pub stats: Stats,
    marks: Vec<Mark>,
    /// The last hitscan shot's line (from, to) and how long it still shows.
    tracer: Option<(V3, V3, f32)>,
    flash: f32,
    /// The mouse press that asked for the pointer lock: not a shot until the
    /// button is let go.
    swallow: bool,
    /// The magazines are filled from the parameters at the next step.
    fresh: bool,
    rng: Pcg32,
    vals: Guns,
    view: [f32; 3],
}

/// The touch layout: a move stick on the left; on the right a look pad, a
/// turn stick (the arrow keys) and the buttons, Fire the biggest; the pause
/// button. Every one on an action the keys or the mouse drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .stick(Stick::two_axis("turn", "look_x", "look_y").fixed().at(Anchor::TopRight, 19.0, 4.0).label("Turn"))
        .button(Button::hold("fire", "fire", "Fire").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("aim", "aim", "Aim").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 26.0, 6.0))
        .button(Button::tap("reload", "reload", "Reload").at(Anchor::BottomRight, 26.0, 23.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 43.0, 6.0))
        .button(Button::tap("switch", "switch", "Gun").at(Anchor::TopRight, 3.0, 16.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.shooting.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Shooting, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let look = look_actions(kit)?;
    let gun_actions = GunActions {
        fire: action(kit, ActionDef::button("fire", &["mouse:0", "pad:button:7"]), "Fire (held: one shot each fire interval).")?,
        aim: action(kit, ActionDef::button("aim", &["mouse:2", "pad:button:6"]), "Aim down the sight while held.")?,
        reload: action(kit, ActionDef::button("reload", &["key:KeyR", "pad:button:2"]), "Reload the gun in hand.")?,
        switch: action(kit, ActionDef::button("switch", &["key:KeyQ", "pad:button:3"]), "Switch between the hitscan gun and the projectile gun.")?,
    };
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.shooting");
    let q = |n: &str| format!("{p}.{n}");
    let d = Guns::default();
    Ok(Shooting {
        actions,
        look,
        gun_actions,
        foot: foot_tune(kit, &p, Foot::default())?,
        tune: gun_tune(kit, &p, d)?,
        sens: kit.param_f32(ParamDef::f32(&q("mouse_sens"), 0.12).range(0.01, 1.0).unit("deg/px").describe("Turn per pixel of mouse or look pad (at the hip; down the sight it is less by the zoom)"))?,
        rate: kit.param_f32(ParamDef::f32(&q("look_rate"), 120.0).range(10.0, 360.0).unit("deg/s").describe("Turn rate on the arrow keys, the pad's right stick and the turn stick"))?,
        eye_height: kit.param_f32(ParamDef::f32(&q("eye_height"), 1.62).range(0.5, 2.5).unit("m").describe("How high above its feet the eye is (where the shots leave from)"))?,
        eye_ahead: kit.param_f32(ParamDef::f32(&q("eye_ahead"), 0.25).range(0.0, 1.0).unit("m").describe("How far ahead of its middle the eye is (clear of its own head)"))?,
        fov: kit.param_f32(ParamDef::f32(&q("fov_y"), 70.0).range(20.0, 110.0).unit("deg").describe("The vertical field of view at the hip"))?,
        walker: Walker::at(START, 0.0),
        yaw: 0.0,
        tilt: 0.0,
        recoil: 0.0,
        bloom: 0.0,
        spread: radians(d.base_spread),
        sight: 0.0,
        guns: [Gun::new(Kind::Hitscan, d.magazine), Gun::new(Kind::Projectile, d.magazine)],
        current: 0,
        ready: 0.0,
        balls: Vec::new(),
        stats: Stats::default(),
        marks: Vec::new(),
        tracer: None,
        flash: 0.0,
        swallow: false,
        fresh: true,
        rng: Pcg32::seeded(SEED),
        vals: d,
        view: [1.62, 0.25, 70.0],
    })
}

/// One run of the script: the stick ahead, the look turning (degrees a
/// second; left and up are positive), the trigger and the sight held, and a
/// press of reload or switch (a run of one step).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    ahead: f32,
    turn: f32,
    tilt: f32,
    fire: bool,
    aim: bool,
    reload: bool,
    switch: bool,
}

const REST: Auto = Auto { ahead: 0.0, turn: 0.0, tilt: 0.0, fire: false, aim: false, reload: false, switch: false };
const FIRE: Auto = Auto { fire: true, ..REST };
const SIGHT: Auto = Auto { aim: true, ..REST };

/// The automatic run: walk forward 6 m, turn onto the tall box and fire the
/// hitscan gun at it until it tips, reload, switch to the projectile gun,
/// turn onto the stack of three, aim down the sight a little high (the balls
/// fall) and fire balls into it until it comes apart.
const SCRIPT: &[(u32, Auto)] = &[
    (30, REST),
    (90, Auto { ahead: 1.0, ..REST }),
    // Onto the tall box (18.4 degrees left), a little under level.
    (30, Auto { turn: 36.8, tilt: -3.6, ..REST }),
    (20, REST),
    (45, FIRE),
    (60, REST),
    (1, Auto { reload: true, ..REST }),
    (100, REST),
    (1, Auto { switch: true, ..REST }),
    // Onto the stack (to 39 degrees left), aimed above its top box: a ball
    // falls about 0.6 m on its way and strikes the box's upper half.
    (30, Auto { turn: 41.4, tilt: 22.4, ..REST }),
    (15, SIGHT),
    (40, Auto { aim: true, fire: true, ..REST }),
    (15, SIGHT),
    // Down onto its middle box, and again.
    (10, Auto { aim: true, tilt: -37.8, ..REST }),
    (40, Auto { aim: true, fire: true, ..REST }),
    (90, SIGHT),
    (30, REST),
];

impl Shooting {
    /// The eye: where the camera is and the shots leave from.
    pub fn eye(&self) -> V3 {
        let [height, ahead, _] = self.view;
        let w = self.walker.pos;
        [w[0] + sin(self.yaw) * ahead, w[1] + height, w[2] + cos(self.yaw) * ahead]
    }

    /// The gun in hand.
    pub fn gun(&self) -> &Gun {
        &self.guns[self.current.min(1)]
    }

    /// Where a ball leaves from: a little ahead of the eye, low and to the
    /// right at the hip, under the eye down the sight.
    fn muzzle(&self, eye: V3) -> V3 {
        let side = 0.1 * (1.0 - self.sight);
        let low = 0.08 - 0.04 * self.sight;
        let (sy, cy) = (sin(self.yaw), cos(self.yaw));
        [eye[0] + sy * 0.45 - cy * side, eye[1] - low, eye[2] + cy * 0.45 + sy * side]
    }

    /// The view's field of view now (degrees): narrowed by the sight.
    pub fn fov_now(&self) -> f32 {
        self.view[2] / (1.0 + (self.vals.zoom - 1.0) * self.sight)
    }

    fn controls(&mut self, s: &Step<'_>, sens: f32, rate: f32) -> Controls {
        if let Some(step) = s.auto {
            let a = script_at(SCRIPT, step).unwrap_or_default();
            return Controls {
                walk: FootInput { dir: steer(self.yaw, 0.0, -a.ahead), held: true, ..FootInput::default() },
                turn: radians(a.turn) * s.dt,
                down: radians(-a.tilt) * s.dt,
                fire: a.fire,
                aim: a.aim,
                reload: a.reload,
                switch: a.switch,
            };
        }
        let world: &World = s.world;
        // Down the sight the view is zoomed: it turns less for the same
        // mouse, so a pixel moves the aim the same share of the picture.
        let zoom = 1.0 + (self.vals.zoom - 1.0) * self.sight;
        let (turn, down) = self.look.turn(world, sens / zoom, rate / zoom, s.dt);
        let i = world.res::<Input>();
        let k = self.actions;
        let g = self.gun_actions;
        // The click that asks for the pointer lock is not a shot: the
        // trigger counts again once that button is let go.
        let touch = world.try_res::<TouchControls>().is_some_and(|t| t.active());
        let asking = world.try_res::<PointerLock>().is_some_and(|l| !l.wanted() && !l.is_locked() && !l.refused());
        if i.just_pressed(self.look.grab) && !touch && asking {
            self.swallow = true;
        }
        if !i.down(g.fire) {
            self.swallow = false;
        }
        Controls {
            walk: FootInput { dir: steer(self.yaw, i.value(k.move_x).clamp(-1.0, 1.0), i.value(k.move_y).clamp(-1.0, 1.0)), run: i.down(k.run), jump: i.just_pressed(k.jump), held: i.down(k.jump), air_jumps: 0 },
            turn,
            down,
            fire: i.down(g.fire) && !self.swallow,
            aim: i.down(g.aim),
            reload: i.just_pressed(g.reload),
            switch: i.just_pressed(g.switch),
        }
    }

    /// A hit: a free box is pushed at the point struck along `dir`; a fixed
    /// block or the ground is left as it is. Both keep a mark.
    fn strike(&mut self, zone: &mut Zone, at: V3, body: Option<usize>, dir: V3) {
        let free = push(zone, at, body, dir, self.vals.impulse);
        match free {
            Some(_) => self.stats.box_hits += 1,
            None => self.stats.block_hits += 1,
        }
        let mark_at = match free.and_then(|i| zone.bodies.bodies.get(i)) {
            Some(b) => rotate(conj(b.rot), [at[0] - b.pos[0], at[1] - b.pos[1], at[2] - b.pos[2]]),
            None => at,
        };
        if self.marks.len() >= MAX_MARKS {
            self.marks.remove(0);
        }
        self.marks.push(Mark { body: free, at: mark_at, age: 0.0 });
    }

    /// Fire the gun in hand once: a ray at once, or a ball on its way.
    fn shoot(&mut self, zone: &mut Zone) {
        let g = self.vals;
        // Where in the cone: a point spread evenly over the disc.
        let r = self.spread * self.rng.next_f32().sqrt();
        let a = core::f32::consts::TAU * self.rng.next_f32();
        let dir = aim_dir(self.yaw, self.tilt + self.recoil, r * cos(a), r * sin(a));
        let eye = self.eye();
        let muzzle = self.muzzle(eye);
        self.stats.widest = self.stats.widest.max(self.spread);
        let kind = self.gun().kind;
        match kind {
            Kind::Hitscan => {
                self.stats.hitscan_shots += 1;
                let hit = trace(&zone.bodies, eye, dir, g.range, 0.0);
                let end = hit.map_or(along(eye, dir, g.range), |h| h.at);
                if let Some(h) = hit {
                    self.strike(zone, h.at, h.body, dir);
                }
                self.tracer = Some((muzzle, end, TRACER_TIME));
            }
            Kind::Projectile => {
                self.stats.projectile_shots += 1;
                // Leaving the eye for the muzzle: something in between is hit there.
                let gap = [muzzle[0] - eye[0], muzzle[1] - eye[1], muzzle[2] - eye[2]];
                let len = (gap[0] * gap[0] + gap[1] * gap[1] + gap[2] * gap[2]).sqrt();
                match trace(&zone.bodies, eye, unit(gap), len, 0.0) {
                    Some(h) => self.strike(zone, h.at, h.body, dir),
                    None => {
                        if self.balls.len() >= MAX_BALLS {
                            self.balls.remove(0);
                        }
                        self.balls.push(Ball { pos: muzzle, vel: [dir[0] * g.speed, dir[1] * g.speed, dir[2] * g.speed], age: 0.0 });
                    }
                }
            }
        }
        self.recoil += radians(g.kick);
        self.stats.top_kick = self.stats.top_kick.max(self.recoil);
        self.bloom += radians(g.fire_spread);
        self.flash = FLASH_TIME;
        let gun = &mut self.guns[self.current.min(1)];
        gun.ammo = gun.ammo.saturating_sub(1);
        gun.cooldown += g.fire_interval;
    }

    /// One step of every ball: it falls, moves, and hits the first thing on
    /// its way.
    fn fly(&mut self, zone: &mut Zone, dt: f32) {
        let g = self.vals;
        let mut balls = core::mem::take(&mut self.balls);
        balls.retain_mut(|b| {
            if let Some(h) = fly_ball(&zone.bodies, b, g.drop, g.radius, dt) {
                self.strike(zone, h.at, h.body, unit(b.vel));
                return false;
            }
            let out = zone.half + 20.0;
            b.age < BALL_LIFE && b.pos[1] > -5.0 && b.pos[0].abs() < out && b.pos[2].abs() < out
        });
        self.balls = balls;
    }

    /// Draw the gun in hand in the camera's own space (the view model: it is
    /// never cut by a box the player stands against).
    fn draw_gun(&self, rw: &mut RenderWorld, paint: &Paint) {
        let s = self.sight * self.sight * (3.0 - 2.0 * self.sight);
        let gun = self.gun();
        let to = sighted(gun.kind);
        let mut at = [HIP[0] + (to[0] - HIP[0]) * s, HIP[1] + (to[1] - HIP[1]) * s, HIP[2] + (to[2] - HIP[2]) * s];
        // A reload dips and rolls it; a switch brings it up from below.
        let reload = if gun.reload > 0.0 && self.vals.reload_time > 0.0 { 1.0 - gun.reload / self.vals.reload_time } else { 0.0 };
        let dip = sin(core::f32::consts::PI * reload.clamp(0.0, 1.0));
        let up = if self.vals.switch_time > 0.0 { (self.ready / self.vals.switch_time).clamp(0.0, 1.0) } else { 0.0 };
        at[1] -= 0.12 * dip + 0.3 * up;
        // The kick lifts it and pushes it back.
        at[2] += 0.8 * self.recoil + 0.03 * self.flash / FLASH_TIME;
        let q = quat_mul(quat_axis_angle([1.0, 0.0, 0.0], 2.0 * self.recoil - 0.6 * up), quat_axis_angle([0.0, 0.0, 1.0], 0.5 * dip));
        let part = |rw: &mut RenderWorld, mesh: MeshId, local: V3, size: V3, grey: f32| {
            let r = rotate(q, local);
            let mut m = MeshInstance::new(mesh, [at[0] + r[0], at[1] + r[1], at[2] + r[2]]);
            m.rotation = q;
            m.scale = size;
            m.material = paint.material;
            m.color = paint.grey(grey);
            rw.draw_view_model(m);
        };
        let full = if self.vals.magazine > 0 { gun.ammo as f32 / self.vals.magazine as f32 } else { 0.0 };
        let muzzle_z = match gun.kind {
            Kind::Hitscan => {
                // A long thin rifle: receiver, barrel, stock, grip, a
                // magazine as long as the rounds left, a rear and a front sight.
                part(rw, MeshId::CUBE, [0.0, 0.0, 0.0], [0.05, 0.07, 0.3], BODY);
                part(rw, MeshId::CUBE, [0.0, 0.01, -0.26], [0.022, 0.022, 0.24], MARK);
                part(rw, MeshId::CUBE, [0.0, -0.015, 0.21], [0.045, 0.075, 0.14], BODY);
                part(rw, MeshId::CUBE, [0.0, -0.075, 0.08], [0.04, 0.09, 0.05], MARK);
                let h = 0.02 + 0.1 * full;
                part(rw, MeshId::CUBE, [0.0, -0.035 - h * 0.5, -0.04], [0.035, h, 0.06], FREE);
                part(rw, MeshId::CUBE, [0.0, 0.05, 0.06], [0.03, 0.03, 0.03], MARK);
                part(rw, MeshId::CUBE, [0.0, 0.045, -0.13], [0.008, 0.02, 0.01], MARK);
                -0.39
            }
            Kind::Projectile => {
                // A short fat launcher: body, a wide barrel, a drum, grip and
                // sight; the next ball shows in the muzzle while it has one.
                // (Its sight's top is at 0.0725: `sighted` holds it there.)
                part(rw, MeshId::CUBE, [0.0, 0.0, 0.0], [0.08, 0.09, 0.24], BODY);
                part(rw, MeshId::CUBE, [0.0, 0.01, -0.2], [0.06, 0.06, 0.18], MARK);
                part(rw, MeshId::SPHERE, [0.0, -0.06, -0.02], [0.1, 0.1, 0.1], FREE);
                part(rw, MeshId::CUBE, [0.0, -0.08, 0.09], [0.04, 0.09, 0.05], MARK);
                part(rw, MeshId::CUBE, [0.0, 0.06, 0.02], [0.02, 0.025, 0.06], MARK);
                if gun.ammo > 0 && gun.reload <= 0.0 {
                    let d = (self.vals.radius * 2.0).min(0.05);
                    part(rw, MeshId::SPHERE, [0.0, 0.01, -0.29], [d, d, d], BODY);
                }
                -0.3
            }
        };
        if self.flash > 0.0 {
            let k = 0.05 + 0.04 * self.flash / FLASH_TIME;
            part(rw, MeshId::SPHERE, [0.0, 0.01, muzzle_z - 0.03], [k, k, k], 0.95);
        }
    }

    /// The HUD: a crosshair at the middle, open as far as the spread reaches
    /// on the screen; the rounds left; a bar while it reloads.
    fn draw_hud(&self, rw: &mut RenderWorld) {
        let [w, h] = rw.viewport_css;
        if w < 1.0 || h < 1.0 {
            return;
        }
        let (cx, cy) = (w * 0.5, h * 0.5);
        let half = radians(self.fov_now() * 0.5);
        let tan = |a: f32| sin(a) / cos(a).max(1e-4);
        let gap = 3.0 + tan(self.spread) / tan(half).max(1e-4) * h * 0.5;
        let grey = |v: f32, a: f32| [v, v, v, a];
        let mut quad = |x: f32, y: f32, sw: f32, sh: f32, c: u16, color: [f32; 4], layer: i16| rw.draw_sprite(Sprite { pos: [x, y], size: [sw, sh], rotation: 0.0, cell: c, color, layer });
        let (len, thick) = (9.0, 2.0);
        for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let (x, y) = (cx + dx * (gap + len * 0.5), cy + dy * (gap + len * 0.5));
            let (sw, sh) = if dx != 0.0 { (len, thick) } else { (thick, len) };
            quad(x, y, sw + 2.0, sh + 2.0, cell::SQUARE, grey(0.05, 0.5), HUD_LAYER);
            quad(x, y, sw, sh, cell::SQUARE, grey(HUD_GREY, 0.9), HUD_LAYER + 1);
        }
        quad(cx, cy, 2.0, 2.0, cell::SQUARE, grey(HUD_GREY, 0.9), HUD_LAYER + 1);
        // The rounds: thin bars for the rifle, balls for the launcher; spent
        // ones dim.
        let gun = self.gun();
        let n = self.vals.magazine.min(40);
        let (pip, c) = match gun.kind {
            Kind::Hitscan => ([4.0, 12.0], cell::SQUARE),
            Kind::Projectile => ([9.0, 9.0], cell::CIRCLE),
        };
        let step = pip[0] + 3.0;
        let x0 = cx - step * (n as f32 - 1.0) * 0.5;
        let y = h - 34.0;
        for k in 0..n {
            let v = if k < gun.ammo { grey(HUD_GREY, 0.9) } else { grey(0.3, 0.6) };
            quad(x0 + k as f32 * step, y, pip[0], pip[1], c, v, HUD_LAYER + 1);
        }
        if gun.reload > 0.0 && self.vals.reload_time > 0.0 {
            let share = (1.0 - gun.reload / self.vals.reload_time).clamp(0.0, 1.0);
            let bw = (step * n as f32).max(60.0);
            quad(cx, y + 14.0, bw, 4.0, cell::SQUARE, grey(0.05, 0.6), HUD_LAYER);
            quad(cx - bw * 0.5 + bw * share * 0.5, y + 14.0, bw * share, 4.0, cell::SQUARE, grey(HUD_GREY, 0.9), HUD_LAYER + 1);
        }
    }
}

/// A thin grey line from `a` to `b` (a stretched box).
fn line(rw: &mut RenderWorld, paint: &Paint, a: V3, b: V3, width: f32, grey: f32) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
    let len = (flat * flat + d[1] * d[1]).sqrt();
    if len < 1e-3 {
        return;
    }
    let f = Frame::tilted([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5], atan2(d[0], d[2]), atan2(d[1], flat), 0.0);
    f.part(rw, paint, MeshId::CUBE, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [width, width, len], grey);
}

impl Mechanic for Shooting {
    fn id(&self) -> &'static str {
        "shooting"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.yaw = 0.0;
        self.tilt = 0.0;
        self.recoil = 0.0;
        self.bloom = 0.0;
        self.spread = radians(self.vals.base_spread);
        self.sight = 0.0;
        self.guns = [Gun::new(Kind::Hitscan, self.vals.magazine), Gun::new(Kind::Projectile, self.vals.magazine)];
        self.current = 0;
        self.ready = 0.0;
        self.balls.clear();
        self.marks.clear();
        self.tracer = None;
        self.flash = 0.0;
        self.swallow = false;
        self.fresh = true;
        self.stats = Stats::default();
        self.rng = Pcg32::seeded(SEED);
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, sens, rate) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = [r.f32(self.eye_height), r.f32(self.eye_ahead), r.f32(self.fov)];
            self.vals = self.tune.values(&r);
            (self.foot.values(&r), r.f32(self.sens), r.f32(self.rate))
        };
        let g = self.vals;
        let dt = s.dt;
        if self.fresh {
            self.fresh = false;
            for gun in &mut self.guns {
                gun.ammo = g.magazine;
            }
        }
        // A smaller magazine set live holds no more than it can.
        for gun in &mut self.guns {
            gun.ammo = gun.ammo.min(g.magazine);
        }
        let c = self.controls(s, sens, rate);
        // Look first, then move the way it looks.
        self.yaw = wrap(self.yaw + c.turn);
        let limit = radians(TILT_LIMIT);
        self.tilt = (self.tilt - c.down).clamp(-limit, limit);
        self.walker.step(s.zone, &c.walk, &t, dt);
        self.walker.yaw = self.yaw;
        // The clocks: the kick settles, the sight comes up or goes down, the
        // other gun comes up, a reload runs on.
        self.recoil = (self.recoil - radians(g.kick_return) * dt).max(0.0);
        self.bloom = (self.bloom - radians(g.spread_settle) * dt).max(0.0);
        let to = if c.aim { 1.0 } else { 0.0 };
        let k = dt / g.sight_time;
        self.sight = if self.sight < to { (self.sight + k).min(to) } else { (self.sight - k).max(to) };
        self.ready = (self.ready - dt).max(0.0);
        for gun in &mut self.guns {
            if gun.cooldown > 0.0 {
                gun.cooldown -= dt;
            }
        }
        let gun = &mut self.guns[self.current.min(1)];
        if gun.reload > 0.0 {
            gun.reload -= dt;
            if gun.reload <= 0.0 {
                gun.reload = 0.0;
                gun.ammo = g.magazine;
                self.stats.reloads += 1;
            }
        }
        if c.switch {
            // The gun put away drops its reload; the other comes up.
            self.guns[self.current.min(1)].reload = 0.0;
            self.current = 1 - self.current.min(1);
            self.ready = g.switch_time;
            self.stats.switches += 1;
        }
        let gun = &mut self.guns[self.current.min(1)];
        if c.reload && gun.ammo < g.magazine && gun.reload <= 0.0 && self.ready <= 0.0 {
            if g.reload_time > 0.0 {
                gun.reload = g.reload_time;
            } else {
                gun.ammo = g.magazine;
                self.stats.reloads += 1;
            }
        }
        // The spread a shot leaves with: moving opens it (all the way at
        // walking speed, and in the air), shots add to it.
        let moving = if self.walker.grounded { self.walker.speed() / t.walk.max(0.1) } else { 1.0 };
        self.spread = spread(&g, moving, self.bloom, self.sight);
        let gun = *self.gun();
        if c.fire && gun.cooldown <= 0.0 && gun.reload <= 0.0 && self.ready <= 0.0 {
            if gun.ammo > 0 {
                self.shoot(s.zone);
            } else {
                // An empty magazine fires nothing: one dry pull per interval held.
                self.stats.dry += 1;
                self.guns[self.current.min(1)].cooldown += g.fire_interval;
            }
        }
        self.fly(s.zone, dt);
        // The marks fade, the shot's line and the flash go.
        self.marks.retain_mut(|m| {
            m.age += dt;
            m.age < g.mark_time
        });
        if let Some((_, _, left)) = &mut self.tracer {
            *left -= dt;
            if *left <= 0.0 {
                self.tracer = None;
            }
        }
        self.flash = (self.flash - dt).max(0.0);
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        let eye = self.eye();
        let pitch = self.tilt + self.recoil;
        let flat = cos(pitch);
        let target = [eye[0] + sin(self.yaw) * flat, eye[1] + sin(pitch), eye[2] + cos(self.yaw) * flat];
        d.rw.camera = CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg: self.fov_now() };
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        // The balls in flight.
        let r = self.vals.radius * 2.0;
        for b in &self.balls {
            let mut m = MeshInstance::new(MeshId::SPHERE, b.pos);
            m.scale = [r, r, r];
            m.material = d.paint.material;
            m.color = d.paint.grey(BODY);
            d.rw.draw_mesh(m);
        }
        // The marks of hits, riding on the free boxes they struck.
        for mk in &self.marks {
            let at = match mk.body.and_then(|i| d.zone.bodies.bodies.get(i)) {
                Some(b) => {
                    let o = rotate(b.rot, mk.at);
                    [b.pos[0] + o[0], b.pos[1] + o[1], b.pos[2] + o[2]]
                }
                None => mk.at,
            };
            let size = 0.07 * (1.0 - mk.age / self.vals.mark_time.max(0.01)).clamp(0.3, 1.0);
            let mut m = MeshInstance::new(MeshId::LOW_SPHERE, at);
            m.scale = [size, size, size];
            m.material = d.paint.material;
            m.color = d.paint.grey(MARK);
            d.rw.draw_mesh(m);
        }
        if let Some((a, b, _)) = self.tracer {
            line(d.rw, &d.paint, a, b, 0.012, 0.9);
        }
        self.draw_gun(d.rw, &d.paint);
        self.draw_hud(d.rw);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let s = &self.stats;
        vec![
            ("hitscan_shots", s.hitscan_shots as f32),
            ("projectile_shots", s.projectile_shots as f32),
            ("box_hits", s.box_hits as f32),
            ("block_hits", s.block_hits as f32),
            ("dry_pulls", s.dry as f32),
            ("reloads", s.reloads as f32),
            ("switches", s.switches as f32),
            ("gun", self.current as f32),
            ("ammo_hitscan", self.guns[0].ammo as f32),
            ("ammo_projectile", self.guns[1].ammo as f32),
            ("widest_spread_deg", s.widest.to_degrees()),
            ("top_kick_deg", s.top_kick.to_degrees()),
            ("kick_deg", self.recoil.to_degrees()),
            ("spread_deg", self.spread.to_degrees()),
            ("sight", self.sight),
            ("reloading", f32::from(u8::from(self.gun().reload > 0.0))),
            ("heading", self.yaw),
            ("tilt", self.tilt),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_physics::bodies::Body;

    fn zone() -> Bodies {
        let mut b = Bodies::new();
        b.ground = Some(0.0);
        // A fixed block 10 m ahead, a free box 5 m ahead in front of it.
        b.add(Body::fixed([0.0, 1.0, 10.0], [2.0, 1.0, 0.5]));
        b.add(Body::dynamic([0.0, 0.5, 5.0], [0.5, 0.5, 0.5], 12.0));
        b
    }

    #[test]
    fn a_ray_hits_the_first_thing_on_its_line() {
        let b = zone();
        let ahead = [0.0, 0.0, 1.0];
        // The free box in front is met first, at its near face.
        let h = trace(&b, [0.0, 0.5, 0.0], ahead, 80.0, 0.0).unwrap();
        assert_eq!(h.body, Some(1));
        assert!((h.t - 4.5).abs() < 1e-5, "{h:?}");
        // Over the box: the fixed block behind it.
        let h = trace(&b, [0.0, 1.5, 0.0], ahead, 80.0, 0.0).unwrap();
        assert_eq!(h.body, Some(0));
        assert!((h.t - 9.5).abs() < 1e-5, "{h:?}");
        // Short of it: nothing; pointing down: the ground.
        assert_eq!(trace(&b, [0.0, 1.5, 0.0], ahead, 9.0, 0.0), None);
        let down = unit([0.0, -1.0, 1.0]);
        let h = trace(&b, [0.0, 1.5, 0.0], down, 80.0, 0.0).unwrap();
        assert!(h.body.is_none() && h.at[1].abs() < 1e-5 && (h.at[2] - 1.5).abs() < 1e-4, "{h:?}");
        // A ball of radius 0.1 meets the box 0.1 m sooner, and the ground 0.1 m up.
        let h = trace(&b, [0.0, 0.5, 0.0], ahead, 80.0, 0.1).unwrap();
        assert!((h.t - 4.4).abs() < 1e-5, "{h:?}");
        let h = trace(&b, [3.0, 1.5, 0.0], down, 80.0, 0.1).unwrap();
        assert!(h.body.is_none() && (h.at[1] - 0.1).abs() < 1e-5, "{h:?}");
    }

    #[test]
    fn the_aim_is_the_view_and_the_cone_turns_it_right_and_up() {
        let f = aim_dir(0.0, 0.0, 0.0, 0.0);
        assert!(f[0].abs() < 1e-6 && f[1].abs() < 1e-6 && (f[2] - 1.0).abs() < 1e-6, "{f:?}");
        // Right of the view looking along +z is -x; up is +y.
        let r = aim_dir(0.0, 0.0, 0.1, 0.0);
        assert!(r[0] < -0.09 && r[1].abs() < 1e-6, "{r:?}");
        let u = aim_dir(0.0, 0.0, 0.0, 0.1);
        assert!(u[1] > 0.09 && u[0].abs() < 1e-6, "{u:?}");
        // A quarter turn left (+x), tilted up 30 degrees.
        let t = aim_dir(core::f32::consts::FRAC_PI_2, radians(30.0), 0.0, 0.0);
        assert!((t[0] - 0.866).abs() < 1e-3 && (t[1] - 0.5).abs() < 1e-3 && t[2].abs() < 1e-3, "{t:?}");
        // The way a box's turn is undone puts a point back.
        let q = quat_axis_angle([0.0, 1.0, 0.0], 0.7);
        let p = rotate(conj(q), rotate(q, [0.3, 0.2, -0.1]));
        assert!((p[0] - 0.3).abs() < 1e-5 && (p[1] - 0.2).abs() < 1e-5 && (p[2] + 0.1).abs() < 1e-5, "{p:?}");
    }

    #[test]
    fn a_hit_pushes_a_free_box_where_it_is_struck_and_leaves_a_fixed_block_as_it_is() {
        const DT: f32 = 1.0 / 60.0;
        let mut z = Zone::new(crate::zone::Scene::Shared);
        let step = z.bodies.bodies.iter().position(|b| b.is_fixed() && (b.pos[0] - 9.0).abs() < 0.01).unwrap();
        let tall = z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8).unwrap();
        let block = z.bodies.bodies[step];
        // A step and the ground are hit, and nothing moves.
        assert_eq!(push(&mut z, [7.5, 0.1, -1.0], Some(step), [1.0, 0.0, 0.0], 40.0), None);
        assert_eq!(push(&mut z, [3.0, 0.0, 3.0], None, [0.0, -1.0, 0.0], 40.0), None);
        // Two shots high on the tall box, a fire interval apart: it tips away from them.
        let d = Guns::default();
        assert_eq!(push(&mut z, [0.0, 1.5, 4.75], Some(tall), [0.0, 0.0, 1.0], d.impulse), Some(tall));
        for _ in 0..9 {
            z.step(DT);
        }
        let face = z.bodies.bodies[tall].pos[2] - 0.25;
        assert_eq!(push(&mut z, [0.0, 1.5, face], Some(tall), [0.0, 0.0, 1.0], d.impulse), Some(tall));
        for _ in 0..180 {
            z.step(DT);
        }
        assert_eq!((z.bodies.bodies[step].pos, z.bodies.bodies[step].rot), (block.pos, block.rot), "the step is where it was");
        assert_eq!(z.knocked(), 1, "the tall box tipped");
        assert!(z.bodies.bodies[tall].pos[2] > 5.5, "away from the shots, along +z: {:?}", z.bodies.bodies[tall].pos);
    }

    #[test]
    fn a_ball_flies_at_its_speed_falls_by_its_drop_and_hits_what_it_reaches() {
        const DT: f32 = 1.0 / 60.0;
        let g = Guns::default();
        let shoot = |drop: f32, bodies: &Bodies| {
            let mut b = Ball { pos: [0.0, 1.62, 0.0], vel: [0.0, 0.0, g.speed], age: 0.0 };
            for _ in 0..600 {
                if let Some(h) = fly_ball(bodies, &mut b, drop, g.radius, DT) {
                    return (h, b);
                }
            }
            panic!("it never came down: {b:?}");
        };
        // Over open ground it falls 1.53 m (to its radius) in about 0.56 s at
        // 9.81 m/s2, so it comes down about 16.8 m out, still at its speed ahead.
        let mut open = Bodies::new();
        open.ground = Some(0.0);
        let (h, b) = shoot(g.drop, &open);
        assert!(h.body.is_none() && (h.at[2] - 16.8).abs() < 0.6, "{h:?}");
        assert!((b.vel[2] - g.speed).abs() < 1e-4 && b.vel[1] < -5.0, "{b:?}");
        // More drop, nearer; no drop, it flies level into the fixed block.
        let (near, _) = shoot(g.drop * 4.0, &open);
        assert!(near.at[2] < h.at[2] * 0.6, "{near:?}");
        let (flat, b) = shoot(0.0, &zone());
        assert_eq!(flat.body, Some(0));
        assert!((flat.at[2] - 9.5).abs() < 1e-3 && (b.pos[1] - 1.62).abs() < 1e-6, "{flat:?}");
        // Lower, it meets the free box in front first, at the point it strikes.
        let mut b = Ball { pos: [0.0, 0.5, 0.0], vel: [0.0, 0.0, g.speed], age: 0.0 };
        let hit = (0..60).find_map(|_| fly_ball(&zone(), &mut b, 0.0, g.radius, DT)).unwrap();
        assert!(hit.body == Some(1) && (hit.at[2] - 4.5).abs() < 1e-3, "{hit:?}");
    }

    #[test]
    fn spread_grows_moving_and_firing_and_narrows_down_the_sight() {
        let g = Guns::default();
        let still = spread(&g, 0.0, 0.0, 0.0);
        assert!((still - radians(g.base_spread)).abs() < 1e-6);
        let walking = spread(&g, 1.0, 0.0, 0.0);
        assert!((walking - radians(g.base_spread + g.moving_spread)).abs() < 1e-6);
        let firing = spread(&g, 0.0, radians(1.0), 0.0);
        assert!(firing > still);
        // Never past the most there can be, and down the sight its share of that.
        assert!((spread(&g, 1.0, 1.0, 0.0) - radians(g.max_spread)).abs() < 1e-6);
        assert!((spread(&g, 1.0, 0.0, 1.0) - walking * g.sight_spread).abs() < 1e-6);
    }
}
