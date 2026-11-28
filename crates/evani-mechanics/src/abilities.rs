//! Abilities: cast abilities from four slots, each with its cooldown and its
//! cost from a mana pool: a bolt, a blast, a dash and a shield. The start of
//! a hero or action-RPG game.
//!
//! * The slots are data ([`Ability`], [`LOADOUT`]): which ability each one
//!   casts, its name and its starting cooldown and cost. Each cooldown and
//!   cost is then a parameter (`<prefix>.abilities.<id>_cooldown`,
//!   `<id>_cost`); a game hands its own four to [`build_loadout`] (two bolts
//!   and no shield, say) and its keys and touch buttons follow.
//! * 1 2 3 4 (or the four ability buttons) cast slots 1 to 4. A slot cannot
//!   be cast while it cools down, without the mana for it, or while another
//!   cast or a dash is under way ([`Refused`]); a cast takes its mana and
//!   starts its cooldown at once. Mana refills over time up to its maximum.
//! * Every cast has a short cast time before its effect; meanwhile the
//!   biped keeps moving, at a share of its speed (`cast_move`). The effect
//!   goes where the biped aims when the cast ends.
//! * The bolt ([`Bolt`], [`fly`]) flies from the biped's chest toward the
//!   aim point, level, until it hits a box or block or has flown its range;
//!   a free box it hits is pushed at the point struck, along its flight.
//! * The blast ([`blast`]) goes off round the aim point (brought within its
//!   reach of the biped): every free box whose middle is within its radius
//!   is pushed outwards from that point, and a little up.
//! * The dash moves the biped fast toward the aim for its distance, or until
//!   something stops it; the stick is not read while it lasts.
//! * The shield lasts a short time in which pushes and hits are ignored: it
//!   is a sphere round the biped ([`REACH`]) as heavy as a wall, so what
//!   runs into it stops against it and what it walks into gives way, and
//!   nothing pushes the biped back; a hit does nothing
//!   ([`Abilities::take_hit`]: a game hands its enemies' hits to it).
//!   Without it, a free box that runs into the biped faster than the hit
//!   speed is a hit and shoves it away.
//! * The camera is the Top-down camera ([`crate::camera::TopDown`]); the aim
//!   point is under the mouse pointer once it moves, or ahead of the biped
//!   where the right stick (the arrow keys) points; the biped faces it. The
//!   bar at the top of the picture shows each slot's cooldown as a grey bar
//!   (light: ready; dark: cooling or short of mana; slot 1 to 4 from the
//!   left, marked by one to four pips), the cast under way under its slot,
//!   and the mana under all four.
//!
//! Not in it (the catalogue): levels, skill trees, enemies or items. The
//! walking is [`crate::foot`] (no jump); everything here is the fixed step
//! and `+ - * /`, `sqrt` and the engine's own sin, cos and atan2, so a run is
//! the same every time.

use core::f32::consts::{FRAC_1_SQRT_2, TAU};

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchControls, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Bodies, V3};
use evani_physics::collide::trig::{atan2, cos, sin};
use evani_render::atlas::cell;
use evani_render::{MeshId, MeshInstance, RenderWorld, Sprite};

use crate::camera::{TopDown, TopDownTune, action, by_picture, ground_under, inside, ray_box, top_down_tune, wrap};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::{BODY, FIXED, MARK, Zone, mark};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: the low wide box ahead and to its left in the
/// picture, the tall box beyond it, the row of cubes up and to the right.
pub const START: V3 = [-3.0, 0.0, -7.0];

/// How many slots the bar has.
pub const SLOT_COUNT: usize = 4;

/// What an ability does when its cast ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A projectile that flies toward the aim and pushes what it hits.
    Bolt,
    /// An area round the aim point that pushes every free box in it outwards.
    Blast,
    /// A fast move toward the aim.
    Dash,
    /// A short time in which pushes and hits are ignored.
    Shield,
}

/// One slot's ability, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ability {
    /// Names its parameters (`<id>_cooldown`, `<id>_cost`); unique in a loadout.
    pub id: &'static str,
    /// Its touch button's word.
    pub name: &'static str,
    pub kind: Kind,
    /// The wait from one cast to the next (s), and the mana a cast takes:
    /// the parameters' starting values.
    pub cooldown: f32,
    pub cost: f32,
}

/// The four slots this starter has, 1 to 4.
pub const LOADOUT: [Ability; SLOT_COUNT] = [
    Ability { id: "bolt", name: "Bolt", kind: Kind::Bolt, cooldown: 0.7, cost: 12.0 },
    Ability { id: "blast", name: "Blast", kind: Kind::Blast, cooldown: 4.0, cost: 30.0 },
    Ability { id: "dash", name: "Dash", kind: Kind::Dash, cooldown: 2.5, cost: 15.0 },
    Ability { id: "shield", name: "Shield", kind: Kind::Shield, cooldown: 8.0, cost: 25.0 },
];

/// Each slot's action and what drives it: a number key and a pad button.
const SLOT_ACTIONS: [(&str, [&str; 2]); SLOT_COUNT] = [("cast_1", ["key:Digit1", "pad:button:2"]), ("cast_2", ["key:Digit2", "pad:button:3"]), ("cast_3", ["key:Digit3", "pad:button:0"]), ("cast_4", ["key:Digit4", "pad:button:1"])];

/// Where each slot's touch button sits (vmin from the bottom right corner),
/// above the aim stick's place.
const SLOT_BUTTONS: [(f32, f32); SLOT_COUNT] = [(4.0, 38.0), (24.0, 40.0), (4.0, 58.0), (24.0, 60.0)];

/// The casting rules now: each slot's ability, cooldown and cost, the cast
/// time and the mana pool.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Book {
    pub kinds: [Kind; SLOT_COUNT],
    /// Each slot's cooldown (s) and cost (mana).
    pub cooldown: [f32; SLOT_COUNT],
    pub cost: [f32; SLOT_COUNT],
    /// From the press to the effect (s).
    pub cast_time: f32,
    pub mana_max: f32,
    /// Mana back per second.
    pub mana_refill: f32,
}

impl Book {
    /// The rules of a loadout at its starting values, with `cast_time`,
    /// `mana_max` and `mana_refill`.
    pub fn of(loadout: &[Ability; SLOT_COUNT], cast_time: f32, mana_max: f32, mana_refill: f32) -> Self {
        Self { kinds: loadout.map(|a| a.kind), cooldown: loadout.map(|a| a.cooldown), cost: loadout.map(|a| a.cost), cast_time, mana_max, mana_refill }
    }
}

/// What the effects do now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Power {
    /// The biped's speed while it casts, as a share of its speed.
    pub cast_move: f32,
    /// The bolt: speed (m/s), push (N s), range (m) and radius (m).
    pub bolt_speed: f32,
    pub bolt_impulse: f32,
    pub bolt_range: f32,
    pub bolt_radius: f32,
    /// The blast: radius (m), push (N s) and how far from the biped it can
    /// go off (m).
    pub blast_radius: f32,
    pub blast_impulse: f32,
    pub blast_reach: f32,
    /// The dash: distance (m) and speed (m/s).
    pub dash_distance: f32,
    pub dash_speed: f32,
    /// How long the shield lasts (s).
    pub shield_time: f32,
    /// A free box closing on the biped faster than this is a hit (m/s), and
    /// a hit taken shoves the biped away at this speed (m/s).
    pub hit_speed: f32,
    pub hit_push: f32,
}

