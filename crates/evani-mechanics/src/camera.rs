//! The cameras the starters share, and the look input that turns them.
//!
//! * [`LookActions`]: turn with the arrow keys or the pad's right stick, and
//!   with the mouse while it is held, through the pointer lock (asked for
//!   only after a click inside the game) or on a touch look pad.
//! * [`Orbit`]: a third-person camera that circles its target and never goes
//!   under the ground; with [`Orbit::clear`] it also comes in front of a
//!   box, a ramp or a step that stands between it and its target, so it is
//!   never inside or under one either.
//! * [`Cam`] and [`cam_tune`]: the Explore orbit camera's own values (its
//!   look height, tilt limits and room-keeping), for the starters that use it.
//! * [`ExploreCam`]: the Explore orbit camera whole ([`Orbit`] with its tilt
//!   limits, look height and room-keeping as parameters), for every walking
//!   starter seen the way Explore is.
//! * [`Chase`]: a camera that follows behind a vehicle with a smooth lag.
//! * [`TopDown`] and [`top_down_tune`]: the Top-down camera, high above and
//!   a little back, following with a lag; [`by_picture`] turns a stick into
//!   a way on the ground as that camera shows it.
//!
//! Headings are radians; heading 0 looks along +z and a left turn raises it
//! (forward is `(sin, 0, cos)`), as the engine's other kits have it.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::input::{ActionDef, ActionId, BindingParseError, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::TouchControls;
use evani_physics::bodies::{Bodies, Body, Quat, V3};
use evani_physics::collide::trig::{cos, radians, sin};

/// The starters' vertical field of view (degrees).
pub const FOV_Y: f32 = 55.0;
/// The lowest a camera's eye goes (m above the ground).
pub const MIN_EYE: f32 = 0.3;
/// How far an orbit camera tilts below level and above it (degrees), unless
/// a starter gives its own limits ([`Orbit::turn_within`]).
pub const PITCH_MIN: f32 = -8.0;
pub const PITCH_MAX: f32 = 80.0;
/// The nearest an orbit camera comes to its target when something stands
/// close behind it (m): it never sits on the point it looks at.
pub const NEAR: f32 = 0.2;

/// Register one action with what it does.
pub fn action(kit: &mut PluginContext, def: Result<ActionDef, BindingParseError>, what: &str) -> Result<ActionId, PluginError> {
    let def = def.map_err(|e| e.to_string())?;
    Ok(kit.action(def.describe(what)))
}

/// An angle brought back into `-pi..pi`.
pub fn wrap(a: f32) -> f32 {
    use core::f32::consts::{PI, TAU};
    a - TAU * ((a + PI) / TAU).floor()
}

/// How far to move this step to close a gap at `rate` per second (0 to 1).
pub fn ease(rate: f32, dt: f32) -> f32 {
    (rate * dt).clamp(0.0, 1.0)
}

/// The point of the ground (height 0) under a pointer: `pose` is the camera,
/// `viewport` the view's size and `pointer` the pointer's place in it, both
/// in CSS pixels from the top-left. None when the view has no size yet (a
/// headless run), or the pointer is on the sky.
pub fn ground_under(pose: &CameraPose, viewport: [f32; 2], pointer: [f32; 2]) -> Option<V3> {
    if viewport[0] < 1.0 || viewport[1] < 1.0 {
        return None;
    }
    let unit = |v: V3| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        (l > 1e-6).then(|| [v[0] / l, v[1] / l, v[2] / l])
    };
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let f = unit([pose.target[0] - pose.eye[0], pose.target[1] - pose.eye[1], pose.target[2] - pose.eye[2]])?;
    let right = unit(cross(f, pose.up))?;
    let up = cross(right, f);
    let half = radians(pose.fov_y_deg * 0.5);
    let tan = sin(half) / cos(half).max(1e-6);
    let x = (pointer[0] / viewport[0] * 2.0 - 1.0) * tan * viewport[0] / viewport[1];
    let y = (1.0 - pointer[1] / viewport[1] * 2.0) * tan;
    let dir = [f[0] + right[0] * x + up[0] * y, f[1] + right[1] * x + up[1] * y, f[2] + right[2] * x + up[2] * y];
    if dir[1] > -1e-4 {
        return None;
    }
    let t = -pose.eye[1] / dir[1];
    Some([pose.eye[0] + dir[0] * t, 0.0, pose.eye[2] + dir[2] * t])
}

