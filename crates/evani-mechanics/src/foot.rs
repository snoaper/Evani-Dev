//! The on-foot controller the walking starters share: a biped that speeds
//! up and slows down, turns to face where it goes, jumps (with coyote time,
//! a jump buffer, a short hop when the button is let go and optional air
//! jumps), stands on the ground, ramps, steps and boxes, and pushes the free
//! boxes it walks into.
//!
//! The biped is two spheres for the zone ([`Zone::stand`] for its feet,
//! [`Zone::bump`] for its chest); the game keeps its velocity, gravity and
//! input, here in [`Walker::step`]. Deterministic: the fixed step only.

use evani_core::input::{ActionDef, ActionId};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::atan2;

use crate::camera::{action, wrap};
use crate::zone::Zone;

/// The feet sphere's radius and the chest sphere's height and radius (m):
/// together they cover a biped 1.75 m tall.
pub const FEET_R: f32 = 0.35;
pub const CHEST_Y: f32 = 1.4;
pub const CHEST_R: f32 = 0.35;
/// The chest sphere's height while it ducks (m): the biped is then under 1 m tall.
pub const DUCK_Y: f32 = 0.6;
/// How far the feet reach down to stay on a slope or a step down (m).
pub const SNAP: f32 = 0.14;

/// The walking actions.
#[derive(Debug, Clone, Copy)]
pub struct FootActions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub run: ActionId,
    pub jump: ActionId,
}

/// Register the walking actions; `run` says what the run button does here.
pub fn foot_actions(kit: &mut PluginContext, run: &str) -> Result<FootActions, PluginError> {
    Ok(FootActions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Move left and right.")?,
        move_y: action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Move forward and back.")?,
        run: action(kit, ActionDef::button("run", &["key:ShiftLeft", "key:ShiftRight", "pad:button:5"]), run)?,
        jump: action(kit, ActionDef::button("jump", &["key:Space", "pad:button:0"]), "Jump.")?,
    })
}

/// The walking values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foot {
    /// Walking and running speed (m/s).
    pub walk: f32,
    pub run: f32,
    /// How fast it reaches that speed, and stops (m/s2).
    pub accel: f32,
    /// The share of that it keeps in the air (0 to 1).
    pub air: f32,
    /// How fast it turns to face where it goes (rad/s).
    pub turn: f32,
    /// Take-off speed of a jump (m/s) and the pull back down (m/s2).
    pub jump: f32,
    pub gravity: f32,
    /// A jump still counts this long after walking off an edge (s).
    pub coyote: f32,
    /// A press this long before landing still jumps (s).
    pub buffer: f32,
    /// Gravity is this many times stronger while rising with the button let go.
    pub release: f32,
    /// Its weight against the boxes it pushes (kg).
    pub mass: f32,
}

impl Default for Foot {
    fn default() -> Self {
        Self { walk: 4.0, run: 7.0, accel: 30.0, air: 0.35, turn: 12.0, jump: 6.5, gravity: 18.0, coyote: 0.12, buffer: 0.12, release: 2.5, mass: 70.0 }
    }
}

/// The walking values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct FootTune {
    pub walk: F32Param,
    pub run: F32Param,
    pub accel: F32Param,
    pub air: F32Param,
    pub turn: F32Param,
    pub jump: F32Param,
    pub gravity: F32Param,
    pub coyote: F32Param,
    pub buffer: F32Param,
    pub release: F32Param,
    pub mass: F32Param,
}

/// Register the walking parameters under `prefix` (`kit.<id>.<mechanic>`),
/// starting from `d`.
pub fn foot_tune(kit: &mut PluginContext, prefix: &str, d: Foot) -> Result<FootTune, PluginError> {
    tune(kit, prefix, d, true)
}

/// [`foot_tune`] for a starter with no run button: one parameter, `speed`
/// (from `d.walk`), is both its walking and its running speed.
pub fn foot_tune_one_speed(kit: &mut PluginContext, prefix: &str, d: Foot) -> Result<FootTune, PluginError> {
    tune(kit, prefix, d, false)
}