impl Default for Power {
    fn default() -> Self {
        Self { cast_move: 0.4, bolt_speed: 18.0, bolt_impulse: 9.5, bolt_range: 14.0, bolt_radius: 0.15, blast_radius: 2.5, blast_impulse: 40.0, blast_reach: 8.0, dash_distance: 5.0, dash_speed: 16.0, shield_time: 2.0, hit_speed: 3.0, hit_push: 4.0 }
    }
}

/// Why a press cast nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Another cast, or a dash, is under way.
    Busy,
    /// The slot is cooling down.
    Cooling,
    /// Not enough mana for it.
    NoMana,
}

/// A cast under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cast {
    pub slot: usize,
    /// Seconds to its effect.
    pub left: f32,
}

/// Time left under this counts as none: `n` steps of 1/60 s add up to a
/// little over or under `n / 60`.
const EPS: f32 = 1e-4;

/// The mana pool, the cooldowns and the cast under way. Pure: no world, no
/// zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caster {
    pub mana: f32,
    /// Seconds until each slot may be cast again.
    pub cooldown: [f32; SLOT_COUNT],
    pub cast: Option<Cast>,
}

impl Caster {
    /// Full of mana, every slot ready.
    pub fn new(mana: f32) -> Self {
        Self { mana, cooldown: [0.0; SLOT_COUNT], cast: None }
    }

    /// Whether `slot` may be cast now (`busy`: the biped is dashing).
    pub fn ready(&self, slot: usize, book: &Book, busy: bool) -> Result<(), Refused> {
        if busy || self.cast.is_some() {
            return Err(Refused::Busy);
        }
        if self.cooldown.get(slot).is_some_and(|c| *c > EPS) {
            return Err(Refused::Cooling);
        }
        if self.mana + EPS < book.cost.get(slot).copied().unwrap_or(f32::MAX) {
            return Err(Refused::NoMana);
        }
        Ok(())
    }

    /// The slot's button went down: start its cast, taking its mana and
    /// starting its cooldown, or say why not.
    pub fn press(&mut self, slot: usize, book: &Book, busy: bool) -> Result<(), Refused> {
        self.ready(slot, book, busy)?;
        self.mana = (self.mana - book.cost[slot]).max(0.0);
        self.cooldown[slot] = book.cooldown[slot];
        self.cast = Some(Cast { slot, left: book.cast_time });
        Ok(())
    }

    /// One fixed step: mana refills, cooldowns run down, the cast counts
    /// down. The slot whose effect happens now, if any.
    pub fn tick(&mut self, book: &Book, dt: f32) -> Option<usize> {
        self.mana = (self.mana + book.mana_refill * dt).min(book.mana_max);
        for c in &mut self.cooldown {
            *c = (*c - dt).max(0.0);
        }
        let c = self.cast.as_mut()?;
        c.left -= dt;
        if c.left > EPS {
            return None;
        }
        let slot = c.slot;
        self.cast = None;
        Some(slot)
    }

    /// How far each slot is from ready (0 cooling just begun to 1 ready).
    pub fn readiness(&self, book: &Book) -> [f32; SLOT_COUNT] {
        core::array::from_fn(|k| if book.cooldown[k] > EPS { 1.0 - (self.cooldown[k] / book.cooldown[k]).clamp(0.0, 1.0) } else { 1.0 })
    }
}

/// A bolt in flight: level, at the height it left from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bolt {
    pub pos: V3,
    /// The way it flies (a unit vector).
    pub dir: V3,
    /// How far it has flown (m).
    pub flown: f32,
}

/// A bolt's hit: where it struck (its front as it touches) and the box or
/// block it met.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltHit {
    pub at: V3,
    pub body: usize,
}

/// One fixed step of a bolt of radius `radius` at `speed`: it moves on and
/// meets the first box or block on its way. The hit ends it; none: it flew
/// on.
pub fn fly(bodies: &Bodies, b: &mut Bolt, speed: f32, radius: f32, dt: f32) -> Option<BoltHit> {
    let len = speed * dt;
    let front = |at: V3, t: f32| [at[0] + b.dir[0] * t, at[1] + b.dir[1] * t, at[2] + b.dir[2] * t];
    // A box that moved onto it is hit where the bolt is.
    if let Some(i) = bodies.bodies.iter().position(|x| inside(b.pos, x, radius)) {
        return Some(BoltHit { at: front(b.pos, radius), body: i });
    }
    let mut best: Option<(f32, usize)> = None;
    for (i, x) in bodies.bodies.iter().enumerate() {
        if let Some(t) = ray_box(b.pos, b.dir, best.map_or(len, |h| h.0), x, radius) {
            best = Some((t, i));
        }
    }
    match best {
        Some((t, i)) => Some(BoltHit { at: front(b.pos, t + radius), body: i }),
        None => {
            b.pos = front(b.pos, len);
            b.flown += len;
            None
        }
    }
}

/// How far above a box's middle a blast pushes it, as a share of its half
/// height (above the middle, so a cube tumbles over instead of sliding).
const BLAST_HIGH: f32 = 0.5;
/// How much the blast's push leans up from level.
const BLAST_LIFT: f32 = 0.35;

/// A blast at `at` (on the floor) of `radius`: every free box whose middle is
/// within it is pushed with `impulse` outwards from `at`, and a little up
/// (one straight over it, straight up). The boxes pushed.
pub fn blast(zone: &mut Zone, at: V3, radius: f32, impulse: f32) -> u32 {
    let mut pushed = 0;
    for i in 0..zone.bodies.bodies.len() {
        let b = zone.bodies.bodies[i];
        if b.is_fixed() {
            continue;
        }
        let d = [b.pos[0] - at[0], b.pos[1] - at[1], b.pos[2] - at[2]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > radius * radius {
            continue;
        }
        let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
        let out = if flat > 1e-3 { [d[0] / flat, BLAST_LIFT, d[2] / flat] } else { [0.0, 1.0, 0.0] };
        let l = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
        let j = [out[0] / l * impulse, out[1] / l * impulse, out[2] / l * impulse];
        zone.bodies.apply_impulse(i, [b.pos[0], b.pos[1] + b.half[1] * BLAST_HIGH, b.pos[2]], j);
        pushed += 1;
    }
    pushed
}

/// A dash under way: the way it goes (x, z), and the distance left (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashRun {
    pub dir: [f32; 2],
    pub left: f32,
}

/// The biped's weight against what it walks into while the shield lasts
/// (kg): so much that nothing it pushes pushes it back.
pub const SHIELD_MASS: f32 = 1.0e5;
/// The bolt leaves this high (m), this far ahead of the biped's middle (m).
pub const BOLT_Y: f32 = 1.2;
pub const BOLT_AHEAD: f32 = 0.6;
/// The most bolts in flight; the oldest go first.
const MAX_BOLTS: usize = 8;
/// The biped's middle is this high (m). A free box this near it (m) can hit
/// it, and not the same box again for this many steps; the shield is a
/// sphere this big round it.
pub const MIDDLE_Y: f32 = 0.85;
pub const REACH: f32 = 0.7;
const HIT_AGAIN: u32 = 30;
/// How long a blast is shown on the ground (s).
const BLAST_SHOW: f32 = 0.35;
/// The aim point with no pointer and no stick yet: this far ahead (m).
const AHEAD: f32 = 4.0;