/// The look actions.
#[derive(Debug, Clone, Copy)]
pub struct LookActions {
    pub look_x: ActionId,
    pub look_y: ActionId,
    pub aim_x: ActionId,
    pub aim_y: ActionId,
    pub grab: ActionId,
}

/// Register the look actions and declare the pointer lock.
pub fn look_actions(kit: &mut PluginContext) -> Result<LookActions, PluginError> {
    let a = LookActions {
        look_x: action(kit, ActionDef::axis("look_x", &["keys:ArrowLeft/ArrowRight", "pad:axis:2"]), "Turn the camera left and right.")?,
        look_y: action(kit, ActionDef::axis("look_y", &["keys:ArrowUp/ArrowDown", "pad:axis:3"]), "Tilt the camera up and down.")?,
        aim_x: action(kit, ActionDef::axis("aim_x", &["mouse:dx"]), "Mouse turn (with the mouse held, or the pointer lock).")?,
        aim_y: action(kit, ActionDef::axis("aim_y", &["mouse:dy"]), "Mouse tilt up and down.")?,
        grab: action(kit, ActionDef::button("grab", &["mouse:0"]), "Hold to look with the mouse; a click asks for the pointer lock.")?,
    };
    kit.pointer_lock();
    Ok(a)
}

impl LookActions {
    /// This step's turn as (heading, tilt) in radians: `rate` degrees a
    /// second on the keys and stick, `sens` degrees a pixel on the mouse and
    /// the look pad. Turning right lowers the heading; mouse down tilts down.
    pub fn turn(&self, world: &World, sens: f32, rate: f32, dt: f32) -> (f32, f32) {
        let i = world.res::<Input>();
        let mouse = world.try_res::<TouchControls>().is_some_and(|t| t.active()) || evani_core::pointer_lock::locked(world) || i.down(self.grab);
        let (mx, my) = if mouse { (i.value(self.aim_x), i.value(self.aim_y)) } else { (0.0, 0.0) };
        let (lx, ly) = (i.value(self.look_x).clamp(-1.0, 1.0), i.value(self.look_y).clamp(-1.0, 1.0));
        (radians(-lx * rate * dt - mx * sens), radians(ly * rate * dt + my * sens))
    }
}

/// A third-person camera circling its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    /// The heading it looks along.
    pub yaw: f32,
    /// How far it is raised above the target (radians; 0 is level).
    pub pitch: f32,
    /// Distance to the target (m).
    pub dist: f32,
    /// The point it looks at (it trails the target a little).
    pub focus: V3,
    /// The room behind it (m): how far out it may be before a box, the ramp,
    /// a step or the ground stands in the way. It is drawn at the nearer of
    /// this and [`Orbit::dist`]. Unbounded until [`Orbit::clear`] runs, so a
    /// starter that never calls it keeps its full distance.
    pub room: f32,
}

impl Orbit {
    /// Behind a target that faces `yaw`.
    pub fn behind(target: V3, yaw: f32) -> Self {
        Self { yaw, pitch: radians(20.0), dist: 6.5, focus: target, room: f32::INFINITY }
    }

    /// Turn by this step's look input.
    pub fn turn(&mut self, d: (f32, f32)) {
        self.turn_within(d, radians(PITCH_MIN), radians(PITCH_MAX));
    }

