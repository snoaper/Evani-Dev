//! Boat: steer a small boat on the water with a throttle and a rudder. The
//! start of a sailing or boating game.
//!
//! * W S are the throttle, ahead and astern; A D are the rudder.
//! * The hull floats at the surface and bobs: the water pushes it back to
//!   its waterline like a spring, so it rocks when it is set down, when it
//!   speeds up (the bow lifts) and when it hits something.
//! * The rudder turns it only while water flows past it: not at all at
//!   rest, and the other way going astern.
//! * Water drag slows it, gently: it drifts on a long way after the throttle
//!   is let go.
//! * Floating boxes are pushed aside; a tall buoy tips over.
//!
//! The boat is kinematic: a velocity over the water, a height on its spring,
//! and two spheres for the zone, at the bow and the stern, riding a little
//! under the surface. Deterministic: the fixed step only.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{cos, sin};

use crate::camera::{Chase, FOV_Y, action, ease, wrap};
use crate::placeholder::{Frame, boat};
use crate::scenes::water::{SURFACE, float_height};
use crate::telemetry::Player;
use crate::zone::{Scene, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the boat starts: the middle of its waterline, a run from its buoy.
pub const START: V3 = [0.0, SURFACE, -22.0];
/// How high above its waterline it is set down at the start (m): it bobs.
pub const DROP: f32 = 0.25;
/// The sphere at the bow and at the stern (m), how far each is from the
/// middle, and how far under the surface they ride: a tall buoy is hit below
/// its middle, so it tips.
pub const HULL_R: f32 = 0.75;
const HULL_HALF: f32 = 1.3;
pub const DRAUGHT: f32 = 0.3;
/// The starter's own buoy, straight ahead of the start: its place (x, z),
/// its half sizes and its weight against water (percent).
pub const BUOY: [f32; 2] = [0.0, -9.0];
const BUOY_HALF: V3 = [0.3, 1.0, 0.3];
const BUOY_WEIGHT: u32 = 30;

/// The boat's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub throttle: ActionId,
    pub rudder: ActionId,
}

/// The boat's values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sail {
    /// The propeller's push ahead and astern (m/s2).
    pub thrust: f32,
    pub reverse: f32,
    /// Share of its speed the water takes each second, along the hull and
    /// across it: the top speed is the thrust over the first.
    pub drag: f32,
    pub side_drag: f32,
    /// How fast the rudder turns it at speed (rad/s), and the speed at which
    /// the rudder bites fully (m/s).
    pub turn: f32,
    pub bite: f32,
    /// How hard the water pushes it back to its waterline (1/s2), and how
    /// fast the rocking dies down (1/s).
    pub spring: f32,
    pub damping: f32,
    /// How far speed lifts it out of the water (m at 10 m/s).
    pub planing: f32,
    /// Its weight against the boxes (kg).
    pub mass: f32,
}

impl Default for Sail {
    fn default() -> Self {
        Self { thrust: 4.0, reverse: 2.0, drag: 0.5, side_drag: 2.5, turn: 1.0, bite: 3.0, spring: 30.0, damping: 1.6, planing: 0.2, mass: 800.0 }
    }
}

/// The boat's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    thrust: F32Param,
    reverse: F32Param,
    drag: F32Param,
    side_drag: F32Param,
    turn: F32Param,
    bite: F32Param,
    spring: F32Param,
    damping: F32Param,
    planing: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Sail {
        Sail {
            thrust: r.f32(self.thrust),
            reverse: r.f32(self.reverse),
            drag: r.f32(self.drag),
            side_drag: r.f32(self.side_drag),
            turn: r.f32(self.turn),
            bite: r.f32(self.bite),
            spring: r.f32(self.spring),
            damping: r.f32(self.damping),
            planing: r.f32(self.planing),
            mass: r.f32(self.mass),
        }
    }
}