/// What the aim follows in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AimBy {
    /// Nothing yet, or the stick let go: ahead of the biped.
    #[default]
    Ahead,
    /// The mouse pointer: the ground under it, found again every step, so
    /// the aim stays under a pointer held still while the biped and the
    /// camera move.
    Pointer,
    /// The right stick, while it is pushed.
    Stick,
}

/// The aim after one step of play: the stick while it is pushed; the ground
/// under the pointer once it has moved (and every step after, until the
/// stick takes over); back to ahead of the biped when the stick is let go,
/// so the next cast does not go to a spot it has walked past.
pub fn aim_step(by: AimBy, aim: Option<[f32; 2]>, stick: Option<[f32; 2]>, pointer_moved: bool, under_pointer: Option<[f32; 2]>) -> (AimBy, Option<[f32; 2]>) {
    if let Some(s) = stick {
        return (AimBy::Stick, Some(s));
    }
    let by = match by {
        _ if pointer_moved => AimBy::Pointer,
        AimBy::Stick => return (AimBy::Ahead, None),
        other => other,
    };
    match (by, under_pointer) {
        (AimBy::Pointer, Some(g)) => (by, Some(g)),
        _ => (by, aim),
    }
}

/// The actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub aim_x: ActionId,
    pub aim_y: ActionId,
    pub cast: [ActionId; SLOT_COUNT],
}

/// The values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    speed: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    aim_reach: F32Param,
    cooldown: [F32Param; SLOT_COUNT],
    cost: [F32Param; SLOT_COUNT],
    cast_time: F32Param,
    cast_move: F32Param,
    mana_max: F32Param,
    mana_refill: F32Param,
    bolt_speed: F32Param,
    bolt_impulse: F32Param,
    bolt_range: F32Param,
    bolt_radius: F32Param,
    blast_radius: F32Param,
    blast_impulse: F32Param,
    blast_reach: F32Param,
    dash_distance: F32Param,
    dash_speed: F32Param,
    shield_time: F32Param,
    hit_speed: F32Param,
    hit_push: F32Param,
    cam: TopDownTune,
}

/// What the run did, for its report.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tally {
    /// Casts by kind: bolt, blast, dash, shield.
    pub cast: [u32; 4],
    pub bolt_hits: u32,
    /// Free boxes the blasts pushed.
    pub blast_boxes: u32,
    /// Metres dashed.
    pub dash_m: f32,
    /// Presses refused: busy, cooling, short of mana.
    pub refused: [u32; 3],
    pub hits_taken: u32,
    pub hits_ignored: u32,
    /// Bolts cast before the tall box went over (the run's script).
    pub bolts_to_tip: u32,
    /// Steps its shield pushed a free box, and the lowest its own speed was
    /// in those of them it walked on in (m/s): what it pushed never slowed it.
    pub shield_push_steps: u32,
    pub shield_push_slowest: f32,
    pub mana_lowest: f32,
}

fn kind_index(k: Kind) -> usize {
    match k {
        Kind::Bolt => 0,
        Kind::Blast => 1,
        Kind::Dash => 2,
        Kind::Shield => 3,
    }
}

/// The starter's state.
pub struct Abilities {
    actions: Actions,
    tune: Tune,
    loadout: [Ability; SLOT_COUNT],
    pub walker: Walker,
    pub caster: Caster,
    /// The rules and the effects as last read from the parameters.
    pub book: Book,
    pub power: Power,
    pub bolts: Vec<Bolt>,
    pub dash: Option<DashRun>,
    /// Seconds of shield left.
    pub shield: f32,
    /// Where it aims, on the ground (x, z); none yet: ahead of it.
    pub aim: Option<[f32; 2]>,
    /// What the aim follows in play.
    pub aim_by: AimBy,
    pub tally: Tally,
    /// The last blast, for its picture: where, how big, how long ago (s).
    shown_blast: Option<(V3, f32, f32)>,
    /// Boxes that hit it lately, and the steps until they may again.
    bumped: Vec<(usize, u32)>,
    /// The zone's tall thin box, and whether it has gone over.
    tall: Option<usize>,
    tall_down: bool,
    mouse: [f32; 2],
    cam: TopDown,
    steps: u32,
}

/// The touch layout: a move stick on the left, an aim stick on the right, a
/// button per slot above it (on that slot's action, with its ability's
/// name), and the pause button.
pub fn touch_layout(loadout: &[Ability; SLOT_COUNT]) -> TouchLayout {
    let mut t = TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .stick(Stick::two_axis("aim", "aim_x", "aim_y").dynamic(TouchZone::RIGHT_HALF).at(Anchor::BottomRight, 8.0, 16.0).label("Aim"));
    for (k, a) in loadout.iter().enumerate() {
        let (action, _) = SLOT_ACTIONS[k];
        let (x, y) = SLOT_BUTTONS[k];
        let b = Button::tap(action, action, a.name).at(Anchor::BottomRight, x, y);
        t = t.button(if k == 0 { b.primary() } else { b });
    }
    t.pause("pause")
}

/// One per slot.
fn four<T>(v: Vec<T>) -> Result<[T; SLOT_COUNT], PluginError> {
    v.try_into().map_err(|_| PluginError::from(format!("abilities: a loadout has {SLOT_COUNT} slots")))
}

/// Register the starter under `prefix` with its own four slots
/// ([`LOADOUT`]; parameters `<prefix>.abilities.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Abilities, PluginError> {
    build_loadout(kit, prefix, LOADOUT)
}

