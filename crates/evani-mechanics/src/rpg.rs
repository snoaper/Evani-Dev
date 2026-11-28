//! RPG basics: stats, movement and interaction. The start of a role-playing
//! game.
//!
//! * Stats are data ([`Stats`]): health, stamina, experience and level, each
//!   with a maximum; the level rises when experience reaches the next
//!   threshold.
//! * Sprinting (Shift) drains stamina, which refills at rest; with none left
//!   the biped walks until it has its breath back.
//! * Interact (E) acts on the nearest thing in reach and in front, once per
//!   press: a shrine heals, a chest gives experience (once), a lever toggles
//!   a gate.
//! * Movement, standing on boxes and pushing them are Explore's
//!   ([`crate::foot`]). No quests, inventory, dialogue or combat.
//!
//! The bars top left are health, stamina and experience, top to bottom; the
//! squares under them count the level.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{cos, sin};
use evani_render::atlas::cell;
use evani_render::{MeshId, Sprite};

use crate::camera::{FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, OrbitTune, action, look_actions, orbit_tune};
use crate::foot::{Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::{Frame, biped};
use crate::telemetry::Player;
use crate::zone::{BODY, FIXED, MARK, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts.
pub const START: V3 = [0.0, 0.0, -6.0];
const LOOK_AT: f32 = 1.3;
/// Where the things to interact with stand, and the gate the lever works.
pub const CHEST: V3 = [3.0, 0.0, -3.0];
pub const SHRINE: V3 = [-3.0, 0.0, -3.0];
pub const LEVER: V3 = [-3.0, 0.0, 1.0];
pub const GATE: V3 = [-5.5, 1.0, 1.0];

/// The stats: plain data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub health: f32,
    pub max_health: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    /// Experience towards the next level.
    pub xp: f32,
    pub level: u32,
    /// Out of breath: no sprinting until a fifth of the stamina is back.
    pub winded: bool,
}

impl Stats {
    pub fn new(max_health: f32, health: f32, max_stamina: f32) -> Self {
        Self { health: health.min(max_health), max_health, stamina: max_stamina, max_stamina, xp: 0.0, level: 1, winded: false }
    }

    /// Experience the next level needs: `base` times the level.
    pub fn next_level(&self, base: f32) -> f32 {
        base.max(1.0) * self.level as f32
    }

    /// Gain experience; each level gained raises both maximums by a tenth.
    /// Returns the levels gained.
    pub fn gain(&mut self, xp: f32, base: f32) -> u32 {
        self.xp += xp.max(0.0);
        let mut gained = 0;
        while self.xp >= self.next_level(base) {
            self.xp -= self.next_level(base);
            self.level += 1;
            self.max_health *= 1.1;
            self.max_stamina *= 1.1;
            gained += 1;
        }
        gained
    }

    pub fn heal(&mut self, by: f32) {
        self.health = (self.health + by.max(0.0)).min(self.max_health);
    }

    /// One step of stamina: sprinting spends `cost` a second, rest gives
    /// `regen` a second back. Returns whether it may sprint this step.
    pub fn breathe(&mut self, wants_sprint: bool, cost: f32, regen: f32, dt: f32) -> bool {
        let sprint = wants_sprint && !self.winded && self.stamina > 0.0;
        if sprint {
            self.stamina = (self.stamina - cost * dt).max(0.0);
            self.winded = self.stamina <= 0.0;
        } else {
            self.stamina = (self.stamina + regen * dt).min(self.max_stamina);
            self.winded &= self.stamina < self.max_stamina * 0.2;
        }
        sprint
    }
}

/// What can be interacted with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Shrine,
    Chest,
    Lever,
}

/// One thing in the world to interact with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thing {
    pub kind: Kind,
    pub pos: V3,
    /// The chest is open; the lever is thrown.
    pub on: bool,
    /// Seconds until the shrine heals again.
    pub wait: f32,
}

/// The nearest thing within `reach` of `pos` and in front of heading `yaw`.
pub fn nearest(things: &[Thing], pos: V3, yaw: f32, reach: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, t) in things.iter().enumerate() {
        let (dx, dz) = (t.pos[0] - pos[0], t.pos[2] - pos[2]);
        let d = (dx * dx + dz * dz).sqrt();
        let facing = d < 0.3 || (dx * sin(yaw) + dz * cos(yaw)) / d > 0.3;
        if d <= reach && facing && best.is_none_or(|b| d < b.1) {
            best = Some((i, d));
        }
    }
    best.map(|b| b.0)
}