/// What the helm (or the script) asks of the boat this step, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// Astern (-1) to ahead (1).
    pub throttle: f32,
    /// Left (-1) to right (1).
    pub rudder: f32,
}

/// The boat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hull {
    /// The middle of its waterline over the water (x, z) (m).
    pub pos: [f32; 2],
    /// Its heading.
    pub yaw: f32,
    /// Its velocity over the water, (x, z) (m/s).
    pub vel: [f32; 2],
    /// How far its waterline is above the water's surface (m), and how fast
    /// that changes: the bob.
    pub bob: f32,
    pub bob_v: f32,
    /// Bow up and heel as drawn (radians).
    pub pitch: f32,
    pub heel: f32,
    /// The highest and the lowest it has bobbed (m).
    pub bobbed: [f32; 2],
    /// Boxes it has touched, counted once a step.
    pub bumps: u32,
}

impl Hull {
    /// Set down at `pos`, heading `yaw`, [`DROP`] above its waterline.
    pub fn at(pos: [f32; 2], yaw: f32) -> Self {
        Self { pos, yaw, vel: [0.0; 2], bob: DROP, bob_v: 0.0, pitch: 0.0, heel: 0.0, bobbed: [DROP, DROP], bumps: 0 }
    }

    /// Its speed along its heading (m/s; negative astern).
    pub fn forward_speed(&self) -> f32 {
        self.vel[0] * sin(self.yaw) + self.vel[1] * cos(self.yaw)
    }

    /// The middle of its waterline in the world.
    pub fn place(&self) -> V3 {
        [self.pos[0], SURFACE + self.bob, self.pos[1]]
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Sail, dt: f32) {
        let (throttle, rudder) = (c.throttle.clamp(-1.0, 1.0), c.rudder.clamp(-1.0, 1.0));
        // Along and across the hull: the propeller, and the water's drag.
        let (f, left) = ([sin(self.yaw), cos(self.yaw)], [cos(self.yaw), -sin(self.yaw)]);
        let mut fwd = self.vel[0] * f[0] + self.vel[1] * f[1];
        let mut lat = self.vel[0] * left[0] + self.vel[1] * left[1];
        let was = fwd;
        fwd += throttle * if throttle >= 0.0 { t.thrust } else { t.reverse } * dt;
        fwd -= fwd * ease(t.drag, dt);
        lat -= lat * ease(t.side_drag, dt);
        // The rudder bites only with water flowing past it: nothing at
        // rest, and the other way going astern.
        let rate = -rudder * t.turn * (fwd / t.bite.max(0.1)).clamp(-1.0, 1.0);
        self.yaw = wrap(self.yaw + rate * dt);
        self.vel = [f[0] * fwd + left[0] * lat, f[1] * fwd + left[1] * lat];
        self.pos[0] += self.vel[0] * dt;
        self.pos[1] += self.vel[1] * dt;
        // The bob: the water pushes it back to where it floats, which is a
        // little higher the faster it goes.
        let floats = t.planing * (fwd * fwd / 100.0).min(2.0);
        self.bob_v += (t.spring * (floats - self.bob) - t.damping * self.bob_v) * dt;
        self.bob += self.bob_v * dt;
        // The bow and the stern: out of boxes; what they ram is pushed and
        // pushes back (half the boat's weight is on each).
        let f = [sin(self.yaw), cos(self.yaw)];
        let y = SURFACE - DRAUGHT + self.bob;
        let vel3 = [self.vel[0], self.bob_v, self.vel[1]];
        let mut shift = [0.0f32; 3];
        let mut hits = 0;
        for side in [1.0f32, -1.0] {
            let at = [self.pos[0] + f[0] * HULL_HALF * side, y, self.pos[1] + f[1] * HULL_HALF * side];
            let mut c3 = at;
            let touch = zone.bump(&mut c3, HULL_R, vel3, t.mass * 0.5);
            for k in 0..3 {
                shift[k] += (c3[k] - at[k]) * 0.5;
            }
            let into = (self.vel[0] * touch.wall[0] + self.vel[1] * touch.wall[2]).min(0.0);
            self.vel[0] += touch.recoil[0] * 0.5 - touch.wall[0] * into;
            self.vel[1] += touch.recoil[2] * 0.5 - touch.wall[2] * into;
            // A knock from below or above rocks it.
            self.bob_v += touch.recoil[1] * 0.5;
            hits += touch.hits;
        }
        self.pos[0] += shift[0];
        self.pos[1] += shift[2];
        self.bob += shift[1];
        self.bumps += u32::from(hits > 0);
        self.bobbed = [self.bobbed[0].max(self.bob), self.bobbed[1].min(self.bob)];
        // As drawn: the bow lifts as it speeds up, and it heels out of a turn.
        let surge = (fwd - was) / dt.max(1e-4);
        let want = (0.012 * fwd.max(0.0) + 0.03 * surge).clamp(-0.12, 0.25) + self.bob_v * 0.15;
        self.pitch += (want - self.pitch) * ease(5.0, dt);
        self.heel += ((rate * fwd * 0.04).clamp(-0.3, 0.3) - self.heel) * ease(4.0, dt);
    }
}