/// [`build`] with a loadout of the game's own.
pub fn build_loadout(kit: &mut PluginContext, prefix: &str, loadout: [Ability; SLOT_COUNT]) -> Result<Abilities, PluginError> {
    let mut cast = Vec::with_capacity(SLOT_COUNT);
    let (move_x, move_y, aim_x, aim_y) = (
        action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Move left and right.")?,
        action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Move up and down the picture.")?,
        action(kit, ActionDef::axis("aim_x", &["keys:ArrowLeft/ArrowRight", "pad:axis:2"]), "Aim left and right (the mouse pointer aims too).")?,
        action(kit, ActionDef::axis("aim_y", &["keys:ArrowUp/ArrowDown", "pad:axis:3"]), "Aim up and down the picture.")?,
    );
    for (k, (a, (name, keys))) in loadout.iter().zip(SLOT_ACTIONS).enumerate() {
        cast.push(action(kit, ActionDef::button(name, &keys), &format!("Cast slot {}: {}.", k + 1, a.name))?);
    }
    let actions = Actions { move_x, move_y, aim_x, aim_y, cast: four(cast)? };
    kit.touch_controls(touch_layout(&loadout))?;
    let p = |n: &str| format!("{prefix}.abilities.{n}");
    let d = Power::default();
    let (mut cooldown, mut cost) = (Vec::with_capacity(SLOT_COUNT), Vec::with_capacity(SLOT_COUNT));
    for a in &loadout {
        cooldown.push(kit.param_f32(ParamDef::f32(&p(&format!("{}_cooldown", a.id)), a.cooldown).range(0.0, 30.0).unit("s").describe(&format!("The {}'s cooldown: the wait from one cast to the next", a.id)))?);
        cost.push(kit.param_f32(ParamDef::f32(&p(&format!("{}_cost", a.id)), a.cost).range(0.0, 200.0).unit("mana").describe(&format!("The mana a {} takes", a.id)))?);
    }
    let (cooldown, cost) = (four(cooldown)?, four(cost)?);
    let tune = Tune {
        speed: kit.param_f32(ParamDef::f32(&p("speed"), 5.0).range(0.5, 15.0).unit("m/s").describe("Its speed"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), 40.0).range(2.0, 200.0).unit("m/s2").describe("How fast it reaches its speed and stops"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), 16.0).range(1.0, 60.0).unit("rad/s").describe("How fast it turns to face the aim"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), 70.0).range(5.0, 300.0).unit("kg").describe("Its weight against the boxes it pushes (the shield makes it as good as immovable)"))?,
        aim_reach: kit.param_f32(ParamDef::f32(&p("aim_reach"), 6.0).range(1.0, 20.0).unit("m").describe("How far ahead the right stick puts the aim point"))?,
        cooldown,
        cost,
        cast_time: kit.param_f32(ParamDef::f32(&p("cast_time"), 0.25).range(0.0, 2.0).unit("s").describe("The time from a press to the ability's effect"))?,
        cast_move: kit.param_f32(ParamDef::f32(&p("cast_move"), d.cast_move).range(0.0, 1.0).unit("x").describe("Its speed while it casts, as a share of its speed (0: it stands still)"))?,
        mana_max: kit.param_f32(ParamDef::f32(&p("mana_max"), 100.0).range(1.0, 500.0).unit("mana").describe("The most mana it holds (it starts full)"))?,
        mana_refill: kit.param_f32(ParamDef::f32(&p("mana_refill"), 6.0).range(0.0, 100.0).unit("mana/s").describe("The mana it gets back each second"))?,
        bolt_speed: kit.param_f32(ParamDef::f32(&p("bolt_speed"), d.bolt_speed).range(2.0, 80.0).unit("m/s").describe("How fast a bolt flies"))?,
        bolt_impulse: kit.param_f32(ParamDef::f32(&p("bolt_impulse"), d.bolt_impulse).range(0.0, 100.0).unit("N s").describe("How hard a bolt pushes the box it hits, at the point struck"))?,
        bolt_range: kit.param_f32(ParamDef::f32(&p("bolt_range"), d.bolt_range).range(1.0, 60.0).unit("m").describe("How far a bolt flies before it is gone"))?,
        bolt_radius: kit.param_f32(ParamDef::f32(&p("bolt_radius"), d.bolt_radius).range(0.02, 0.6).unit("m").describe("The size of a bolt (what it can hit)"))?,
        blast_radius: kit.param_f32(ParamDef::f32(&p("blast_radius"), d.blast_radius).range(0.5, 10.0).unit("m").describe("How far round its point a blast reaches"))?,
        blast_impulse: kit.param_f32(ParamDef::f32(&p("blast_impulse"), d.blast_impulse).range(0.0, 200.0).unit("N s").describe("How hard a blast pushes each free box in it, outwards"))?,
        blast_reach: kit.param_f32(ParamDef::f32(&p("blast_reach"), d.blast_reach).range(0.0, 30.0).unit("m").describe("How far from the biped a blast can go off (an aim further off is brought in)"))?,
        dash_distance: kit.param_f32(ParamDef::f32(&p("dash_distance"), d.dash_distance).range(0.5, 20.0).unit("m").describe("How far a dash goes"))?,
        dash_speed: kit.param_f32(ParamDef::f32(&p("dash_speed"), d.dash_speed).range(2.0, 60.0).unit("m/s").describe("How fast a dash goes"))?,
        shield_time: kit.param_f32(ParamDef::f32(&p("shield_time"), d.shield_time).range(0.1, 10.0).unit("s").describe("How long the shield lasts: pushes and hits are ignored meanwhile"))?,
        hit_speed: kit.param_f32(ParamDef::f32(&p("hit_speed"), d.hit_speed).range(0.5, 20.0).unit("m/s").describe("A free box closing on the biped faster than this hits it"))?,
        hit_push: kit.param_f32(ParamDef::f32(&p("hit_push"), d.hit_push).range(0.0, 20.0).unit("m/s").describe("How hard a hit taken shoves the biped away (the shield ignores it)"))?,
        cam: top_down_tune(kit, &format!("{prefix}.abilities"))?,
    };
    let book = Book::of(&loadout, 0.25, 100.0, 6.0);
    Ok(Abilities {
        actions,
        tune,
        loadout,
        walker: Walker::at(START, 0.0),
        caster: Caster::new(book.mana_max),
        book,
        power: d,
        bolts: Vec::new(),
        dash: None,
        shield: 0.0,
        aim: None,
        aim_by: AimBy::Ahead,
        tally: Tally::default(),
        shown_blast: None,
        bumped: Vec::new(),
        tall: None,
        tall_down: false,
        mouse: [0.0; 2],
        cam: TopDown::at(START),
        steps: 0,
    })
}

/// One run of the script: the move stick (by the picture, as the keys and
/// the left stick give it), the aim point on the ground (as if the pointer
/// were there; none: it stays), the slot pressed, and "bolt the tall box
/// until it tips": slot 1 is pressed whenever it can be cast while the tall
/// box stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    aim: Option<[f32; 2]>,
    cast: Option<usize>,
    until_tipped: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, aim: None, cast: None, until_tipped: false };
/// The tall box, the middle of the row of cubes (a little on the biped's
/// side, so every cube is pushed away along the row or off it), a point far
/// to the left of the picture (+x) to dash toward, and the stack of three.
const TALL_AT: [f32; 2] = [0.0, 5.0];
const ROW_AT: [f32; 2] = [-4.65, 2.3];
const DASH_AT: [f32; 2] = [12.0, -2.8];
const STACK_AT: [f32; 2] = [4.0, 6.0];
const UP: Auto = Auto { y: -1.0, ..REST };
/// Toward the left of the picture (+x).
const LEFT: Auto = Auto { x: -1.0, ..REST };
/// Up the picture, between the low box and the steps, to the stack.
const TO_STACK: Auto = Auto { aim: Some(STACK_AT), ..UP };

/// The automatic run: up the picture toward the boxes; turn to the tall box
/// and bolt it until it tips; turn to the row of cubes and blast it while
/// walking on to the left (slowly while it casts; a second press at once is
/// refused, the blast cooling); a dash to the left past the low box; then
/// up the corridor to the stack of three, the shield up on the way, and on
/// into the stack, which gives way while nothing pushes the biped back.
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (54, UP),
    (12, Auto { aim: Some(TALL_AT), ..REST }),
    (200, Auto { aim: Some(TALL_AT), until_tipped: true, ..REST }),
    (12, Auto { aim: Some(ROW_AT), ..REST }),
    (1, Auto { aim: Some(ROW_AT), cast: Some(1), ..LEFT }),
    (24, Auto { aim: Some(ROW_AT), ..LEFT }),
    (1, Auto { aim: Some(ROW_AT), cast: Some(1), ..LEFT }),
    (30, Auto { aim: Some(ROW_AT), ..REST }),
    (12, Auto { aim: Some(DASH_AT), ..REST }),
    (1, Auto { aim: Some(DASH_AT), cast: Some(2), ..REST }),
    (45, Auto { aim: Some(DASH_AT), ..REST }),
    (70, TO_STACK),
    (1, Auto { cast: Some(3), ..TO_STACK }),
    (110, TO_STACK),
    (45, REST),
];