/// The starter's values, as live parameters.
#[derive(Debug, Clone, Copy)]
struct Tune {
    max_health: F32Param,
    start_health: F32Param,
    max_stamina: F32Param,
    sprint_cost: F32Param,
    stamina_regen: F32Param,
    heal: F32Param,
    chest_xp: F32Param,
    level_xp: F32Param,
    reach: F32Param,
}

/// The starter's state.
pub struct Rpg {
    actions: FootActions,
    interact: ActionId,
    look: LookActions,
    foot: FootTune,
    orbit: OrbitTune,
    tune: Tune,
    pub walker: Walker,
    pub cam: Orbit,
    pub stats: Stats,
    pub things: [Thing; 3],
    /// The gate's box in the zone.
    gate: usize,
    /// The thing in reach, for the marker over it.
    near: Option<usize>,
    /// Interactions made.
    pub uses: u32,
    /// The experience the first level needs, as last read (the bar is drawn against it).
    xp_base: f32,
    fov: f32,
}

/// The touch layout: Explore's, with Sprint for Run and a Use button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("run", "run", "Sprint").at(Anchor::BottomRight, 4.0, 26.0))
        .button(Button::tap("interact", "interact", "Use").primary().at(Anchor::BottomRight, 20.0, 6.0))
        .pause("pause")
}

fn things() -> [Thing; 3] {
    [Thing { kind: Kind::Chest, pos: CHEST, on: false, wait: 0.0 }, Thing { kind: Kind::Shrine, pos: SHRINE, on: false, wait: 0.0 }, Thing { kind: Kind::Lever, pos: LEVER, on: false, wait: 0.0 }]
}

/// Register the starter under `prefix` (parameters `<prefix>.rpg.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Rpg, PluginError> {
    let actions = foot_actions(kit, "Sprint while held (uses stamina).")?;
    let interact = action(kit, ActionDef::button("interact", &["key:KeyE", "pad:button:2"]), "Interact with the nearest thing in reach.")?;
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let base = format!("{prefix}.rpg");
    let p = |n: &str| format!("{base}.{n}");
    let tune = Tune {
        max_health: kit.param_f32(ParamDef::f32(&p("max_health"), 100.0).range(1.0, 1000.0).describe("Health at level 1"))?,
        start_health: kit.param_f32(ParamDef::f32(&p("start_health"), 60.0).range(1.0, 1000.0).describe("Health at the start (below the maximum, so the shrine has something to heal)"))?,
        max_stamina: kit.param_f32(ParamDef::f32(&p("max_stamina"), 100.0).range(1.0, 1000.0).describe("Stamina at level 1"))?,
        sprint_cost: kit.param_f32(ParamDef::f32(&p("sprint_cost"), 30.0).range(0.0, 200.0).unit("1/s").describe("Stamina a second of sprinting costs"))?,
        stamina_regen: kit.param_f32(ParamDef::f32(&p("stamina_regen"), 18.0).range(0.0, 200.0).unit("1/s").describe("Stamina a second of rest gives back"))?,
        heal: kit.param_f32(ParamDef::f32(&p("shrine_heal"), 40.0).range(0.0, 1000.0).describe("Health a shrine gives"))?,
        chest_xp: kit.param_f32(ParamDef::f32(&p("chest_xp"), 120.0).range(0.0, 10000.0).describe("Experience a chest gives"))?,
        level_xp: kit.param_f32(ParamDef::f32(&p("level_xp"), 100.0).range(1.0, 10000.0).describe("Experience the first level needs (each next level: this times the level)"))?,
        reach: kit.param_f32(ParamDef::f32(&p("reach"), 2.0).range(0.5, 6.0).unit("m").describe("How near a thing must be to interact with it"))?,
    };
    Ok(Rpg {
        actions,
        interact,
        look,
        foot: foot_tune(kit, &base, Foot::default())?,
        orbit: orbit_tune(kit, &base)?,
        tune,
        walker: Walker::at(START, 0.0),
        cam: Orbit::behind(focus(START), 0.0),
        stats: Stats::new(100.0, 60.0, 100.0),
        things: things(),
        gate: 0,
        near: None,
        uses: 0,
        xp_base: 100.0,
        fov: FOV_Y,
    })
}

fn focus(feet: V3) -> V3 {
    [feet[0], feet[1] + LOOK_AT, feet[2]]
}

/// One run of the script: the stick, sprint and interact.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    run: bool,
    interact: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, run: false, interact: false };
const USE: Auto = Auto { interact: true, ..REST };