/// The starter's state.
pub struct Boat {
    actions: Actions,
    tune: Tune,
    pub hull: Hull,
    pub cam: Chase,
    view: [f32; 3],
    top_speed: f32,
}

/// The touch layout: a rudder stick on the left, a throttle stick on the
/// right and the pause button; all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::horizontal("rudder", "rudder").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Rudder"))
        .stick(Stick::vertical("throttle", "throttle").dynamic(TouchZone::RIGHT_HALF).at(Anchor::BottomRight, 8.0, 16.0).label("Throttle"))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.boat.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Boat, PluginError> {
    let actions = Actions {
        // Stick up is ahead: the axis is negative ahead, as a stick gives it.
        throttle: action(kit, ActionDef::axis("throttle", &["keys:KeyW/KeyS", "keys:ArrowUp/ArrowDown", "pad:axis:1"]), "Throttle ahead and astern.")?,
        rudder: action(kit, ActionDef::axis("rudder", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Rudder left and right.")?,
    };
    kit.touch_controls(touch_layout())?;
    let d = Sail::default();
    let p = |n: &str| format!("{prefix}.boat.{n}");
    let tune = Tune {
        thrust: kit.param_f32(ParamDef::f32(&p("thrust"), d.thrust).range(0.5, 30.0).unit("m/s2").describe("The propeller's push ahead (the top speed is this over the drag)"))?,
        reverse: kit.param_f32(ParamDef::f32(&p("reverse_thrust"), d.reverse).range(0.0, 30.0).unit("m/s2").describe("The propeller's push astern"))?,
        drag: kit.param_f32(ParamDef::f32(&p("drag"), d.drag).range(0.05, 8.0).unit("1/s").describe("Share of its speed along the hull the water takes each second (lower: it drifts on further)"))?,
        side_drag: kit.param_f32(ParamDef::f32(&p("side_drag"), d.side_drag).range(0.1, 20.0).unit("1/s").describe("The same across the hull (higher: it slips sideways less)"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(0.1, 4.0).unit("rad/s").describe("How fast the rudder turns it at speed"))?,
        bite: kit.param_f32(ParamDef::f32(&p("rudder_bite_speed"), d.bite).range(0.2, 20.0).unit("m/s").describe("The speed at which the rudder bites fully (it does nothing at rest)"))?,
        spring: kit.param_f32(ParamDef::f32(&p("bob_spring"), d.spring).range(2.0, 200.0).unit("1/s2").describe("How hard the water pushes it back to its waterline (higher: a quicker bob)"))?,
        damping: kit.param_f32(ParamDef::f32(&p("bob_damping"), d.damping).range(0.0, 20.0).unit("1/s").describe("How fast its rocking dies down"))?,
        planing: kit.param_f32(ParamDef::f32(&p("planing"), d.planing).range(0.0, 1.0).unit("m").describe("How far speed lifts it out of the water (at 10 m/s)"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 20000.0).unit("kg").describe("Its weight against the boxes it rams"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 9.0).range(2.0, 30.0).unit("m").describe("How far behind the chase camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 3.4).range(0.5, 15.0).unit("m").describe("How high the chase camera sits"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 3.0).range(0.5, 30.0).unit("1/s").describe("How fast the camera swings round behind the boat (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Boat { actions, tune, hull: Hull::at([START[0], START[2]], 0.0), cam: Chase::behind(START, 0.0), view: [9.0, 3.4, FOV_Y], top_speed: 0.0 })
}

const DRIFT: Controls = Controls { throttle: 0.0, rudder: 0.0 };
const AHEAD: Controls = Controls { throttle: 1.0, rudder: 0.0 };

/// The automatic run: set down on the water (it bobs), full ahead into its
/// own buoy (it is knocked flat, then comes back up as the boat shoves it
/// on: a floating box has no face to rest on), a turn to the right under
/// way, then the throttle let go and a long drift.
const SCRIPT: &[(u32, Controls)] = &[(60, DRIFT), (260, AHEAD), (90, Controls { rudder: 1.0, ..AHEAD }), (200, DRIFT)];

impl Mechanic for Boat {
    fn id(&self) -> &'static str {
        "boat"
    }

    fn scene(&self) -> Scene {
        Scene::Water
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.hull = Hull::at([START[0], START[2]], 0.0);
        self.cam = Chase::behind(START, 0.0);
        self.top_speed = 0.0;
        // Its own buoy, straight ahead: tall, riding high.
        zone.add(Body::dynamic([BUOY[0], float_height(BUOY_HALF, BUOY_WEIGHT), BUOY[1]], BUOY_HALF, 12.0).tagged(BUOY_WEIGHT));
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, lag) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = [r.f32(self.tune.cam_distance), r.f32(self.tune.cam_height), r.f32(self.tune.fov)];
            (self.tune.values(&r), r.f32(self.tune.cam_lag))
        };
        let controls = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                Controls { throttle: -i.value(self.actions.throttle), rudder: i.value(self.actions.rudder) }
            }
        };
        self.hull.step(s.zone, &controls, &t, s.dt);
        self.top_speed = self.top_speed.max(self.hull.forward_speed());
        // The camera follows over the still water, not the bob.
        self.cam.follow([self.hull.pos[0], SURFACE, self.hull.pos[1]], self.hull.yaw, lag, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.hull.place(), on_box: None }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.view[0], self.view[1], self.view[2]);
        let h = &self.hull;
        boat(d.rw, &d.paint, &Frame::tilted(h.place(), h.yaw, h.pitch, h.heel));
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let h = &self.hull;
        vec![("top_speed", self.top_speed), ("speed", h.forward_speed()), ("bob_high", h.bobbed[0]), ("bob_low", h.bobbed[1]), ("bumps", h.bumps as f32), ("heading", h.yaw)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Open water, away from every floating box.
    const OPEN: [f32; 2] = [18.0, -22.0];

    fn run(b: &mut Hull, z: &mut Zone, c: Controls, seconds: f32) {
        let t = Sail::default();
        for _ in 0..(seconds * 60.0) as u32 {
            b.step(z, &c, &t, DT);
            z.step(DT);
        }
    }

    #[test]
    fn it_floats_at_the_surface_and_bobs_when_it_is_set_down() {
        let mut z = Zone::new(Scene::Water);
        let mut b = Hull::at(OPEN, 0.0);
        // Set down above its waterline: it dips under it and comes back up, more than once.
        let mut crossings = 0;
        let mut above = true;
        let t = Sail::default();
        for _ in 0..360 {
            b.step(&mut z, &DRIFT, &t, DT);
            if (b.bob > 0.0) != above {
                above = !above;
                crossings += 1;
            }
        }
        assert!(crossings >= 3, "it rocks about its waterline: {crossings} crossings, {b:?}");
        assert!(b.bobbed[1] < -0.05 && b.bobbed[0] == DROP, "{b:?}");
        // And the rocking dies down: it lies at its waterline.
        run(&mut b, &mut z, DRIFT, 6.0);
        assert!(b.bob.abs() < 0.01 && b.bob_v.abs() < 0.01 && b.pos == OPEN, "{b:?}");
    }

    #[test]
    fn the_rudder_turns_it_only_while_it_moves() {
        let mut z = Zone::new(Scene::Water);
        let mut b = Hull::at(OPEN, 0.0);
        run(&mut b, &mut z, Controls { rudder: 1.0, ..DRIFT }, 2.0);
        assert_eq!(b.yaw, 0.0, "at rest the rudder does nothing");
        run(&mut b, &mut z, AHEAD, 3.0);
        run(&mut b, &mut z, Controls { rudder: 1.0, ..AHEAD }, 1.0);
        assert!(b.yaw < -0.7, "under way, right rudder lowers the heading: {}", b.yaw);
        // Going astern the same rudder turns it the other way.
        let mut b = Hull::at([18.0, -10.0], 0.0);
        run(&mut b, &mut z, Controls { throttle: -1.0, ..DRIFT }, 4.0);
        run(&mut b, &mut z, Controls { throttle: -1.0, rudder: 1.0 }, 1.0);
        assert!(b.forward_speed() < -1.0 && b.yaw > 0.3, "{b:?}");
    }

    #[test]
    fn drag_limits_its_speed_and_it_drifts_on_after_the_throttle_is_let_go() {
        let mut z = Zone::new(Scene::Water);
        // The basin is 60 m across: five seconds from near its edge bring it
        // most of the way to its top speed, the thrust over the drag (8 m/s).
        let mut b = Hull::at([18.0, -27.0], 0.0);
        run(&mut b, &mut z, AHEAD, 5.0);
        let top = b.forward_speed();
        assert!(top > 7.0 && top < 8.0, "nearing the thrust over the drag: {top}");
        let from = b.pos[1];
        run(&mut b, &mut z, DRIFT, 2.0);
        assert!(b.forward_speed() > top * 0.3, "still under way two seconds on: {}", b.forward_speed());
        run(&mut b, &mut z, DRIFT, 12.0);
        assert!(b.forward_speed() < 0.1 && b.pos[1] - from > 10.0, "then it lies still, {} m on", b.pos[1] - from);
    }

    #[test]
    fn a_rammed_buoy_tips_and_a_floating_cube_is_pushed_aside() {
        // The basin's tall buoy at (6, 6), rammed from the south.
        let mut z = Zone::new(Scene::Water);
        let mut b = Hull::at([6.0, -8.0], 0.0);
        run(&mut b, &mut z, AHEAD, 4.5);
        for _ in 0..240 {
            z.step(DT);
        }
        assert!(z.knocked() >= 1 && b.bumps >= 1, "the buoy went over: {} knocked, {b:?}", z.knocked());
        // The floating cube at (5, -10), pushed along from the west.
        let mut z = Zone::new(Scene::Water);
        let cube = z.bodies.bodies.iter().position(|x| !x.is_fixed() && x.pos[0] == 5.0 && x.pos[2] == -10.0).unwrap();
        let mut b = Hull::at([-6.0, -10.0], core::f32::consts::FRAC_PI_2);
        run(&mut b, &mut z, AHEAD, 5.0);
        let at = z.bodies.bodies[cube].pos;
        assert!(at[0] > 6.0 && (at[1] - SURFACE).abs() < 0.6, "pushed along and still afloat: {at:?}");
        assert!(z.moved() >= 1);
    }
}