impl Abilities {
    /// The tall box has gone over (the script's bolts stop).
    fn tall_tipped(&mut self, zone: &Zone) -> bool {
        if !self.tall_down && self.tall.and_then(|i| zone.bodies.bodies.get(i)).is_some_and(|b| b.up()[1] < FRAC_1_SQRT_2) {
            self.tall_down = true;
        }
        self.tall_down
    }

    /// A hit on the biped from `from` (the way from it to the hitter, (x, z),
    /// unit length), as a game's enemy gives one: ignored while the shield
    /// lasts (false), else taken (true): it is shoved away from the hit.
    pub fn take_hit(&mut self, from: [f32; 2]) -> bool {
        if self.shield > 0.0 {
            self.tally.hits_ignored += 1;
            return false;
        }
        self.tally.hits_taken += 1;
        self.walker.vel[0] -= from[0] * self.power.hit_push;
        self.walker.vel[2] -= from[1] * self.power.hit_push;
        true
    }

    /// Free boxes running into the biped faster than the hit speed: each is
    /// a hit from its side (then not again for [`HIT_AGAIN`] steps).
    fn hits_on_me(&mut self, zone: &Zone) {
        self.bumped.retain_mut(|(_, wait)| {
            *wait = wait.saturating_sub(1);
            *wait > 0
        });
        let feet = self.walker.pos;
        let mid = [feet[0], feet[1] + MIDDLE_Y, feet[2]];
        let mut hits = Vec::new();
        for (i, b) in zone.bodies.bodies.iter().enumerate() {
            if b.is_fixed() || b.asleep || self.bumped.iter().any(|(j, _)| *j == i) {
                continue;
            }
            let (dx, dz) = (feet[0] - b.pos[0], feet[2] - b.pos[2]);
            let l = (dx * dx + dz * dz).sqrt();
            if l < 1e-3 || !inside(mid, b, REACH) {
                continue;
            }
            if (b.vel[0] * dx + b.vel[2] * dz) / l < self.power.hit_speed {
                continue;
            }
            self.bumped.push((i, HIT_AGAIN));
            hits.push([-dx / l, -dz / l]);
        }
        for from in hits {
            self.take_hit(from);
        }
    }

    /// The point a blast goes off at: the aim, brought within its reach.
    pub fn blast_point(&self) -> V3 {
        let p = self.walker.pos;
        let aim = self.aim_point();
        let (dx, dz) = (aim[0] - p[0], aim[1] - p[2]);
        let l = (dx * dx + dz * dz).sqrt();
        let k = if l > self.power.blast_reach && l > 1e-6 { self.power.blast_reach / l } else { 1.0 };
        [p[0] + dx * k, 0.0, p[2] + dz * k]
    }

    /// The aim point now: where it aims, or ahead of it.
    fn aim_point(&self) -> [f32; 2] {
        let w = &self.walker;
        self.aim.unwrap_or([w.pos[0] + sin(w.yaw) * AHEAD, w.pos[2] + cos(w.yaw) * AHEAD])
    }

    /// The way to the aim on the ground (a unit (x, z)); its facing when the
    /// aim is under it.
    fn aim_way(&self) -> [f32; 2] {
        let w = &self.walker;
        let a = self.aim_point();
        let (dx, dz) = (a[0] - w.pos[0], a[1] - w.pos[2]);
        let l = (dx * dx + dz * dz).sqrt();
        if l > 0.2 { [dx / l, dz / l] } else { [sin(w.yaw), cos(w.yaw)] }
    }

    /// The effect of the slot whose cast just ended.
    fn effect(&mut self, slot: usize, zone: &mut Zone) {
        let kind = self.book.kinds[slot];
        self.tally.cast[kind_index(kind)] += 1;
        let way = self.aim_way();
        match kind {
            Kind::Bolt => {
                if !self.tall_down {
                    self.tally.bolts_to_tip += 1;
                }
                if self.bolts.len() >= MAX_BOLTS {
                    self.bolts.remove(0);
                }
                let p = self.walker.pos;
                self.bolts.push(Bolt { pos: [p[0] + way[0] * BOLT_AHEAD, p[1] + BOLT_Y, p[2] + way[1] * BOLT_AHEAD], dir: [way[0], 0.0, way[1]], flown: 0.0 });
            }
            Kind::Blast => {
                let at = self.blast_point();
                self.tally.blast_boxes += blast(zone, at, self.power.blast_radius, self.power.blast_impulse);
                self.shown_blast = Some((at, self.power.blast_radius, 0.0));
            }
            Kind::Dash => self.dash = Some(DashRun { dir: way, left: self.power.dash_distance }),
            Kind::Shield => self.shield = self.power.shield_time,
        }
    }

    /// One step of every bolt: it flies on, hits what it reaches (a free box
    /// is pushed there along its flight), and is gone past its range or the
    /// zone's edge.
    fn fly_bolts(&mut self, zone: &mut Zone, dt: f32) {
        let (speed, radius, range, impulse) = (self.power.bolt_speed, self.power.bolt_radius, self.power.bolt_range, self.power.bolt_impulse);
        let mut bolts = core::mem::take(&mut self.bolts);
        bolts.retain_mut(|b| {
            if let Some(h) = fly(&zone.bodies, b, speed, radius, dt) {
                if zone.bodies.bodies.get(h.body).is_some_and(|x| !x.is_fixed()) {
                    zone.bodies.apply_impulse(h.body, h.at, [b.dir[0] * impulse, b.dir[1] * impulse, b.dir[2] * impulse]);
                    self.tally.bolt_hits += 1;
                }
                return false;
            }
            b.flown < range && b.pos[0].abs() < zone.half && b.pos[2].abs() < zone.half
        });
        self.bolts = bolts;
    }

    /// Read the parameters into the rules and the effects.
    fn read(&mut self, r: &ParamRegistry) -> Foot {
        let t = &self.tune;
        self.book = Book {
            kinds: self.loadout.map(|a| a.kind),
            cooldown: t.cooldown.map(|p| r.f32(p)),
            cost: t.cost.map(|p| r.f32(p)),
            cast_time: r.f32(t.cast_time),
            mana_max: r.f32(t.mana_max),
            mana_refill: r.f32(t.mana_refill),
        };
        self.power = Power {
            cast_move: r.f32(t.cast_move),
            bolt_speed: r.f32(t.bolt_speed),
            bolt_impulse: r.f32(t.bolt_impulse),
            bolt_range: r.f32(t.bolt_range),
            bolt_radius: r.f32(t.bolt_radius),
            blast_radius: r.f32(t.blast_radius),
            blast_impulse: r.f32(t.blast_impulse),
            blast_reach: r.f32(t.blast_reach),
            dash_distance: r.f32(t.dash_distance),
            dash_speed: r.f32(t.dash_speed),
            shield_time: r.f32(t.shield_time),
            hit_speed: r.f32(t.hit_speed),
            hit_push: r.f32(t.hit_push),
        };
        let speed = r.f32(t.speed);
        Foot { walk: speed, run: speed, accel: r.f32(t.accel), turn: r.f32(t.turn), mass: r.f32(t.mass), ..Foot::default() }
    }
}