    /// Turn by this step's look input, the tilt held between `lo` and `hi`
    /// (radians).
    pub fn turn_within(&mut self, (yaw, pitch): (f32, f32), lo: f32, hi: f32) {
        self.yaw = wrap(self.yaw + yaw);
        self.pitch = (self.pitch + pitch).clamp(lo, hi.max(lo));
    }

    /// The way from the point it looks at out to its eye (a unit vector).
    pub fn back(&self) -> V3 {
        let [fx, fz] = self.forward();
        let flat = cos(self.pitch);
        [-fx * flat, sin(self.pitch), -fz * flat]
    }

    /// One fixed step of room-keeping: measure how far out the camera can be
    /// along [`Orbit::back`] before it would meet a box of `bodies` (grown by
    /// `pad` on every side, so the near plane stays clear of it) or come
    /// within [`MIN_EYE`] of the ground. A nearer limit is taken at once (it
    /// is never seen from inside a box); a farther one is glided out to at
    /// `rate` per second, so it does not spring back when a box only passes
    /// behind it. Deterministic: `+ - * /` and the engine's own sin and cos.
    pub fn clear(&mut self, bodies: &Bodies, pad: f32, rate: f32, dt: f32) {
        let back = self.back();
        let mut room = self.dist;
        if back[1] < -1e-4 {
            room = room.min((self.focus[1] - MIN_EYE) / -back[1]);
        }
        for b in &bodies.bodies {
            if let Some(t) = ray_box(self.focus, back, room, b, pad) {
                room = t;
            }
        }
        let room = room.max(NEAR);
        self.room = if room < self.room { room } else { self.room + (room - self.room) * ease(rate, dt) };
    }

    /// How far out it is drawn (m).
    pub fn reach(&self) -> f32 {
        self.dist.min(self.room).max(NEAR)
    }

    /// Trail the target: `rate` is how fast the gap closes (per second).
    pub fn follow(&mut self, target: V3, rate: f32, dt: f32) {
        let k = ease(rate, dt);
        self.focus.iter_mut().zip(target).for_each(|(f, t)| *f += (t - *f) * k);
    }

    /// Where it looks along the ground: (x, z).
    pub fn forward(&self) -> [f32; 2] {
        [sin(self.yaw), cos(self.yaw)]
    }

    /// A stick's (x, y) as a direction on the ground, seen from this camera
    /// (stick up is forward).
    pub fn steer(&self, x: f32, y: f32) -> [f32; 2] {
        let [fx, fz] = self.forward();
        [fx * -y - fz * x, fz * -y + fx * x]
    }

    /// The camera, never under the ground (and, once [`Orbit::clear`] has
    /// run, never inside a box): [`Orbit::reach`] out along [`Orbit::back`].
    pub fn pose(&self, fov: f32) -> CameraPose {
        let (b, r) = (self.back(), self.reach());
        let eye = [self.focus[0] + b[0] * r, (self.focus[1] + b[1] * r).max(MIN_EYE), self.focus[2] + b[2] * r];
        CameraPose { eye, target: self.focus, up: [0.0, 1.0, 0.0], fov_y_deg: fov }
    }
}