fn tune(kit: &mut PluginContext, prefix: &str, d: Foot, run_button: bool) -> Result<FootTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    let (walk, run) = if run_button {
        let walk = kit.param_f32(ParamDef::f32(&p("walk_speed"), d.walk).range(0.5, 12.0).unit("m/s").describe("Walking speed"))?;
        (walk, kit.param_f32(ParamDef::f32(&p("run_speed"), d.run).range(0.5, 20.0).unit("m/s").describe("Speed while the run button is held"))?)
    } else {
        let speed = kit.param_f32(ParamDef::f32(&p("speed"), d.walk).range(0.5, 20.0).unit("m/s").describe("Its speed along the ground"))?;
        (speed, speed)
    };
    Ok(FootTune {
        walk,
        run,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), d.accel).range(2.0, 120.0).unit("m/s2").describe("How fast it reaches its speed and stops"))?,
        air: kit.param_f32(ParamDef::f32(&p("air_control"), d.air).range(0.0, 1.0).describe("The share of that it keeps in the air"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(1.0, 40.0).unit("rad/s").describe("How fast it turns to face where it goes"))?,
        jump: kit.param_f32(ParamDef::f32(&p("jump_speed"), d.jump).range(0.0, 15.0).unit("m/s").describe("Take-off speed of a jump"))?,
        gravity: kit.param_f32(ParamDef::f32(&p("gravity"), d.gravity).range(1.0, 60.0).unit("m/s2").describe("The pull back down"))?,
        coyote: kit.param_f32(ParamDef::f32(&p("coyote_time"), d.coyote).range(0.0, 0.5).unit("s").describe("A jump still counts this long after walking off an edge"))?,
        buffer: kit.param_f32(ParamDef::f32(&p("jump_buffer"), d.buffer).range(0.0, 0.5).unit("s").describe("A press this long before landing still jumps"))?,
        release: kit.param_f32(ParamDef::f32(&p("jump_release"), d.release).range(1.0, 6.0).unit("x").describe("Gravity while rising with the jump button let go (a short press is a short hop)"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(5.0, 300.0).unit("kg").describe("Its weight against the boxes it pushes"))?,
    })
}

impl FootTune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Foot {
        Foot {
            walk: r.f32(self.walk),
            run: r.f32(self.run),
            accel: r.f32(self.accel),
            air: r.f32(self.air),
            turn: r.f32(self.turn),
            jump: r.f32(self.jump),
            gravity: r.f32(self.gravity),
            coyote: r.f32(self.coyote),
            buffer: r.f32(self.buffer),
            release: r.f32(self.release),
            mass: r.f32(self.mass),
        }
    }
}

/// What the player (or the script) asks of the biped this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FootInput {
    /// Where to go on the ground, (x, z), up to length 1.
    pub dir: [f32; 2],
    pub run: bool,
    /// The jump button went down this step.
    pub jump: bool,
    /// The jump button is down.
    pub held: bool,
    /// Jumps allowed in the air after the first (a double jump: 1).
    pub air_jumps: u8,
}

/// The biped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
    /// Its feet (m).
    pub pos: V3,
    pub vel: V3,
    /// The heading it faces.
    pub yaw: f32,
    pub grounded: bool,
    /// The free box it stands on.
    pub on_box: Option<usize>,
    /// Jumps made since it last stood.
    pub jumps: u8,
    /// Distance walked on the ground (m): the limbs swing by it.
    pub stride: f32,
    /// Ducked (a slide): its chest is held low, at [`DUCK_Y`], so it passes
    /// under what a standing biped runs into.
    pub duck: bool,
    coyote: f32,
    buffer: f32,
}

impl Walker {
    /// Standing at `pos`, facing `yaw`.
    pub fn at(pos: V3, yaw: f32) -> Self {
        Self { pos, vel: [0.0; 3], yaw, grounded: true, on_box: None, jumps: 0, stride: 0.0, duck: false, coyote: 0.0, buffer: 0.0 }
    }