impl Mechanic for Abilities {
    fn id(&self) -> &'static str {
        "abilities"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.caster = Caster::new(self.book.mana_max);
        self.bolts.clear();
        self.dash = None;
        self.shield = 0.0;
        self.aim = None;
        self.aim_by = AimBy::Ahead;
        self.tally = Tally { mana_lowest: self.book.mana_max, shield_push_slowest: f32::MAX, ..Tally::default() };
        self.shown_blast = None;
        self.bumped.clear();
        self.tall = zone.bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8 && (b.pos[0] - TALL_AT[0]).abs() < 0.05 && (b.pos[2] - TALL_AT[1]).abs() < 0.05);
        self.tall_down = false;
        self.cam = TopDown::at(START);
        self.steps = 0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (foot, lag, aim_reach) = {
            let r = s.world.res::<ParamRegistry>();
            let foot = self.read(&r);
            let (view, lag) = self.tune.cam.values(&r);
            self.cam.view = view;
            (foot, lag, r.f32(self.tune.aim_reach))
        };
        self.steps += 1;
        let pos = self.walker.pos;
        let tipped = self.tall_tipped(s.zone);
        let (a, pressed) = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                // Bolt the tall box until it tips: slot 1 whenever it can be cast.
                let bolt = a.until_tipped && !tipped && self.caster.ready(0, &self.book, self.dash.is_some()).is_ok();
                let mut pressed = [false; SLOT_COUNT];
                if let Some(k) = a.cast.filter(|k| *k < SLOT_COUNT) {
                    pressed[k] = true;
                }
                pressed[0] |= bolt;
                if let Some(aim) = a.aim {
                    self.aim = Some(aim);
                }
                (a, pressed)
            }
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                let a = Auto { x: i.value(k.move_x).clamp(-1.0, 1.0), y: i.value(k.move_y).clamp(-1.0, 1.0), ..REST };
                let stick = [i.value(k.aim_x).clamp(-1.0, 1.0), i.value(k.aim_y).clamp(-1.0, 1.0)];
                let pressed = k.cast.map(|c| i.just_pressed(c));
                // The mouse aims once it moves; never on touch, where the first finger is on a stick.
                let touch = s.world.try_res::<TouchControls>().is_some_and(|t| t.active());
                let m = i.mouse_pos();
                let moved = m != self.mouse && !touch;
                self.mouse = m;
                // The right stick, while it is pushed: the aim point ahead where it points.
                let by_stick = (stick[0] * stick[0] + stick[1] * stick[1] > 0.09).then(|| {
                    let d = by_picture(stick[0], stick[1]);
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
                    [pos[0] + d[0] / l * aim_reach, pos[2] + d[1] / l * aim_reach]
                });
                // The ground under the pointer as the camera stands now, not
                // only when the pointer moves (the camera follows the biped).
                let under = (!touch && (moved || self.aim_by == AimBy::Pointer))
                    .then(|| {
                        let viewport = s.world.try_res::<RenderWorld>().map_or([0.0; 2], |rw| rw.viewport_css);
                        ground_under(&self.cam.pose(), viewport, m).map(|g| [g[0], g[2]])
                    })
                    .flatten();
                (self.aim_by, self.aim) = aim_step(if touch && self.aim_by == AimBy::Pointer { AimBy::Ahead } else { self.aim_by }, self.aim, by_stick, moved, under);
                (a, pressed)
            }
        };

        // The presses, slot 1 first: at most one starts a cast.
        for (k, on) in pressed.iter().enumerate() {
            if *on {
                match self.caster.press(k, &self.book, self.dash.is_some()) {
                    Ok(()) => {}
                    Err(Refused::Busy) => self.tally.refused[0] += 1,
                    Err(Refused::Cooling) => self.tally.refused[1] += 1,
                    Err(Refused::NoMana) => self.tally.refused[2] += 1,
                }
            }
        }
        if let Some(slot) = self.caster.tick(&self.book, s.dt) {
            self.effect(slot, s.zone);
        }
        // Still casting after this step's count: it walks slowly.
        let casting = self.caster.cast.is_some();
        self.tally.mana_lowest = self.tally.mana_lowest.min(self.caster.mana);
        self.shield = (self.shield - s.dt).max(0.0);
        let shielded = self.shield > 0.0;

        // The walk: slower while it casts; along the dash while it dashes.
        let mut dir = by_picture(a.x, a.y);
        let mut t = foot;
        if casting {
            t.walk *= self.power.cast_move.clamp(0.0, 1.0);
            t.run = t.walk;
        }
        if shielded {
            t.mass = SHIELD_MASS;
        }
        let dash = self.dash;
        if let Some(d) = dash {
            // At once at dash speed, and no further than the distance left.
            dir = d.dir;
            t.walk = self.power.dash_speed.min(d.left / s.dt.max(1e-4));
            t.run = t.walk;
            t.accel = 1.0e4;
        }
        // What runs into it, before it moves (a hit taken shoves it).
        self.hits_on_me(s.zone);
        // The shield: a sphere round it as heavy as a wall. What runs into it
        // stops against it (or is carried on ahead as it walks), and the
        // biped itself is not moved.
        let shield_pushed = shielded && {
            let p = self.walker.pos;
            s.zone.bodies.push_sphere([p[0], p[1] + MIDDLE_Y, p[2]], REACH, self.walker.vel, SHIELD_MASS).impulse != [0.0; 3]
        };
        let facing = self.walker.yaw;
        self.walker.step(s.zone, &FootInput { dir, run: false, jump: false, held: false, air_jumps: 0 }, &t, s.dt);
        let now = self.walker.pos;
        // How far it went on the ground this step (m).
        let went = ((now[0] - pos[0]) * (now[0] - pos[0]) + (now[2] - pos[2]) * (now[2] - pos[2])).sqrt();
        if let Some(mut d) = dash {
            d.left -= went;
            self.tally.dash_m += went;
            // Over when the distance is gone, or something stopped it.
            if d.left <= 0.01 || went < t.walk * s.dt * 0.25 {
                self.dash = None;
                let v = self.walker.speed();
                if v > foot.walk {
                    let k = foot.walk / v;
                    self.walker.vel[0] *= k;
                    self.walker.vel[2] *= k;
                }
            } else {
                self.dash = Some(d);
            }
        }
        if shield_pushed {
            self.tally.shield_push_steps += 1;
            if dir[0] * dir[0] + dir[1] * dir[1] > 0.01 {
                self.tally.shield_push_slowest = self.tally.shield_push_slowest.min(self.walker.speed());
            }
        }
        // It faces the aim, whichever way it walks.
        if let Some(aim) = self.aim {
            let (dx, dz) = (aim[0] - now[0], aim[1] - now[2]);
            if dx * dx + dz * dz > 0.04 {
                let step = foot.turn * s.dt;
                self.walker.yaw = wrap(facing + wrap(atan2(dx, dz) - facing).clamp(-step, step));
            } else {
                self.walker.yaw = facing;
            }
        }
        self.fly_bolts(s.zone, s.dt);
        if let Some(b) = self.shown_blast.as_mut() {
            b.2 += s.dt;
        }
        if self.shown_blast.is_some_and(|b| b.2 > BLAST_SHOW) {
            self.shown_blast = None;
        }
        self.cam.follow(self.walker.pos, lag, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose();
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        // Which way it faces, and the aim point, read from above.
        mark(d.rw, &d.paint, [w.pos[0] + sin(w.yaw) * 1.1, w.pos[1], w.pos[2] + cos(w.yaw) * 1.1], [0.3, 0.3], MARK);
        let aim = self.aim_point();
        mark(d.rw, &d.paint, [aim[0], 0.0, aim[1]], [0.45, 0.08], MARK);
        mark(d.rw, &d.paint, [aim[0], 0.0, aim[1]], [0.08, 0.45], MARK);
        let part = |rw: &mut RenderWorld, mesh: MeshId, at: V3, size: V3, grey: f32| {
            let mut m = MeshInstance::new(mesh, at);
            m.scale = size;
            m.material = d.paint.material;
            m.color = d.paint.grey(grey);
            rw.draw_mesh(m);
        };
        // A cast under way: a ball growing at its hand; a blast's area shown
        // where it will go off.
        if let Some(c) = self.caster.cast {
            let share = if self.book.cast_time > EPS { 1.0 - (c.left / self.book.cast_time).clamp(0.0, 1.0) } else { 1.0 };
            let size = 0.12 + 0.22 * share;
            part(d.rw, MeshId::SPHERE, [w.pos[0] + sin(w.yaw) * 0.45, w.pos[1] + BOLT_Y, w.pos[2] + cos(w.yaw) * 0.45], [size; 3], BODY);
            if self.book.kinds[c.slot] == Kind::Blast {
                ring(d.rw, &d.paint, self.blast_point(), self.power.blast_radius, MARK);
            }
        }
        // The bolts in flight.
        for b in &self.bolts {
            part(d.rw, MeshId::SPHERE, b.pos, [self.power.bolt_radius * 2.0; 3], BODY);
        }
        // A blast just gone off: its ring opening out to its radius.
        if let Some((at, radius, age)) = self.shown_blast {
            ring(d.rw, &d.paint, at, radius * (0.4 + 0.6 * (age / BLAST_SHOW).clamp(0.0, 1.0)), FIXED);
        }
        // The shield: eight grey posts turning round the biped.
        if self.shield > 0.0 {
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0 + self.steps as f32 * 0.05;
                part(d.rw, MeshId::CUBE, [w.pos[0] + sin(a) * REACH, w.pos[1] + MIDDLE_Y, w.pos[2] + cos(a) * REACH], [0.1, 1.1, 0.1], BODY);
            }
        }
        hud(d.rw, &self.caster, &self.book);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let t = &self.tally;
        vec![
            ("bolts", t.cast[0] as f32),
            ("bolt_hits", t.bolt_hits as f32),
            ("bolts_to_tip", t.bolts_to_tip as f32),
            ("blasts", t.cast[1] as f32),
            ("blast_boxes", t.blast_boxes as f32),
            ("dashes", t.cast[2] as f32),
            ("dash_m", t.dash_m),
            ("shields", t.cast[3] as f32),
            ("refused_busy", t.refused[0] as f32),
            ("refused_cooling", t.refused[1] as f32),
            ("refused_mana", t.refused[2] as f32),
            ("hits_taken", t.hits_taken as f32),
            ("hits_ignored", t.hits_ignored as f32),
            ("shield_push_steps", t.shield_push_steps as f32),
            ("shield_push_slowest", if t.shield_push_steps > 0 { t.shield_push_slowest } else { 0.0 }),
            ("mana", self.caster.mana),
            ("mana_lowest", t.mana_lowest),
            ("speed", self.walker.speed()),
            ("casting", f32::from(u8::from(self.caster.cast.is_some()))),
            ("shield_left", self.shield),
        ]
    }
}