/// The three axes of a turned box in the world (the columns of its turn), as
/// the box solver has them.
pub(crate) fn axes(q: Quat) -> [V3; 3] {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
        [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
        [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// How far a ray from `from` along unit `dir` goes before it enters box `b`
/// grown by `pad` on every side, when that is within `max` metres. None when
/// it misses, or when `from` is inside the grown box already (a camera is
/// not pulled in to a box its own target is in).
pub fn ray_box(from: V3, dir: V3, max: f32, b: &Body, pad: f32) -> Option<f32> {
    let dot = |a: V3, c: V3| a[0] * c[0] + a[1] * c[1] + a[2] * c[2];
    let rel = [from[0] - b.pos[0], from[1] - b.pos[1], from[2] - b.pos[2]];
    let (mut enter, mut exit) = (f32::NEG_INFINITY, f32::INFINITY);
    for (axis, half) in axes(b.rot).into_iter().zip(b.half) {
        let (o, d, h) = (dot(rel, axis), dot(dir, axis), half + pad);
        if d.abs() < 1e-6 {
            // Parallel to this pair of faces: inside the slab or never.
            if o.abs() > h {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((-h - o) / d, (h - o) / d);
        enter = enter.max(t0.min(t1));
        exit = exit.min(t0.max(t1));
    }
    (enter <= exit && enter >= 0.0 && enter <= max).then_some(enter)
}

/// Whether point `p` is inside box `b` grown by `grow` on every side.
pub fn inside(p: V3, b: &Body, grow: f32) -> bool {
    let rel = [p[0] - b.pos[0], p[1] - b.pos[1], p[2] - b.pos[2]];
    axes(b.rot).into_iter().zip(b.half).all(|(a, h)| (rel[0] * a[0] + rel[1] * a[1] + rel[2] * a[2]).abs() < h + grow)
}

/// Finger movement to mouse pixels on a touch look pad.
pub const LOOK_PAD_SENSITIVITY: f32 = 2.0;

/// The height on the biped the Explore orbit camera looks at (m), unless its
/// `look_height` parameter says otherwise.
pub const LOOK_AT: f32 = 1.3;

/// The Explore orbit camera's own values, as numbers (Explore and the
/// starters that use its camera: Building, Melee, Gather and craft).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cam {
    /// The height on the biped it looks at (m).
    pub look_height: f32,
    /// How far it tilts below level and above it (degrees).
    pub pitch_min: f32,
    pub pitch_max: f32,
    /// How far it keeps from a box, the ramp or a step (m).
    pub margin: f32,
    /// How fast it glides back out once nothing stands behind it (1/s).
    pub glide: f32,
}

impl Default for Cam {
    fn default() -> Self {
        Self { look_height: LOOK_AT, pitch_min: PITCH_MIN, pitch_max: PITCH_MAX, margin: 0.2, glide: 4.0 }
    }
}

/// The Explore orbit camera's own values, as live parameters (on top of the
/// shared orbit camera's: [`orbit_tune`]).
#[derive(Debug, Clone, Copy)]
pub struct CamTune {
    pub look_height: F32Param,
    pub pitch_min: F32Param,
    pub pitch_max: F32Param,
    pub margin: F32Param,
    pub glide: F32Param,
}

/// Register the Explore camera's own parameters under `prefix`
/// (`kit.<id>.<starter>`), starting from `d`.
pub fn cam_tune(kit: &mut PluginContext, prefix: &str, d: Cam) -> Result<CamTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    Ok(CamTune {
        look_height: kit.param_f32(ParamDef::f32(&p("look_height"), d.look_height).range(0.3, 2.5).unit("m").describe("The height on the biped the camera looks at"))?,
        // The ground holds the eye up in any case; past these the view turns over.
        pitch_min: kit.param_f32(ParamDef::f32(&p("cam_pitch_min"), d.pitch_min).range(-30.0, 0.0).unit("deg").describe("How far the camera tilts below level (it looks up at the biped)"))?,
        pitch_max: kit.param_f32(ParamDef::f32(&p("cam_pitch_max"), d.pitch_max).range(10.0, 89.0).unit("deg").describe("How far the camera tilts above level (it looks down on the biped)"))?,
        margin: kit.param_f32(ParamDef::f32(&p("cam_margin"), d.margin).range(0.0, 0.3).unit("m").describe("How far the camera keeps from a box, the ramp or a step between it and the biped"))?,
        glide: kit.param_f32(ParamDef::f32(&p("cam_glide"), d.glide).range(0.5, 30.0).unit("1/s").describe("How fast the camera glides back out once nothing stands between it and the biped"))?,
    })
}

impl CamTune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Cam {
        Cam { look_height: r.f32(self.look_height), pitch_min: r.f32(self.pitch_min), pitch_max: r.f32(self.pitch_max), margin: r.f32(self.margin), glide: r.f32(self.glide) }
    }
}

/// The orbit camera's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct OrbitTune {
    pub sens: F32Param,
    pub rate: F32Param,
    pub dist: F32Param,
    pub lag: F32Param,
    pub fov: F32Param,
}

/// Register the orbit camera's parameters under `prefix`.
pub fn orbit_tune(kit: &mut PluginContext, prefix: &str) -> Result<OrbitTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    Ok(OrbitTune {
        sens: kit.param_f32(ParamDef::f32(&p("mouse_sens"), 0.14).range(0.01, 1.0).unit("deg/px").describe("Camera turn per pixel of mouse or look pad"))?,
        rate: kit.param_f32(ParamDef::f32(&p("look_rate"), 120.0).range(10.0, 360.0).unit("deg/s").describe("Camera turn rate on the arrow keys and the pad's right stick"))?,
        dist: kit.param_f32(ParamDef::f32(&p("cam_distance"), 6.5).range(1.5, 20.0).unit("m").describe("How far the camera stays from the player"))?,
        lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 10.0).range(1.0, 60.0).unit("1/s").describe("How fast the camera catches up with the player (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    })
}

impl OrbitTune {
    /// One fixed step of an orbit camera on `target`: turn it by the look
    /// input (`look`; none while the automatic run plays, so the run is the
    /// same every time), keep its distance and trail the target. Returns the
    /// field of view to draw with.
    pub fn drive(&self, world: &World, cam: &mut Orbit, look: Option<&LookActions>, target: V3, dt: f32) -> f32 {
        let (sens, rate, dist, lag, fov) = {
            let r = world.res::<ParamRegistry>();
            (r.f32(self.sens), r.f32(self.rate), r.f32(self.dist), r.f32(self.lag), r.f32(self.fov))
        };
        if let Some(look) = look {
            cam.turn(look.turn(world, sens, rate, dt));
        }
        cam.dist = dist;
        cam.follow(target, lag, dt);
        fov
    }
}

/// The Explore orbit camera whole: the shared orbit camera's parameters and
/// its own. Explore drives it, and so does any walking starter seen the
/// same way (Gather and craft).
#[derive(Debug, Clone, Copy)]
pub struct ExploreCam {
    pub orbit: OrbitTune,
    pub cam: CamTune,
}

impl ExploreCam {
    /// Register both sets of parameters under `prefix` (`kit.<id>.<mechanic>`).
    pub fn register(kit: &mut PluginContext, prefix: &str, d: Cam) -> Result<Self, PluginError> {
        Ok(Self { orbit: orbit_tune(kit, prefix)?, cam: cam_tune(kit, prefix, d)? })
    }

    /// One fixed step: turned by the look input within its tilt limits (none
    /// while the automatic run plays: `look` is `None`, so the run is the
    /// same every time), trailing the biped's look point over `feet`, then
    /// kept clear of the boxes, the ramp and the steps. Returns the field of
    /// view to draw with and the look height it used.
    pub fn step(&self, world: &World, cam: &mut Orbit, look: Option<&LookActions>, feet: V3, bodies: &Bodies, dt: f32) -> (f32, f32) {
        let (c, sens, rate) = {
            let r = world.res::<ParamRegistry>();
            (self.cam.values(&r), r.f32(self.orbit.sens), r.f32(self.orbit.rate))
        };
        let turn = look.map_or((0.0, 0.0), |l| l.turn(world, sens, rate, dt));
        cam.turn_within(turn, radians(c.pitch_min), radians(c.pitch_max));
        let fov = self.orbit.drive(world, cam, None, [feet[0], feet[1] + c.look_height, feet[2]], dt);
        cam.clear(bodies, c.margin, c.glide, dt);
        (fov, c.look_height)
    }
}

/// A camera that follows behind a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chase {
    /// The heading it looks along (it trails the vehicle's).
    pub yaw: f32,
    /// The point it looks at.
    pub focus: V3,
}

impl Chase {
    pub fn behind(target: V3, yaw: f32) -> Self {
        Self { yaw, focus: target }
    }

    /// Trail the vehicle at `target` heading `heading`: `lag` is how fast it
    /// swings round behind (per second); the point it looks at catches up
    /// three times as fast.
    pub fn follow(&mut self, target: V3, heading: f32, lag: f32, dt: f32) {
        self.follow_split(target, heading, lag, lag * 3.0, dt);
    }

    /// [`Chase::follow`] with its two lags apart: `turn` is how fast it
    /// swings round behind the vehicle's heading (the short way round),
    /// `catch` how fast the point it looks at closes on the vehicle (both per
    /// second; higher: tighter).
    pub fn follow_split(&mut self, target: V3, heading: f32, turn: f32, catch: f32, dt: f32) {
        self.yaw = wrap(self.yaw + wrap(heading - self.yaw) * ease(turn, dt));
        let k = ease(catch, dt);
        self.focus.iter_mut().zip(target).for_each(|(f, t)| *f += (t - *f) * k);
    }

    /// The camera `dist` m behind and `height` m above the point it looks at.
    pub fn pose(&self, dist: f32, height: f32, fov: f32) -> CameraPose {
        self.pose_on(dist, height, 0.8, fov)
    }

    /// [`Chase::pose`], looking at the point `look` m above the vehicle.
    pub fn pose_on(&self, dist: f32, height: f32, look: f32, fov: f32) -> CameraPose {
        let (fx, fz) = (sin(self.yaw), cos(self.yaw));
        let eye = [self.focus[0] - fx * dist, (self.focus[1] + height).max(MIN_EYE), self.focus[2] - fz * dist];
        CameraPose { eye, target: [self.focus[0], self.focus[1] + look, self.focus[2]], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
    }
}

/// A stick's (x, y) as a direction on the ground seen by the [`TopDown`]
/// camera, by the picture: up the screen is +z, and the right of the screen
/// is -x (the camera looks along +z).
pub fn by_picture(x: f32, y: f32) -> [f32; 2] {
    [-x, -y]
}

/// The Top-down camera (Top-down movement's, shared with every starter seen
/// that way): it stands high above the point it follows and a little towards
/// the bottom of the picture, looks down at it, and catches up with a lag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopDown {
    /// The point it looks at.
    pub focus: V3,
    /// Its height above that point and how far back it stands (m), and its
    /// vertical field of view (degrees), as last read from its parameters.
    pub view: [f32; 3],
}

impl TopDown {
    /// Looking straight at `focus`, with the parameters' defaults.
    pub fn at(focus: V3) -> Self {
        Self { focus, view: [16.0, 5.0, FOV_Y] }
    }

    /// Close on `target` at `lag` per second (higher: tighter).
    pub fn follow(&mut self, target: V3, lag: f32, dt: f32) {
        let k = ease(lag, dt);
        self.focus.iter_mut().zip(target).for_each(|(f, t)| *f += (t - *f) * k);
    }

    /// Where it stands and what it looks at.
    pub fn pose(&self) -> CameraPose {
        let [height, back, fov] = self.view;
        let f = self.focus;
        CameraPose { eye: [f[0], f[1] + height, f[2] - back], target: f, up: [0.0, 1.0, 0.0], fov_y_deg: fov }
    }
}

/// The Top-down camera's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct TopDownTune {
    pub height: F32Param,
    pub back: F32Param,
    pub lag: F32Param,
    pub fov: F32Param,
}