/// The automatic run: to the chest (experience: a level), to the shrine
/// (healed), to the lever (the gate drops), then a sprint into the tall box.
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (40, Auto { x: -1.0, y: -1.0, ..REST }),
    (1, USE),
    (56, Auto { x: 0.964, y: -0.267, ..REST }),
    (1, USE),
    (52, Auto { x: 0.297, y: -0.955, ..REST }),
    (1, USE),
    (75, Auto { x: -0.438, y: -0.899, run: true, interact: false }),
    (40, REST),
];

impl Mechanic for Rpg {
    fn id(&self) -> &'static str {
        "rpg"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.cam = Orbit::behind(focus(START), 0.0);
        self.things = things();
        self.near = None;
        self.uses = 0;
        // The things are fixed boxes too; the stats start in `step`, from the parameters.
        zone.add(Body::fixed([CHEST[0], 0.3, CHEST[2]], [0.45, 0.3, 0.3]));
        zone.add(Body::fixed([SHRINE[0], 0.5, SHRINE[2]], [0.4, 0.5, 0.4]));
        zone.add(Body::fixed([LEVER[0], 0.5, LEVER[2]], [0.15, 0.5, 0.15]));
        self.gate = zone.add(Body::fixed(GATE, [0.15, 1.0, 1.0]));
        self.stats.level = 0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, max_health, start_health, max_stamina, cost, regen, heal, chest_xp, level_xp, reach) = {
            let r = s.world.res::<ParamRegistry>();
            let u = self.tune;
            (self.foot.values(&r), r.f32(u.max_health), r.f32(u.start_health), r.f32(u.max_stamina), r.f32(u.sprint_cost), r.f32(u.stamina_regen), r.f32(u.heal), r.f32(u.chest_xp), r.f32(u.level_xp), r.f32(u.reach))
        };
        self.xp_base = level_xp;
        if self.stats.level == 0 {
            self.stats = Stats::new(max_health, start_health, max_stamina);
        }
        let (stick, run, interact, jump, held) = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                ([a.x, a.y], a.run, a.interact, false, false)
            }
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                ([i.value(a.move_x).clamp(-1.0, 1.0), i.value(a.move_y).clamp(-1.0, 1.0)], i.down(a.run), i.just_pressed(self.interact), i.just_pressed(a.jump), i.down(a.jump))
            }
        };
        let dir = self.cam.steer(stick[0], stick[1]);
        // Sprinting costs stamina; with none left it walks.
        let moving = dir[0] * dir[0] + dir[1] * dir[1] > 0.01;
        let sprint = self.stats.breathe(run && moving, cost, regen, s.dt);
        self.walker.step(s.zone, &FootInput { dir, run: sprint, jump, held, air_jumps: 0 }, &t, s.dt);
        // Interact: the nearest thing in reach and in front, once per press.
        for th in &mut self.things {
            th.wait = (th.wait - s.dt).max(0.0);
        }
        self.near = nearest(&self.things, self.walker.pos, self.walker.yaw, reach);
        if let (true, Some(n)) = (interact, self.near) {
            let th = &mut self.things[n];
            match th.kind {
                Kind::Shrine if th.wait <= 0.0 => {
                    self.stats.heal(heal);
                    th.wait = 3.0;
                    self.uses += 1;
                }
                Kind::Chest if !th.on => {
                    th.on = true;
                    self.stats.gain(chest_xp, level_xp);
                    self.uses += 1;
                }
                Kind::Lever => {
                    th.on = !th.on;
                    // The gate drops into the ground, or comes back up.
                    if let Some(g) = s.zone.bodies.bodies.get_mut(self.gate) {
                        g.pos[1] = if th.on { -1.2 } else { GATE[1] };
                    }
                    self.uses += 1;
                }
                _ => {}
            }
        }
        let look = if s.auto.is_some() { None } else { Some(&self.look) };
        self.fov = self.orbit.drive(s.world, &mut self.cam, look, focus(self.walker.pos), s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.fov);
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        // The things: a lid on the chest (open: tipped back), a ball on the
        // shrine, a handle on the lever (thrown: the other way); a mark over
        // the one in reach.
        const FLAT: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
        for (n, th) in self.things.iter().enumerate() {
            let f = Frame::facing(th.pos, 0.0);
            match th.kind {
                Kind::Chest => f.part(d.rw, &d.paint, MeshId::CUBE, [0.0, if th.on { 0.95 } else { 0.66 }, if th.on { 0.3 } else { 0.0 }], FLAT, [0.9, 0.12, 0.6], BODY),
                Kind::Shrine => f.part(d.rw, &d.paint, MeshId::SPHERE, [0.0, 1.3, 0.0], FLAT, [0.5, 0.5, 0.5], if th.wait > 0.0 { FIXED } else { BODY }),
                Kind::Lever => f.part(d.rw, &d.paint, MeshId::CUBE, [if th.on { -0.25 } else { 0.25 }, 1.15, 0.0], FLAT, [0.5, 0.1, 0.1], BODY),
            }
            if self.near == Some(n) {
                f.part(d.rw, &d.paint, MeshId::CONE, [0.0, 2.1, 0.0], [1.0, 0.0, 0.0, 0.0], [0.3, 0.3, 0.3], MARK);
            }
        }
        // The bars: health, stamina, experience; then a square per level.
        let s = &self.stats;
        let bar = |d: &mut Draw<'_>, row: f32, share: f32| {
            let (x, y, w, h) = (20.0, 20.0 + row * 18.0, 180.0, 10.0);
            let mut quad = |x: f32, w: f32, grey: f32, layer: i16| d.rw.draw_sprite(Sprite { pos: [x + w * 0.5, y + h * 0.5], size: [w, h], rotation: 0.0, cell: cell::SQUARE, color: [grey, grey, grey, 0.9], layer });
            quad(x, w, 0.08, 30);
            quad(x, w * share.clamp(0.0, 1.0), 0.85, 31);
        };
        bar(d, 0.0, s.health / s.max_health.max(1.0));
        bar(d, 1.0, s.stamina / s.max_stamina.max(1.0));
        bar(d, 2.0, s.xp / s.next_level(self.xp_base));
        for k in 0..s.level.min(12) {
            d.rw.draw_sprite(Sprite { pos: [25.0 + k as f32 * 14.0, 82.0], size: [10.0, 10.0], rotation: 0.0, cell: cell::SQUARE, color: [0.85, 0.85, 0.85, 0.9], layer: 31 });
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let s = &self.stats;
        vec![("level", s.level as f32), ("xp", s.xp), ("health", s.health), ("stamina", s.stamina), ("uses", self.uses as f32), ("gate_open", f32::from(u8::from(self.things[2].on)))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_rises_at_each_threshold_and_raises_the_maximums() {
        let mut s = Stats::new(100.0, 60.0, 100.0);
        assert_eq!(s.gain(99.0, 100.0), 0);
        assert_eq!((s.gain(1.0, 100.0), s.level, s.xp), (1, 2, 0.0));
        assert!((s.max_health - 110.0).abs() < 1e-3 && (s.max_stamina - 110.0).abs() < 1e-3);
        // Level 2 needs 200, level 3 needs 300: 520 more is two levels and 20 over.
        assert_eq!((s.gain(520.0, 100.0), s.level, s.xp), (2, 4, 20.0));
        s.heal(1000.0);
        assert_eq!(s.health, s.max_health);
    }

    #[test]
    fn sprinting_drains_stamina_and_none_left_means_walking_until_rested() {
        let mut s = Stats::new(100.0, 100.0, 100.0);
        let dt = 1.0 / 60.0;
        let mut sprinted = 0;
        for _ in 0..600 {
            sprinted += u32::from(s.breathe(true, 30.0, 18.0, dt));
        }
        // 100 stamina at 30 a second is 200 steps; then winded: rest to a fifth, sprint again.
        assert!(sprinted > 200 && sprinted < 420, "{sprinted}");
        let mut s = Stats::new(100.0, 100.0, 100.0);
        for _ in 0..201 {
            s.breathe(true, 30.0, 18.0, dt);
        }
        assert!(s.winded && !s.breathe(true, 30.0, 18.0, dt), "out of breath: it walks");
        for _ in 0..120 {
            s.breathe(false, 30.0, 18.0, dt);
        }
        assert!(!s.winded && s.breathe(true, 30.0, 18.0, dt), "rested: it sprints again");
    }

    #[test]
    fn interact_picks_the_nearest_thing_in_reach_and_in_front() {
        let t = things();
        // Next to the chest, facing it (+x is heading a quarter turn left).
        let near_chest = [CHEST[0] - 1.2, 0.0, CHEST[2]];
        assert_eq!(nearest(&t, near_chest, core::f32::consts::FRAC_PI_2, 2.0), Some(0));
        assert_eq!(nearest(&t, near_chest, -core::f32::consts::FRAC_PI_2, 2.0), None, "its back to it");
        assert_eq!(nearest(&t, START, 0.0, 2.0), None, "out of reach");
        // Between the shrine and the lever, nearer the lever, facing +z.
        assert_eq!(nearest(&t, [-3.0, 0.0, -0.6], 0.0, 6.0), Some(2));
    }
}