/// A ring of flat marks on the floor round `at`, of `radius`.
fn ring(rw: &mut RenderWorld, paint: &crate::zone::Paint, at: V3, radius: f32, grey: f32) {
    const MARKS: u32 = 24;
    let size = (TAU * radius / MARKS as f32 * 0.55).clamp(0.08, 0.6);
    for k in 0..MARKS {
        let a = TAU * k as f32 / MARKS as f32;
        mark(rw, paint, [at[0] + sin(a) * radius, 0.0, at[2] + cos(a) * radius], [size, size], grey);
    }
}

/// The bar at the top of the picture: one grey bar per slot, its fill how
/// far it is from cooled down (light when it can be cast, dark while it
/// cools or the mana is short), one to four pips over it for its key, a
/// line under the slot being cast, and the mana under all four.
fn hud(rw: &mut RenderWorld, caster: &Caster, book: &Book) {
    let vw = if rw.viewport_css[0] >= 1.0 { rw.viewport_css[0] } else { 1280.0 };
    let (w, h, gap, top) = (96.0, 10.0, 12.0, 22.0);
    let x0 = (vw * 0.5 - (w * SLOT_COUNT as f32 + gap * (SLOT_COUNT - 1) as f32) * 0.5).max(8.0);
    let mut quad = |x: f32, y: f32, sw: f32, sh: f32, grey: f32, layer: i16| rw.draw_sprite(Sprite { pos: [x + sw * 0.5, y + sh * 0.5], size: [sw, sh], rotation: 0.0, cell: cell::SQUARE, color: [grey, grey, grey, 0.9], layer });
    let ready = caster.readiness(book);
    for (k, share) in ready.iter().enumerate() {
        let x = x0 + k as f32 * (w + gap);
        let can = caster.ready(k, book, false).is_ok() || caster.cast.is_some_and(|c| c.slot == k);
        quad(x, top, w, h, 0.08, 30);
        quad(x, top, w * share, h, if can && *share >= 1.0 { 0.85 } else { 0.45 }, 31);
        for p in 0..=k {
            quad(x + p as f32 * 7.0, top - 8.0, 4.0, 4.0, 0.85, 31);
        }
        if let Some(c) = caster.cast.filter(|c| c.slot == k) {
            let done = if book.cast_time > EPS { 1.0 - (c.left / book.cast_time).clamp(0.0, 1.0) } else { 1.0 };
            quad(x, top + h + 2.0, w * done, 3.0, 0.95, 31);
        }
    }
    let all = w * SLOT_COUNT as f32 + gap * (SLOT_COUNT - 1) as f32;
    quad(x0, top + h + 8.0, all, 6.0, 0.08, 30);
    quad(x0, top + h + 8.0, all * (caster.mana / book.mana_max.max(1e-3)).clamp(0.0, 1.0), 6.0, 0.7, 31);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn book() -> Book {
        Book::of(&LOADOUT, 0.25, 100.0, 6.0)
    }

    #[test]
    fn the_aim_stays_under_a_still_pointer_as_the_camera_moves_and_goes_ahead_when_the_stick_is_let_go() {
        // The pointer moves: the aim is the ground under it.
        let (by, aim) = aim_step(AimBy::Ahead, None, None, true, Some([1.0, 2.0]));
        assert_eq!((by, aim), (AimBy::Pointer, Some([1.0, 2.0])));
        // The pointer stays still while the biped walks and the camera follows:
        // the ground under it is new, and the aim goes with it.
        let (by, aim) = aim_step(by, aim, None, false, Some([3.0, 2.5]));
        assert_eq!((by, aim), (AimBy::Pointer, Some([3.0, 2.5])), "the aim is where the pointer is now, not where it was");
        // The stick takes over while it is pushed...
        let (by, aim) = aim_step(by, aim, Some([5.0, 5.0]), false, None);
        assert_eq!((by, aim), (AimBy::Stick, Some([5.0, 5.0])));
        // ...and let go, the aim is ahead of the biped again, not left on the ground behind it.
        let (by, aim) = aim_step(by, aim, None, false, None);
        assert_eq!((by, aim), (AimBy::Ahead, None));
        // Off the ground (the pointer over the sky) the last aim stays.
        let (by, aim) = aim_step(AimBy::Pointer, Some([1.0, 1.0]), None, false, None);
        assert_eq!((by, aim), (AimBy::Pointer, Some([1.0, 1.0])));
    }

    #[test]
    fn a_cast_takes_its_mana_starts_its_cooldown_and_has_its_effect_after_the_cast_time() {
        let b = book();
        let mut c = Caster::new(b.mana_max);
        assert_eq!(c.press(0, &b, false), Ok(()));
        assert_eq!(c.mana, 100.0 - 12.0);
        assert_eq!(c.cooldown[0], 0.7);
        // Another press while it casts is refused, whatever the slot.
        assert_eq!(c.press(3, &b, false), Err(Refused::Busy));
        let fired = (1..=30).find(|_| c.tick(&b, DT) == Some(0));
        assert_eq!(fired, Some(15), "0.25 s of cast: 15 steps");
        // The dash under way refuses a press too.
        assert_eq!(c.press(1, &b, true), Err(Refused::Busy));
    }

    #[test]
    fn a_slot_cannot_be_cast_while_it_cools_down_or_without_the_mana_and_mana_refills() {
        let b = book();
        let mut c = Caster::new(b.mana_max);
        c.press(0, &b, false).unwrap();
        while c.cast.is_some() {
            c.tick(&b, DT);
        }
        assert_eq!(c.press(0, &b, false), Err(Refused::Cooling));
        // The cooldown ends 0.7 s (42 steps) after the press; the cast took 15.
        let mut steps = 15;
        while c.press(0, &b, false) == Err(Refused::Cooling) {
            c.tick(&b, DT);
            steps += 1;
        }
        assert!((41..=43).contains(&steps), "ready again after its cooldown: {steps} steps");
        // Empty the pool: a cast it cannot pay for is refused, and nothing is taken.
        let mut c = Caster::new(20.0);
        assert_eq!(c.press(1, &b, false), Err(Refused::NoMana));
        assert_eq!(c.mana, 20.0);
        // Mana comes back at its refill rate, up to its maximum.
        for _ in 0..120 {
            c.tick(&b, DT);
        }
        assert!((c.mana - 32.0).abs() < 1e-3, "2 s at 6 a second: {}", c.mana);
        assert_eq!(c.press(1, &b, false), Ok(()));
        let mut full = Caster::new(99.0);
        for _ in 0..600 {
            full.tick(&b, DT);
        }
        assert_eq!(full.mana, 100.0);
        assert_eq!(full.readiness(&b), [1.0; 4]);
    }

    #[test]
    fn the_loadout_is_data_one_ability_of_each_kind_with_its_own_cooldown_and_cost() {
        assert_eq!(LOADOUT.map(|a| a.kind), [Kind::Bolt, Kind::Blast, Kind::Dash, Kind::Shield]);
        let b = book();
        assert_eq!(b.cooldown, LOADOUT.map(|a| a.cooldown));
        assert_eq!(b.cost, LOADOUT.map(|a| a.cost));
        let ids: Vec<&str> = LOADOUT.iter().map(|a| a.id).collect();
        assert!(ids.iter().enumerate().all(|(k, id)| !ids[k + 1..].contains(id)), "unique ids: {ids:?}");
    }

    #[test]
    fn a_bolt_flies_level_to_what_it_reaches_and_a_free_box_it_hits_is_pushed() {
        let mut z = Zone::new(Scene::Shared);
        let tall = z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8).unwrap();
        let mut b = Bolt { pos: [0.0, BOLT_Y, 0.0], dir: [0.0, 0.0, 1.0], flown: 0.0 };
        let p = Power::default();
        let hit = (0..60).find_map(|_| fly(&z.bodies, &mut b, p.bolt_speed, p.bolt_radius, DT)).unwrap();
        assert_eq!(hit.body, tall);
        assert!((hit.at[2] - 4.75).abs() < 0.31 && (hit.at[1] - BOLT_Y).abs() < 1e-6, "on the tall box's near face: {hit:?}");
        assert!(b.flown > 3.5 && b.flown < 4.8, "{b:?}");
        // Over the low wide box (0.6 m high): a bolt at chest height passes it.
        let mut over = Bolt { pos: [0.0, BOLT_Y, -3.0], dir: [0.0, 0.0, 1.0], flown: 0.0 };
        let first = (0..60).find_map(|_| fly(&z.bodies, &mut over, p.bolt_speed, p.bolt_radius, DT)).unwrap();
        assert_eq!(first.body, tall, "it flew over the low box to the tall one");
        z.bodies.apply_impulse(hit.body, hit.at, [0.0, 0.0, p.bolt_impulse]);
        z.step(DT);
        assert!(z.bodies.bodies[tall].vel[2] > 0.1 && z.bodies.bodies[tall].ang[0] > 0.0, "pushed and set rocking: {:?}", z.bodies.bodies[tall]);
    }

    #[test]
    fn a_blast_pushes_every_free_box_within_its_radius_outwards_and_no_other() {
        let mut z = Zone::new(Scene::Shared);
        let at = [-4.65, 0.0, 2.3];
        let near: Vec<usize> = z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed() && (b.pos[2] - 3.0).abs() < 0.01 && b.pos[0] < -3.0).map(|(i, _)| i).collect();
        assert_eq!(near.len(), 3, "the row of cubes");
        let n = blast(&mut z, at, 2.5, 40.0);
        assert_eq!(n, 3, "the three cubes and nothing else");
        for i in &near {
            let b = z.bodies.bodies[*i];
            let out = [b.pos[0] - at[0], b.pos[2] - at[2]];
            assert!(b.vel[0] * out[0] + b.vel[2] * out[1] > 0.5 && b.vel[1] > 0.0, "box {i} pushed outwards and up: {b:?}");
        }
        assert!(z.bodies.bodies.iter().enumerate().filter(|(i, b)| !b.is_fixed() && !near.contains(i)).all(|(_, b)| b.vel == [0.0; 3]), "nothing else moved");
        for _ in 0..180 {
            z.step(DT);
        }
        assert!(z.knocked() >= 2, "cubes pushed high tumble over: {}", z.knocked());
    }

    #[test]
    fn the_touch_layout_has_a_button_per_slot_on_its_action_the_aim_stick_and_pause() {
        use evani_core::touch::Control;
        let t = touch_layout(&LOADOUT);
        for (k, a) in LOADOUT.iter().enumerate() {
            let action = SLOT_ACTIONS[k].0;
            assert!(t.controls.iter().any(|c| matches!(c, Control::Button(b) if b.action == action && b.label == a.name)), "slot {k}");
        }
        assert!(t.controls.iter().any(|c| matches!(c, Control::Stick(s) if s.x_action.as_deref() == Some("aim_x"))));
    }
}