/// Register the Top-down camera's parameters under `prefix`
/// (`kit.<id>.<mechanic>`): `cam_height`, `cam_back`, `cam_lag`, `fov_y`.
pub fn top_down_tune(kit: &mut PluginContext, prefix: &str) -> Result<TopDownTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    Ok(TopDownTune {
        height: kit.param_f32(ParamDef::f32(&p("cam_height"), 16.0).range(4.0, 50.0).unit("m").describe("How high the camera stands above the biped"))?,
        back: kit.param_f32(ParamDef::f32(&p("cam_back"), 5.0).range(0.5, 30.0).unit("m").describe("How far towards the bottom of the picture the camera stands (0.5: nearly straight down)"))?,
        lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 8.0).range(1.0, 60.0).unit("1/s").describe("How fast the camera catches up with the biped (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    })
}

impl TopDownTune {
    /// Its view (height, back, field of view) and its lag, now.
    pub fn values(&self, r: &ParamRegistry) -> ([f32; 3], f32) {
        ([r.f32(self.height), r.f32(self.back), r.f32(self.fov)], r.f32(self.lag))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_orbit_camera_stays_above_the_ground_and_steers_from_its_view() {
        let mut o = Orbit::behind([0.0, 1.2, 0.0], 0.0);
        // Behind the target on -z, above it.
        let p = o.pose(FOV_Y);
        assert!(p.eye[2] < -5.0 && p.eye[1] > 1.2, "{p:?}");
        // Tilted as far down as it goes: still above the ground.
        o.turn((0.0, -3.0));
        assert!(o.pose(FOV_Y).eye[1] >= MIN_EYE);
        // Stick up is forward (+z), stick right is the camera's right (-x).
        let f = o.steer(0.0, -1.0);
        assert!(f[0].abs() < 1e-6 && (f[1] - 1.0).abs() < 1e-6, "{f:?}");
        let r = o.steer(1.0, 0.0);
        assert!((r[0] + 1.0).abs() < 1e-6 && r[1].abs() < 1e-6, "{r:?}");
        // A quarter turn left: forward is now +x.
        o.turn((core::f32::consts::FRAC_PI_2, 0.0));
        let f = o.steer(0.0, -1.0);
        assert!((f[0] - 1.0).abs() < 1e-5 && f[1].abs() < 1e-5, "{f:?}");
    }

    #[test]
    fn a_ray_finds_where_it_enters_a_box_turned_or_not() {
        let cube = Body::fixed([0.0, 1.0, 5.0], [1.0, 1.0, 1.0]);
        // Straight at its near face (z = 4) from 4 m off; grown by 0.25 it is met 0.25 m sooner.
        let t = ray_box([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 10.0, &cube, 0.0).unwrap();
        assert!((t - 4.0).abs() < 1e-5, "{t}");
        let t = ray_box([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 10.0, &cube, 0.25).unwrap();
        assert!((t - 3.75).abs() < 1e-5, "{t}");
        // Too short, beside it, pointing away, or starting inside it: none.
        assert_eq!(ray_box([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 3.0, &cube, 0.0), None);
        assert_eq!(ray_box([3.0, 1.0, 0.0], [0.0, 0.0, 1.0], 10.0, &cube, 0.0), None);
        assert_eq!(ray_box([0.0, 1.0, 0.0], [0.0, 0.0, -1.0], 10.0, &cube, 0.0), None);
        assert_eq!(ray_box([0.0, 1.0, 5.0], [0.0, 0.0, 1.0], 10.0, &cube, 0.0), None);
        assert!(inside([0.0, 1.0, 5.0], &cube, 0.0) && !inside([0.0, 1.0, 3.9], &cube, 0.0) && inside([0.0, 1.0, 3.9], &cube, 0.2));
        // A slab turned 45 degrees about y: its corner points at -z.
        let s = core::f32::consts::FRAC_1_SQRT_2;
        let turned = Body::fixed([0.0, 1.0, 5.0], [1.0, 1.0, 1.0]).rotated([0.0, (core::f32::consts::FRAC_PI_8).sin(), 0.0, (core::f32::consts::FRAC_PI_8).cos()]);
        let t = ray_box([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 10.0, &turned, 0.0).unwrap();
        assert!((t - (5.0 - 2.0 * s)).abs() < 1e-4, "its corner, {} m from its middle: {t}", 2.0 * s);
    }

    #[test]
    fn a_kept_clear_orbit_camera_stops_in_front_of_a_wall_and_above_the_ground() {
        let mut walls = Bodies::new();
        walls.ground = Some(0.0);
        // A wall 3 m behind a target that looks along +z.
        walls.add(Body::fixed([0.0, 2.0, -3.5], [4.0, 2.0, 0.5]));
        let mut o = Orbit::behind([0.0, 1.3, 0.0], 0.0);
        assert!((o.reach() - o.dist).abs() < 1e-6, "unbounded until it is kept clear");
        o.clear(&walls, 0.2, 4.0, 1.0 / 60.0);
        let eye = o.pose(FOV_Y).eye;
        assert!(eye[2] > -3.0 && eye[2] < -2.5 && !walls.bodies.iter().any(|b| inside(eye, b, 0.15)), "in front of the wall: {eye:?}");
        // Tilted below level with nothing behind: it stops at the ground's height limit, along its line.
        let mut low = Orbit::behind([0.0, 1.0, 0.0], 0.0);
        low.turn((0.0, -1.0));
        low.clear(&Bodies::new(), 0.2, 4.0, 1.0 / 60.0);
        let eye = low.pose(FOV_Y).eye;
        assert!((eye[1] - MIN_EYE).abs() < 1e-4 && low.reach() < low.dist, "{eye:?}, out {}", low.reach());
    }

    #[test]
    fn the_pointer_finds_the_ground_under_it() {
        // Looking down and ahead (+z) from 16 m up.
        let p = CameraPose { eye: [2.0, 16.0, -2.0], target: [2.0, 0.0, 3.0], up: [0.0, 1.0, 0.0], fov_y_deg: FOV_Y };
        let view = [800.0, 600.0];
        // The middle of the picture is the point the camera looks at.
        let g = ground_under(&p, view, [400.0, 300.0]).unwrap();
        assert!((g[0] - 2.0).abs() < 1e-3 && g[1] == 0.0 && (g[2] - 3.0).abs() < 1e-3, "{g:?}");
        // To the right of the picture is -x (the camera looks along +z); up the picture is further ahead.
        let right = ground_under(&p, view, [600.0, 300.0]).unwrap();
        let up = ground_under(&p, view, [400.0, 100.0]).unwrap();
        assert!(right[0] < 1.0 && (right[2] - 3.0).abs() < 0.5 && up[2] > 4.0 && (up[0] - 2.0).abs() < 1e-3, "{right:?} {up:?}");
        // No view yet, or the pointer on the sky: nothing.
        assert_eq!(ground_under(&p, [0.0, 0.0], [0.0, 0.0]), None);
        let level = CameraPose { eye: [0.0, 2.0, 0.0], target: [0.0, 2.0, 5.0], up: [0.0, 1.0, 0.0], fov_y_deg: FOV_Y };
        assert_eq!(ground_under(&level, view, [400.0, 100.0]), None);
        assert!(ground_under(&level, view, [400.0, 500.0]).is_some());
    }

    #[test]
    fn the_chase_camera_swings_round_behind_by_the_short_way() {
        let mut c = Chase::behind([0.0; 3], 3.0);
        // The vehicle turns across the +-pi seam: the camera follows the short way.
        for _ in 0..600 {
            c.follow([0.0; 3], -3.0, 4.0, 1.0 / 60.0);
        }
        assert!((wrap(c.yaw + 3.0)).abs() < 0.01, "{}", c.yaw);
        assert!((wrap(7.0) - (7.0 - core::f32::consts::TAU)).abs() < 1e-6);
    }
}