    /// Its speed along the ground (m/s).
    pub fn speed(&self) -> f32 {
        (self.vel[0] * self.vel[0] + self.vel[2] * self.vel[2]).sqrt()
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, i: &FootInput, t: &Foot, dt: f32) {
        // Along the ground: speed up or slow down towards the wanted velocity.
        let len = (i.dir[0] * i.dir[0] + i.dir[1] * i.dir[1]).sqrt();
        let k = if len > 1.0 { 1.0 / len } else { 1.0 };
        let top = if i.run { t.run } else { t.walk };
        let want = [i.dir[0] * k * top, i.dir[1] * k * top];
        let gap = [want[0] - self.vel[0], want[1] - self.vel[2]];
        let far = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt();
        let rate = t.accel * if self.grounded { 1.0 } else { t.air } * dt;
        let part = if far > rate { rate / far } else { 1.0 };
        self.vel[0] += gap[0] * part;
        self.vel[2] += gap[1] * part;

        // Jump: the ground is remembered for `coyote` seconds, a press for `buffer` seconds.
        self.coyote = if self.grounded { t.coyote } else { (self.coyote - dt).max(0.0) };
        self.buffer = if i.jump { t.buffer } else { (self.buffer - dt).max(0.0) };
        let mut jumped = false;
        if i.jump && self.coyote <= 0.0 && i.air_jumps > 0 && self.jumps < 1 + i.air_jumps {
            // In the air: the next of its air jumps (walking off an edge spends the first jump).
            self.jumps = self.jumps.max(1) + 1;
            jumped = true;
        } else if self.buffer > 0.0 && self.coyote > 0.0 {
            self.jumps = 1;
            jumped = true;
        }
        if jumped {
            self.vel[1] = t.jump;
            self.coyote = 0.0;
            self.buffer = 0.0;
            self.grounded = false;
        }

        // Gravity (stronger while rising with the button let go: a short hop), then move.
        let rising_free = self.vel[1] > 0.0 && !i.held;
        self.vel[1] -= t.gravity * if rising_free { t.release } else { 1.0 } * dt;
        for k in 0..3 {
            self.pos[k] += self.vel[k] * dt;
        }

        // Feet: onto the ground and box tops, out of box sides, pushing the free ones.
        // Reaching down a little keeps it on a slope it walks down.
        let reach = if self.grounded { SNAP } else { 0.0 };
        let mut feet = [self.pos[0], self.pos[1] + FEET_R - reach, self.pos[2]];
        let a = zone.stand(&mut feet, FEET_R, self.vel, t.mass);
        if !a.grounded {
            feet[1] += reach;
        }
        self.pos = [feet[0], feet[1] - FEET_R, feet[2]];
        // Chest: out of anything taller (held low while it ducks).
        let chest_y = if self.duck { DUCK_Y } else { CHEST_Y };
        let mut chest = [self.pos[0], self.pos[1] + chest_y, self.pos[2]];
        let b = zone.bump(&mut chest, CHEST_R, self.vel, t.mass);
        self.pos = [chest[0], chest[1] - chest_y, chest[2]];
        for touch in [a, b] {
            // What it pushed pushes back; it stops moving into a wall.
            let into = self.vel[0] * touch.wall[0] + self.vel[1] * touch.wall[1] + self.vel[2] * touch.wall[2];
            for k in 0..3 {
                self.vel[k] += touch.recoil[k] - touch.wall[k] * into.min(0.0);
            }
        }
        self.grounded = a.grounded && !jumped && self.vel[1] <= 0.0;
        self.on_box = if self.grounded { a.on_box } else { None };
        if self.grounded {
            self.vel[1] = 0.0;
            self.jumps = 0;
            self.stride += self.speed() * dt;
        }

        // Face where it goes.
        if len > 0.1 {
            let turn = wrap(atan2(i.dir[0], i.dir[1]) - self.yaw);
            let step = t.turn * dt;
            self.yaw = wrap(self.yaw + turn.clamp(-step, step));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn walk(w: &mut Walker, z: &mut Zone, i: FootInput, seconds: f32) {
        let t = Foot::default();
        for _ in 0..(seconds * 60.0) as u32 {
            w.step(z, &i, &t, DT);
            z.step(DT);
        }
    }

    #[test]
    fn it_reaches_walk_and_run_speed_stops_and_faces_where_it_goes() {
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([15.0, 0.0, -15.0], 0.0);
        walk(&mut w, &mut z, FootInput { dir: [1.0, 0.0], ..Default::default() }, 1.0);
        assert!((w.speed() - 4.0).abs() < 0.05 && w.grounded, "{w:?}");
        assert!((w.yaw - core::f32::consts::FRAC_PI_2).abs() < 0.02, "faces +x: {}", w.yaw);
        walk(&mut w, &mut z, FootInput { dir: [1.0, 0.0], run: true, ..Default::default() }, 1.0);
        assert!((w.speed() - 7.0).abs() < 0.05, "{w:?}");
        walk(&mut w, &mut z, FootInput::default(), 0.5);
        assert!(w.speed() < 0.01, "{w:?}");
    }

    #[test]
    fn a_jump_needs_the_ground_once_per_press_with_coyote_time_and_a_buffer() {
        let t = Foot::default();
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([15.0, 0.0, -15.0], 0.0);
        let press = FootInput { jump: true, held: true, ..Default::default() };
        let hold = FootInput { held: true, ..Default::default() };
        w.step(&mut z, &press, &t, DT);
        assert!(!w.grounded && w.vel[1] > 6.0);
        // A second press in the air does nothing (no air jumps asked for).
        let mut top = 0.0f32;
        for k in 0..90 {
            w.step(&mut z, if k == 10 { &press } else { &hold }, &t, DT);
            top = top.max(w.pos[1]);
        }
        assert!(w.grounded && w.pos[1].abs() < 1e-3, "{w:?}");
        assert!((top - 6.5 * 6.5 / 36.0).abs() < 0.08, "one jump's height: {top}");
        // A short press is a short hop.
        w.step(&mut z, &press, &t, DT);
        let mut hop = 0.0f32;
        for _ in 0..90 {
            w.step(&mut z, &FootInput::default(), &t, DT);
            hop = hop.max(w.pos[1]);
        }
        assert!(hop < top * 0.6, "short hop {hop} against {top}");
        // The buffer: a press just before landing jumps on landing.
        w.step(&mut z, &press, &t, DT);
        let mut jumps = 1;
        let mut was = w.grounded;
        for k in 0..200 {
            // Pressed again 3 steps before it lands (the first jump lasts about 43 steps).
            w.step(&mut z, if k == 39 { &press } else { &hold }, &t, DT);
            if was && !w.grounded {
                jumps += 1;
            }
            was = w.grounded;
        }
        assert_eq!(jumps, 2, "the buffered press jumped once on landing");
        // An air jump, when the mechanic allows one.
        let air = FootInput { jump: true, held: true, air_jumps: 1, ..Default::default() };
        w.step(&mut z, &press, &t, DT);
        for _ in 0..15 {
            w.step(&mut z, &hold, &t, DT);
        }
        let before = w.vel[1];
        w.step(&mut z, &air, &t, DT);
        assert!(w.vel[1] > before + 3.0 && w.jumps == 2, "{w:?}");
        w.step(&mut z, &air, &t, DT);
        assert_eq!(w.jumps, 2, "only one air jump");
    }

    #[test]
    fn coyote_time_jumps_just_after_walking_off_an_edge_and_the_buffer_keeps_a_later_press_for_landing() {
        let t = Foot::default();
        let walk = FootInput { dir: [1.0, 0.0], held: true, ..Default::default() };
        let press = FootInput { jump: true, ..walk };
        // Walk +x off the low wide box (x -1 to 1, top 0.6); `late` steps after
        // its feet leave the box, press jump. What the press does: whether it
        // jumped at once, and how many steps later it jumped instead (none).
        let off_then_press = |late: u32| {
            let mut z = Zone::new(Scene::Shared);
            let mut w = Walker::at([0.0, 0.6, 0.0], core::f32::consts::FRAC_PI_2);
            let mut n = 0;
            while w.grounded && n < 120 {
                w.step(&mut z, &walk, &t, DT);
                z.step(DT);
                n += 1;
            }
            assert!(!w.grounded && w.pos[0] > 1.0 && w.jumps == 0, "it walked off the far edge: {w:?}");
            for _ in 0..late {
                w.step(&mut z, &walk, &t, DT);
                z.step(DT);
            }
            w.step(&mut z, &press, &t, DT);
            z.step(DT);
            let at_once = w.jumps == 1 && w.vel[1] > t.jump * 0.9;
            let mut later = None;
            for k in 1..30 {
                let was = w.jumps;
                w.step(&mut z, &walk, &t, DT);
                z.step(DT);
                if w.jumps > was && later.is_none() {
                    later = Some(k);
                }
            }
            (at_once, later, w)
        };
        // Within coyote time (0.12 s, 7 steps) the press still jumps.
        for late in [0, 3, 6] {
            let (at_once, later, w) = off_then_press(late);
            assert!(at_once && later.is_none(), "{late} steps off the edge it still jumps, once: {w:?}");
        }
        // Past it, the press does not jump in the air; the buffer (0.12 s)
        // keeps it, and it jumps as it lands on the ground, 0.6 m down.
        let (at_once, later, w) = off_then_press(10);
        assert!(!at_once, "no jump in the air 10 steps after the edge: {w:?}");
        assert!(later.is_some_and(|k| k <= 7), "the buffered press jumped on landing: {later:?}, {w:?}");
    }

    #[test]
    fn a_ducked_biped_passes_under_a_bar_that_stops_it_standing() {
        // A fixed bar across the way, its underside 1.1 m up.
        let pass = |duck: bool| {
            let mut z = Zone::new(Scene::Shared);
            z.add(evani_physics::bodies::Body::fixed([20.0, 1.25, -20.0], [0.15, 0.15, 2.0]));
            let mut w = Walker::at([17.0, 0.0, -20.0], 0.0);
            w.duck = duck;
            walk(&mut w, &mut z, FootInput { dir: [1.0, 0.0], ..Default::default() }, 2.0);
            w.pos[0]
        };
        assert!(pass(false) < 20.0, "standing, the bar stops it: {}", pass(false));
        assert!(pass(true) > 22.0, "ducked, it passes under: {}", pass(true));
    }

    #[test]
    fn it_walks_up_the_ramp_and_stands_on_the_platform() {
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([-10.0, 0.0, 4.0], 0.0);
        walk(&mut w, &mut z, FootInput { dir: [0.0, 1.0], ..Default::default() }, 3.2);
        assert!(w.grounded && (w.pos[1] - 2.0).abs() < 0.02 && w.pos[2] > 14.0, "on the platform: {w:?}");
        // And back down without leaving the slope.
        let t = Foot::default();
        let mut air = 0;
        for _ in 0..150 {
            w.step(&mut z, &FootInput { dir: [0.0, -1.0], ..Default::default() }, &t, DT);
            air += u32::from(!w.grounded);
        }
        assert!(air < 6 && w.pos[1] < 0.6, "it keeps its feet on the ramp going down: {air} steps in the air, {w:?}");
    }

    #[test]
    fn it_lands_on_a_box_pushes_a_cube_and_is_stopped_by_a_step() {
        let mut z = Zone::new(Scene::Shared);
        let cube = z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.pos == [-4.0, 0.5, 3.0]).unwrap();
        // Onto the low wide box from above.
        let mut w = Walker::at([0.0, 2.0, 0.0], 0.0);
        w.grounded = false;
        walk(&mut w, &mut z, FootInput::default(), 1.5);
        assert!(w.grounded && w.on_box.is_some() && (w.pos[1] - 0.6).abs() < 0.03, "{w:?}");
        // Into the first cube of the row (at x = -4, z = 3) from the +x side.
        let mut w = Walker::at([-1.5, 0.0, 3.0], 0.0);
        walk(&mut w, &mut z, FootInput { dir: [-1.0, 0.0], ..Default::default() }, 1.5);
        assert!(z.bodies.bodies[cube].pos[0] < -4.5, "the cube was pushed along: {:?}", z.bodies.bodies[cube].pos);
        assert!(w.pos[0] > z.bodies.bodies[cube].pos[0] + 0.5, "and it never passed through it: {w:?}");
        // Into the side of the tallest step (x 7.5 to 10.5 at z = 5): stopped.
        let mut w = Walker::at([5.0, 0.0, 5.0], 0.0);
        walk(&mut w, &mut z, FootInput { dir: [1.0, 0.0], ..Default::default() }, 2.0);
        assert!(w.pos[0] < 7.5 - FEET_R + 0.01 && w.speed() < 0.6, "{w:?}");
    }
}
