//! Submersible: a small submarine with thrust, a rudder and ballast, in a
//! basin of water. The start of an underwater game.
//!
//! * W S thrust ahead and astern; A D turn; Space blows the ballast (it
//!   rises), C floods it (it dives).
//! * Ballast sets buoyancy. Held, a key trims it lighter or heavier; let
//!   go, it trims itself back to neutral, and trimmed neutral the boat holds
//!   its depth. It never leaves the water volume: every sphere of its hull
//!   stays between the floor and the surface's mark (it stops at the
//!   surface awash, its tower out, and lies on the floor) and inside the
//!   basin's walls, and it levels off as it nears either.
//! * Water drag limits its speed (the top speed is the thrust over the drag)
//!   and, once the thrust ends, brings it to a stop: under the stop speed
//!   the still water holds it. The hull hardly slips sideways; the rudder
//!   bites with the water flowing past it and turns it the other way astern.
//! * Sunken boxes are pushed and tipped when rammed; floating boxes bob when
//!   it comes up under them or runs into them at the surface.
//!
//! The boat is kinematic: a velocity, a ballast trim, and four spheres for
//! the zone ([`HULL`]): bow, middle and stern along the hull, so no box
//! passes through it, and one in the tower. They tip with the hull as it is
//! drawn, so what it hits is what is seen. Deterministic: the fixed step
//! and the engine's own `sin`, `cos` and `atan2` only.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{atan2, cos, radians, sin};

use crate::camera::{Chase, FOV_Y, action, ease, wrap};
use crate::placeholder::{Frame, SUB_HALF_BEAM, SUB_HALF_LENGTH, SUB_TOWER_AT, SUB_TOWER_SIZE, submarine};
use crate::scenes::water::{SURFACE, float_height, floats};
use crate::telemetry::Player;
use crate::zone::{Scene, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the boat starts: its middle, half way down, a run from the boxes.
pub const START: V3 = [0.0, 3.0, -20.0];
/// The radius of the hull's spheres (m): the drawn hull's beam.
pub const HULL_R: f32 = SUB_HALF_BEAM;
/// How far the bow's and the stern's spheres are from the middle (m): they
/// touch the middle one, so the hull is solid from end to end, and reach to
/// within a few centimetres of the drawn hull's rounded ends.
pub const HULL_HALF: f32 = 2.0 * HULL_R;
/// The tower's sphere: it fits the drawn tower.
const TOWER_R: f32 = SUB_TOWER_SIZE[1] * 0.5;
/// The spheres the zone sees, in the boat's own space: (along, up, radius).
pub const HULL: [(f32, f32, f32); 4] = [(HULL_HALF, 0.0, HULL_R), (0.0, 0.0, HULL_R), (-HULL_HALF, 0.0, HULL_R), (SUB_TOWER_AT[2], SUB_TOWER_AT[1], TOWER_R)];
/// How far under the surface its middle stops (m): the hull is awash and
/// the tower out. With [`HULL_R`] (how high its middle rests over the floor)
/// this bounds the water it moves in; set by the drawn tower and hull.
pub const AWASH: f32 = 0.45;
/// The highest its middle goes: awash.
pub const TOP: f32 = SURFACE - AWASH;
/// Tipped, the bow and the stern keep this share of the room its middle has
/// to the floor and to the surface's mark, so the middle lands or surfaces
/// first and it settles level (were an end let reach the floor first, it
/// would hold the hull up, tipped).
const END_ROOM: f32 = 0.5;
/// A floating box counts as bobbed once it is lifted this far above where
/// it floats, and a sunken one as pushed once it is this far from where it
/// lay (m): the run's own measures, not values to tune.
const BOBBED: f32 = 0.1;
const PUSHED: f32 = 0.5;
/// The most it tips at the start (degrees; `max_tilt`).
const MAX_TILT_DEG: f32 = 25.0;

/// The submarine's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub thrust: ActionId,
    pub turn: ActionId,
    pub rise: ActionId,
    pub dive: ActionId,
}

/// The submarine's values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dive {
    /// The propeller's push ahead and astern (m/s2).
    pub thrust: f32,
    pub reverse: f32,
    /// Share of its speed the water takes each second, along the hull and
    /// across it: the top speed is the thrust over the first.
    pub drag: f32,
    pub side_drag: f32,
    /// With the thrust let go, the speed under which the still water stops
    /// it outright (m/s); the same holds its depth once the ballast is
    /// neutral.
    pub stop: f32,
    /// How fast the rudder turns it (rad/s), the speed at which it bites
    /// fully (m/s), the share of the turn it has at a stop, and the speed
    /// astern at which the turn has fully swapped sides (m/s).
    pub turn: f32,
    pub bite: f32,
    pub rest_bite: f32,
    pub astern_swap: f32,
    /// The lift or sink of full ballast (m/s2), and the water's hold on its
    /// rising and sinking (1/s).
    pub buoyancy: f32,
    pub rise_drag: f32,
    /// How fast a key trims the ballast, and how fast it trims itself back
    /// to neutral (1/s).
    pub ballast_rate: f32,
    pub trim_rate: f32,
    /// How it tips nose up or down as it climbs or dives: the share of its
    /// climb angle, the least speed that angle is judged against (m/s, so it
    /// does not stand on end rising at a stop), the most it tips (radians)
    /// and how fast it follows (1/s).
    pub tilt: f32,
    pub tilt_speed: f32,
    pub max_tilt: f32,
    pub tilt_rate: f32,
    /// Its weight against the boxes (kg).
    pub mass: f32,
}

impl Default for Dive {
    fn default() -> Self {
        Self {
            thrust: 6.0,
            reverse: 3.0,
            drag: 1.2,
            side_drag: 5.0,
            stop: 0.25,
            turn: 1.1,
            bite: 2.0,
            rest_bite: 0.35,
            astern_swap: 0.4,
            buoyancy: 5.0,
            rise_drag: 1.6,
            ballast_rate: 1.5,
            trim_rate: 1.2,
            tilt: 0.7,
            tilt_speed: 1.5,
            max_tilt: radians(MAX_TILT_DEG),
            tilt_rate: 4.0,
            mass: 2000.0,
        }
    }
}

/// The submarine's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    thrust: F32Param,
    reverse: F32Param,
    drag: F32Param,
    side_drag: F32Param,
    stop: F32Param,
    turn: F32Param,
    bite: F32Param,
    rest_bite: F32Param,
    astern_swap: F32Param,
    buoyancy: F32Param,
    rise_drag: F32Param,
    ballast_rate: F32Param,
    trim_rate: F32Param,
    tilt: F32Param,
    tilt_speed: F32Param,
    max_tilt: F32Param,
    tilt_rate: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Dive {
        Dive {
            thrust: r.f32(self.thrust),
            reverse: r.f32(self.reverse),
            drag: r.f32(self.drag),
            side_drag: r.f32(self.side_drag),
            stop: r.f32(self.stop),
            turn: r.f32(self.turn),
            bite: r.f32(self.bite),
            rest_bite: r.f32(self.rest_bite),
            astern_swap: r.f32(self.astern_swap),
            buoyancy: r.f32(self.buoyancy),
            rise_drag: r.f32(self.rise_drag),
            ballast_rate: r.f32(self.ballast_rate),
            trim_rate: r.f32(self.trim_rate),
            tilt: r.f32(self.tilt),
            tilt_speed: r.f32(self.tilt_speed),
            max_tilt: radians(r.f32(self.max_tilt)),
            tilt_rate: r.f32(self.tilt_rate),
            mass: r.f32(self.mass),
        }
    }
}

/// What the pilot (or the script) asks of the boat this step, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// Astern (-1) to ahead (1).
    pub thrust: f32,
    /// Left (-1) to right (1).
    pub turn: f32,
    /// Flood the ballast (-1: dive) or blow it (1: rise).
    pub ballast: f32,
}

/// The submarine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub {
    /// Its middle (m).
    pub pos: V3,
    /// Its heading.
    pub yaw: f32,
    pub vel: V3,
    /// The ballast's trim: -1 heavy (it sinks) to 1 light (it rises); 0 holds depth.
    pub ballast: f32,
    /// Nose up (radians): it tips the way it rises or sinks, and its spheres
    /// tip with it.
    pub tilt: f32,
    /// It rests on the floor or on a box.
    pub grounded: bool,
    /// The free box it rests on.
    pub on_box: Option<usize>,
}

fn toward_zero(v: f32, by: f32) -> f32 {
    if v > by {
        v - by
    } else if v < -by {
        v + by
    } else {
        0.0
    }
}

/// `v`, or nothing once it is under `stop`: the still water holds it.
fn still(v: f32, stop: f32) -> f32 {
    if v.abs() < stop { 0.0 } else { v }
}

/// How fast the rudder turns it (rad/s, for full rudder; positive turns it
/// right) at forward speed `fwd`: it bites with the water flowing past it
/// (a share at a stop), and turns it the other way going astern, easing
/// through zero so the turn never jumps.
pub fn rudder_rate(fwd: f32, t: &Dive) -> f32 {
    let flow = (fwd.abs() / t.bite.max(0.1)).min(1.0);
    let rest = t.rest_bite.clamp(0.0, 1.0);
    let bite = rest + (1.0 - rest) * flow;
    let astern = (-fwd / t.astern_swap.max(0.01)).clamp(0.0, 1.0);
    t.turn * bite * (1.0 - 2.0 * astern)
}

/// The most the hull can tip (radians) with its middle `y` over the floor
/// and every sphere of the hull still in the water: the bow's and the
/// stern's middles between the floor's mark ([`HULL_R`]) and the surface's
/// ([`TOP`]), with [`END_ROOM`] of the middle's room to spare. Level at
/// either; the tower is meant to come out.
pub fn tilt_room(y: f32) -> f32 {
    let s = ((y - HULL_R).min(TOP - y) * END_ROOM / HULL_HALF).clamp(0.0, 1.0);
    atan2(s, (1.0 - s * s).sqrt())
}

impl Sub {
    /// Still at `pos`, heading `yaw`, trimmed neutral.
    pub fn at(pos: V3, yaw: f32) -> Self {
        Self { pos, yaw, vel: [0.0; 3], ballast: 0.0, tilt: 0.0, grounded: false, on_box: None }
    }

    /// Its speed along its heading (m/s; negative astern).
    pub fn forward_speed(&self) -> f32 {
        self.vel[0] * sin(self.yaw) + self.vel[2] * cos(self.yaw)
    }

    /// How far its middle is under the surface (m).
    pub fn depth(&self) -> f32 {
        SURFACE - self.pos[1]
    }

    /// Its spheres in the world, as [`HULL`] lists them: (middle, radius).
    /// They are placed as the hull is drawn (`Frame::tilted`): turned by its
    /// heading and tipped nose up by its tilt.
    pub fn spheres(&self) -> [(V3, f32); 4] {
        let f = [sin(self.yaw), cos(self.yaw)];
        let (s, c) = (sin(self.tilt), cos(self.tilt));
        HULL.map(|(along, up, r)| {
            let (ahead, high) = (along * c - up * s, along * s + up * c);
            ([self.pos[0] + f[0] * ahead, self.pos[1] + high, self.pos[2] + f[1] * ahead], r)
        })
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Dive, dt: f32) {
        let (thrust, turn, ballast) = (c.thrust.clamp(-1.0, 1.0), c.turn.clamp(-1.0, 1.0), c.ballast.clamp(-1.0, 1.0));
        // Ballast: trimmed by the keys, back to neutral by itself.
        self.ballast = if ballast != 0.0 { (self.ballast + ballast * t.ballast_rate * dt).clamp(-1.0, 1.0) } else { toward_zero(self.ballast, t.trim_rate * dt) };
        // Along and across the hull: the propeller, and the water's drag.
        let (f, left) = ([sin(self.yaw), cos(self.yaw)], [cos(self.yaw), -sin(self.yaw)]);
        let mut fwd = self.vel[0] * f[0] + self.vel[2] * f[1];
        let mut lat = self.vel[0] * left[0] + self.vel[2] * left[1];
        fwd += thrust * if thrust >= 0.0 { t.thrust } else { t.reverse } * dt;
        fwd -= fwd * ease(t.drag, dt);
        lat -= lat * ease(t.side_drag, dt);
        // The thrust let go: the drag slows it, and the still water stops it.
        if thrust == 0.0 {
            fwd = still(fwd, t.stop);
            lat = still(lat, t.stop);
        }
        self.yaw = wrap(self.yaw - turn * rudder_rate(fwd, t) * dt);
        self.vel[0] = f[0] * fwd + left[0] * lat;
        self.vel[2] = f[1] * fwd + left[1] * lat;
        // Up and down: the ballast against the water; trimmed neutral, it
        // comes to rest and holds its depth.
        self.vel[1] += t.buoyancy * self.ballast * dt;
        self.vel[1] -= self.vel[1] * ease(t.rise_drag, dt);
        if self.ballast == 0.0 {
            self.vel[1] = still(self.vel[1], t.stop);
        }
        for k in 0..3 {
            self.pos[k] += self.vel[k] * dt;
        }
        self.collide(zone, t.mass);
        // Nose up when rising, down when sinking, more the slower it runs;
        // never more than the most it tips, and level as it nears the floor
        // or the surface, so every sphere of the hull stays in the water
        // (outside it there is no room at all).
        let most = t.max_tilt.max(0.0);
        let want = (atan2(self.vel[1], self.forward_speed().abs().max(t.tilt_speed)) * t.tilt).max(-most).min(most);
        let room = tilt_room(self.pos[1]).min(most);
        // (max then min, not clamp: a bound is never a reason to panic.)
        self.tilt = (self.tilt + (want - self.tilt) * ease(t.tilt_rate, dt)).max(-room).min(room);
        // Last, with the spheres where they end the step.
        self.hold_in_the_water(zone.half);
    }

    /// Its spheres against the floor and the boxes: each is kept out of them,
    /// and what it rams is pushed and pushes back (the boat's weight shared
    /// out between them). The hull moves by the most any sphere was moved
    /// each way, so no sphere is left inside a box or the floor.
    fn collide(&mut self, zone: &mut Zone, mass: f32) {
        self.grounded = false;
        self.on_box = None;
        let share = 1.0 / HULL.len() as f32;
        let (mut most, mut least) = ([0.0f32; 3], [0.0f32; 3]);
        for (at, r) in self.spheres() {
            let mut c = at;
            let touch = zone.bump(&mut c, r, self.vel, mass * share);
            for k in 0..3 {
                most[k] = most[k].max(c[k] - at[k]);
                least[k] = least[k].min(c[k] - at[k]);
            }
            let into = (self.vel[0] * touch.wall[0] + self.vel[1] * touch.wall[1] + self.vel[2] * touch.wall[2]).min(0.0);
            for k in 0..3 {
                self.vel[k] += touch.recoil[k] * share - touch.wall[k] * into;
            }
            if touch.grounded {
                self.grounded = true;
                self.on_box = self.on_box.or(touch.on_box);
                self.vel[1] = self.vel[1].max(0.0);
            }
        }
        for k in 0..3 {
            self.pos[k] += most[k] + least[k];
        }
    }

    /// Whatever a box did to it, the hull ends the step in the water: its
    /// middle between the floor's and the surface's marks, every sphere
    /// inside the basin's walls (`half` from its middle).
    fn hold_in_the_water(&mut self, half: f32) {
        let (mut most, mut least) = ([0.0f32; 3], [0.0f32; 3]);
        for (c, r) in self.spheres() {
            let edge = (half - r).max(0.0);
            for k in [0, 2] {
                most[k] = most[k].max(-edge - c[k]);
                least[k] = least[k].min(edge - c[k]);
            }
        }
        for k in [0, 2] {
            self.pos[k] += most[k] + least[k];
            if most[k] > 0.0 {
                self.vel[k] = self.vel[k].max(0.0);
            }
            if least[k] < 0.0 {
                self.vel[k] = self.vel[k].min(0.0);
            }
        }
        if self.pos[1] > TOP {
            self.pos[1] = TOP;
            self.vel[1] = self.vel[1].min(0.0);
        } else if self.pos[1] < HULL_R {
            self.pos[1] = HULL_R;
            self.vel[1] = self.vel[1].max(0.0);
            self.grounded = true;
        }
    }
}

/// The starter's state.
pub struct Submersible {
    actions: Actions,
    tune: Tune,
    pub sub: Sub,
    pub cam: Chase,
    view: [f32; 3],
    top_speed: f32,
    deepest: f32,
    /// The most it tipped nose down and nose up (radians).
    tilts: [f32; 2],
    /// Each box: where a sunken one lay at the start (none: it floats), and
    /// whether it was rammed [`PUSHED`] from there; whether a floating one
    /// was lifted [`BOBBED`] above where it floats; the most any floating
    /// box was lifted (m).
    lay: Vec<Option<V3>>,
    pushed: Vec<bool>,
    bobbed: Vec<bool>,
    bob_m: f32,
}

/// The touch layout: a stick on the left (turn, and thrust ahead and
/// astern); Rise and Dive on the right; the pause button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("helm", "turn", "thrust").at(Anchor::BottomLeft, 8.0, 16.0).label("Helm"))
        .button(Button::hold("rise", "rise", "Rise").primary().at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::hold("dive", "dive", "Dive").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.submersible.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Submersible, PluginError> {
    let actions = Actions {
        // Stick up is ahead: the axis is negative ahead, as a stick gives it.
        thrust: action(kit, ActionDef::axis("thrust", &["keys:KeyW/KeyS", "keys:ArrowUp/ArrowDown", "pad:axis:1"]), "Thrust ahead and astern.")?,
        turn: action(kit, ActionDef::axis("turn", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Turn left and right.")?,
        rise: action(kit, ActionDef::button("rise", &["key:Space", "pad:button:0"]), "Blow the ballast: rise.")?,
        dive: action(kit, ActionDef::button("dive", &["key:KeyC", "pad:button:1"]), "Flood the ballast: dive.")?,
    };
    kit.touch_controls(touch_layout())?;
    let d = Dive::default();
    let p = |n: &str| format!("{prefix}.submersible.{n}");
    let tune = Tune {
        thrust: kit.param_f32(ParamDef::f32(&p("thrust"), d.thrust).range(0.5, 30.0).unit("m/s2").describe("The propeller's push ahead (the top speed is this over the drag)"))?,
        reverse: kit.param_f32(ParamDef::f32(&p("reverse_thrust"), d.reverse).range(0.0, 30.0).unit("m/s2").describe("The propeller's push astern"))?,
        drag: kit.param_f32(ParamDef::f32(&p("drag"), d.drag).range(0.1, 8.0).unit("1/s").describe("Share of its speed along the hull the water takes each second"))?,
        side_drag: kit.param_f32(ParamDef::f32(&p("side_drag"), d.side_drag).range(0.1, 20.0).unit("1/s").describe("The same across the hull (higher: it slips sideways less)"))?,
        stop: kit.param_f32(ParamDef::f32(&p("stop_speed"), d.stop).range(0.0, 2.0).unit("m/s").describe("With the thrust let go, the speed under which the still water stops it (0: it only slows); it also holds its depth once the ballast is neutral"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(0.1, 4.0).unit("rad/s").describe("How fast the rudder turns it at speed"))?,
        bite: kit.param_f32(ParamDef::f32(&p("rudder_bite_speed"), d.bite).range(0.2, 20.0).unit("m/s").describe("The speed at which the rudder bites fully"))?,
        rest_bite: kit.param_f32(ParamDef::f32(&p("rudder_at_rest"), d.rest_bite).range(0.0, 1.0).unit("share").describe("The share of its turn it has at a stop (0: it turns only under way)"))?,
        astern_swap: kit.param_f32(ParamDef::f32(&p("rudder_astern_speed"), d.astern_swap).range(0.05, 5.0).unit("m/s").describe("Going astern this fast the rudder turns it fully the other way; slower, the turn eases through zero"))?,
        buoyancy: kit.param_f32(ParamDef::f32(&p("buoyancy"), d.buoyancy).range(0.5, 20.0).unit("m/s2").describe("The lift of full light ballast, and the sink of full heavy ballast"))?,
        rise_drag: kit.param_f32(ParamDef::f32(&p("rise_drag"), d.rise_drag).range(0.1, 8.0).unit("1/s").describe("The water's hold on its rising and sinking"))?,
        ballast_rate: kit.param_f32(ParamDef::f32(&p("ballast_rate"), d.ballast_rate).range(0.1, 10.0).unit("1/s").describe("How fast Rise and Dive trim the ballast"))?,
        trim_rate: kit.param_f32(ParamDef::f32(&p("trim_rate"), d.trim_rate).range(0.0, 10.0).unit("1/s").describe("How fast the ballast trims itself back to neutral (0: it stays as trimmed)"))?,
        tilt: kit.param_f32(ParamDef::f32(&p("tilt"), d.tilt).range(0.0, 1.0).unit("share").describe("How far it tips nose up or down as it climbs or dives: the share of its climb angle"))?,
        tilt_speed: kit.param_f32(ParamDef::f32(&p("tilt_speed"), d.tilt_speed).range(0.1, 10.0).unit("m/s").describe("The least speed its climb angle is judged against (higher: it tips less rising or sinking at a stop)"))?,
        max_tilt: kit.param_f32(ParamDef::f32(&p("max_tilt"), MAX_TILT_DEG).range(0.0, 45.0).unit("deg").describe("The most it tips nose up or down"))?,
        tilt_rate: kit.param_f32(ParamDef::f32(&p("tilt_rate"), d.tilt_rate).range(0.5, 20.0).unit("1/s").describe("How fast it tips to its climb or dive angle"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 20000.0).unit("kg").describe("Its weight against the boxes it rams"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 9.0).range(2.0, 30.0).unit("m").describe("How far behind the chase camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 2.6).range(0.5, 15.0).unit("m").describe("How high the chase camera sits"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 3.0).range(0.5, 30.0).unit("1/s").describe("How fast the camera swings round behind the boat (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Submersible {
        actions,
        tune,
        sub: Sub::at(START, 0.0),
        cam: Chase::behind(START, 0.0),
        view: [9.0, 2.6, FOV_Y],
        top_speed: 0.0,
        deepest: 0.0,
        tilts: [0.0; 2],
        lay: Vec::new(),
        pushed: Vec::new(),
        bobbed: Vec::new(),
        bob_m: 0.0,
    })
}

const DRIFT: Controls = Controls { thrust: 0.0, turn: 0.0, ballast: 0.0 };
const AHEAD: Controls = Controls { thrust: 1.0, ..DRIFT };

/// The automatic run: ahead and down (nose down) to the floor, along it
/// into the tall sunken box at the middle (it is pushed on and tips), on
/// and up (nose up) under the floating raft (it is lifted, tipped and
/// floats again), turning to the right as it comes up level at the
/// surface, then the thrust let go and a drift to a stop, awash.
const SCRIPT: &[(u32, Controls)] = &[
    (20, DRIFT),
    (110, Controls { ballast: -1.0, ..AHEAD }),
    (190, AHEAD),
    (100, Controls { ballast: 1.0, ..AHEAD }),
    (90, Controls { turn: 1.0, ..AHEAD }),
    (250, DRIFT),
];

impl Mechanic for Submersible {
    fn id(&self) -> &'static str {
        "submersible"
    }

    fn scene(&self) -> Scene {
        Scene::Water
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.sub = Sub::at(START, 0.0);
        self.cam = Chase::behind(START, 0.0);
        self.top_speed = 0.0;
        self.deepest = 0.0;
        self.tilts = [0.0; 2];
        let boxes = &zone.bodies.bodies;
        self.lay = boxes.iter().map(|b| (!b.is_fixed() && !floats(b.tag)).then_some(b.pos)).collect();
        self.pushed = vec![false; boxes.len()];
        self.bobbed = vec![false; boxes.len()];
        self.bob_m = 0.0;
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
                let a = self.actions;
                Controls { thrust: -i.value(a.thrust), turn: i.value(a.turn), ballast: f32::from(u8::from(i.down(a.rise))) - f32::from(u8::from(i.down(a.dive))) }
            }
        };
        self.sub.step(s.zone, &controls, &t, s.dt);
        self.top_speed = self.top_speed.max(self.sub.forward_speed());
        self.deepest = self.deepest.max(self.sub.depth());
        self.tilts = [self.tilts[0].min(self.sub.tilt), self.tilts[1].max(self.sub.tilt)];
        // What it did to the boxes: each sunken one rammed from where it lay,
        // and how far each floating one is lifted above where it floats.
        let boxes = &s.zone.bodies.bodies;
        self.lay.resize(boxes.len(), None);
        self.pushed.resize(boxes.len(), false);
        self.bobbed.resize(boxes.len(), false);
        for (i, b) in boxes.iter().enumerate().filter(|(_, b)| !b.is_fixed()) {
            if let Some(at) = self.lay[i] {
                let d = [b.pos[0] - at[0], b.pos[1] - at[1], b.pos[2] - at[2]];
                self.pushed[i] |= d[0] * d[0] + d[1] * d[1] + d[2] * d[2] >= PUSHED * PUSHED;
            } else if floats(b.tag) {
                let lift = b.pos[1] - float_height(b.half, b.tag);
                self.bob_m = self.bob_m.max(lift);
                self.bobbed[i] |= lift >= BOBBED;
            }
        }
        self.cam.follow(self.sub.pos, self.sub.yaw, lag, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.sub.pos, on_box: self.sub.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.view[0], self.view[1], self.view[2]);
        let b = &self.sub;
        submarine(d.rw, &d.paint, &Frame::tilted(b.pos, b.yaw, b.tilt, 0.0));
        // Its shadow on the basin's floor, to read its depth by.
        d.rw.draw_blob_cast([b.pos[0], d.zone.floor_under(b.pos), b.pos[2]], SUB_HALF_LENGTH, 1.0);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let b = &self.sub;
        let count = |v: &[bool]| v.iter().filter(|x| **x).count() as f32;
        vec![
            ("top_speed", self.top_speed),
            ("speed", b.forward_speed()),
            ("deepest", self.deepest),
            ("depth", b.depth()),
            ("ballast", b.ballast),
            ("dive_tilt", self.tilts[0]),
            ("climb_tilt", self.tilts[1]),
            ("sunk_pushed", count(&self.pushed)),
            ("floats_bobbed", count(&self.bobbed)),
            ("bob_m", self.bob_m),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::water::SINKS;

    const DT: f32 = 1.0 / 60.0;

    /// Open water, away from every box.
    const OPEN: V3 = [18.0, 3.0, -22.0];

    fn run(b: &mut Sub, z: &mut Zone, c: Controls, seconds: f32) {
        let t = Dive::default();
        for _ in 0..(seconds * 60.0) as u32 {
            b.step(z, &c, &t, DT);
            z.step(DT);
        }
    }

    /// Every sphere of the hull is in the water: the bow's, the middle's and
    /// the stern's middles between the floor's and the surface's marks, and
    /// every sphere (the tower's too) inside the basin's walls.
    fn in_the_water(b: &Sub, z: &Zone) -> bool {
        let e = 1e-3;
        let spheres = b.spheres();
        let walls = spheres.iter().all(|(c, r)| c[0].abs() + r <= z.half + e && c[2].abs() + r <= z.half + e);
        walls && spheres[..3].iter().all(|(c, _)| c[1] >= HULL_R - e && c[1] <= TOP + e)
    }

    /// How far the drawn hull's lowest point is above the floor (m).
    fn drawn_clearance(b: &Sub) -> f32 {
        let (s, c) = (sin(b.tilt), cos(b.tilt));
        b.pos[1] - (SUB_HALF_LENGTH * SUB_HALF_LENGTH * s * s + SUB_HALF_BEAM * SUB_HALF_BEAM * c * c).sqrt()
    }

    #[test]
    fn the_spheres_fill_the_drawn_hull_from_end_to_end() {
        // Along the hull's axis every point is inside a sphere, and the
        // end spheres reach the drawn hull's ends.
        let reach = HULL_HALF + HULL_R;
        for k in 0..=100 {
            let z = -reach + k as f32 * reach * 0.02;
            assert!(HULL[..3].iter().any(|(a, _, r)| (z - a).abs() <= *r + 1e-6), "a gap in the hull at {z} m");
        }
        assert!(reach <= SUB_HALF_LENGTH && SUB_HALF_LENGTH - reach < 0.1, "the end spheres reach {reach} m of {SUB_HALF_LENGTH}");
        // Placed as drawn: level, the tower's sphere is over the middle;
        // tipped nose up, the bow's is higher than the stern's.
        let mut b = Sub::at(OPEN, 0.0);
        let s = b.spheres();
        assert!(s[3].0[1] > b.pos[1] + 0.5 && s[0].0[2] > s[2].0[2]);
        b.tilt = 0.3;
        let s = b.spheres();
        assert!(s[0].0[1] > b.pos[1] + 0.4 && s[2].0[1] < b.pos[1] - 0.4, "{s:?}");
    }

    #[test]
    fn ballast_makes_it_rise_sink_and_hold_its_depth_and_it_never_leaves_the_water() {
        let mut z = Zone::new(Scene::Water);
        let mut b = Sub::at(OPEN, 0.0);
        // Neutral: it holds its depth.
        run(&mut b, &mut z, DRIFT, 2.0);
        assert_eq!(b.pos[1], OPEN[1]);
        // Dive held: down to the floor, and no further.
        run(&mut b, &mut z, Controls { ballast: -1.0, ..DRIFT }, 4.0);
        assert!(b.grounded && (b.pos[1] - HULL_R).abs() < 1e-3 && b.tilt.abs() < 1e-3, "on the floor, level: {b:?}");
        // Let go: the ballast trims itself neutral and it stays where it is.
        run(&mut b, &mut z, DRIFT, 2.0);
        assert!(b.ballast == 0.0 && (b.pos[1] - HULL_R).abs() < 0.02, "{b:?}");
        // Rise held: up to the surface, awash, level, and no further.
        run(&mut b, &mut z, Controls { ballast: 1.0, ..DRIFT }, 6.0);
        assert!((b.depth() - AWASH).abs() < 1e-4 && b.vel[1] <= 0.0 && b.tilt.abs() < 1e-3, "awash, level: {b:?}");
        // A short blow from mid water: it rises a little, then holds, still.
        let mut b = Sub::at(OPEN, 0.0);
        run(&mut b, &mut z, Controls { ballast: 1.0, ..DRIFT }, 0.4);
        run(&mut b, &mut z, DRIFT, 4.0);
        let held = b.pos[1];
        assert!(held > OPEN[1] + 0.2 && held < SURFACE - 1.0, "{b:?}");
        run(&mut b, &mut z, DRIFT, 2.0);
        assert_eq!((b.pos[1], b.vel[1]), (held, 0.0), "it holds its depth exactly");
        // A short flood: it sinks a little, then holds.
        run(&mut b, &mut z, Controls { ballast: -1.0, ..DRIFT }, 0.4);
        run(&mut b, &mut z, DRIFT, 4.0);
        let lower = b.pos[1];
        run(&mut b, &mut z, DRIFT, 2.0);
        assert!(lower < held - 0.2 && lower > HULL_R + 0.5 && b.pos[1] == lower, "{held} then {lower}: {b:?}");
    }

    #[test]
    fn with_no_self_trim_the_ballast_stays_as_trimmed() {
        let mut z = Zone::new(Scene::Water);
        let t = Dive { trim_rate: 0.0, ..Dive::default() };
        let mut b = Sub::at(OPEN, 0.0);
        for k in 0..120 {
            let c = if k < 12 { Controls { ballast: -1.0, ..DRIFT } } else { DRIFT };
            b.step(&mut z, &c, &t, DT);
        }
        assert!((b.ballast + 12.0 * t.ballast_rate * DT).abs() < 1e-4 && b.vel[1] < 0.0, "a little heavy, and sinking: {b:?}");
    }

    #[test]
    fn water_drag_limits_its_speed_and_stops_it_when_the_thrust_ends() {
        let mut z = Zone::new(Scene::Water);
        let mut b = Sub::at(OPEN, 0.0);
        run(&mut b, &mut z, AHEAD, 6.0);
        let top = b.forward_speed();
        assert!((top - 5.0).abs() < 0.2, "the top speed is the thrust over the drag: {top}");
        // Thrust held longer: no faster.
        run(&mut b, &mut z, AHEAD, 4.0);
        assert!(b.forward_speed() <= 5.0 + 1e-3, "{}", b.forward_speed());
        // Let go: it slows, and within a few seconds it is still.
        let t = Dive::default();
        let mut stopped = None;
        let mut last = b.forward_speed();
        for k in 0..(5 * 60) {
            b.step(&mut z, &DRIFT, &t, DT);
            assert!(b.forward_speed() <= last, "it only slows: {last} then {}", b.forward_speed());
            last = b.forward_speed();
            if stopped.is_none() && b.vel == [0.0; 3] {
                stopped = Some(k);
            }
        }
        let k = stopped.unwrap_or_else(|| panic!("never stopped: {b:?}"));
        assert!(k < 4 * 60, "stopped after {k} steps");
        let at = b.pos;
        run(&mut b, &mut z, DRIFT, 2.0);
        assert_eq!(b.pos, at, "and stays where it stopped");
        // Astern is slower.
        run(&mut b, &mut z, Controls { thrust: -1.0, ..DRIFT }, 6.0);
        assert!(b.forward_speed() < -2.0 && b.forward_speed() > -top, "{}", b.forward_speed());
    }

    #[test]
    fn the_rudder_turns_it_and_the_hull_hardly_slips_sideways() {
        let mut z = Zone::new(Scene::Water);
        let mut b = Sub::at(OPEN, 0.0);
        run(&mut b, &mut z, AHEAD, 3.0);
        run(&mut b, &mut z, Controls { turn: 1.0, ..AHEAD }, 1.0);
        assert!(b.yaw < -0.8, "a right turn lowers the heading: {}", b.yaw);
        let left = [cos(b.yaw), -sin(b.yaw)];
        let slip = (b.vel[0] * left[0] + b.vel[2] * left[1]).abs();
        assert!(slip < 0.25 * b.forward_speed(), "slip {slip} at {} m/s", b.forward_speed());
        // Going astern the same rudder turns it the other way (with room
        // astern: open water far from the near wall).
        let mut b = Sub::at([18.0, 3.0, 8.0], 0.0);
        run(&mut b, &mut z, Controls { thrust: -1.0, ..DRIFT }, 3.0);
        run(&mut b, &mut z, Controls { thrust: -1.0, turn: 1.0, ..DRIFT }, 1.0);
        assert!(b.yaw > 0.3, "astern, right rudder raises the heading: {}", b.yaw);
    }

    #[test]
    fn the_rudder_bites_with_speed_and_its_turn_never_jumps() {
        let t = Dive::default();
        assert!((rudder_rate(0.0, &t) - t.turn * t.rest_bite).abs() < 1e-6, "a share of the turn at a stop");
        assert!((rudder_rate(t.bite, &t) - t.turn).abs() < 1e-6 && (rudder_rate(4.0, &t) - t.turn).abs() < 1e-6, "full at the bite speed and over it");
        assert!((rudder_rate(-3.0, &t) + t.turn).abs() < 1e-6, "full the other way astern");
        // From full astern to full ahead in small steps: no jump anywhere.
        let mut last = rudder_rate(-3.0, &t);
        for k in 1..=600 {
            let now = rudder_rate(-3.0 + k as f32 * 0.01, &t);
            assert!((now - last).abs() < 0.03, "a jump at {} m/s: {last} to {now}", -3.0 + k as f32 * 0.01);
            last = now;
        }
    }

    #[test]
    fn it_never_leaves_the_water_volume_at_the_walls_the_floor_or_the_surface() {
        let mut z = Zone::new(Scene::Water);
        // Full ahead into a corner at a slant, diving, rising and turning there.
        let mut b = Sub::at([24.0, 3.0, 24.0], 0.6);
        let t = Dive::default();
        let legs = [Controls { ballast: -1.0, ..AHEAD }, Controls { ballast: 1.0, turn: 1.0, ..AHEAD }, Controls { turn: -1.0, ..AHEAD }, Controls { thrust: -1.0, ballast: -1.0, ..DRIFT }];
        for c in legs {
            for _ in 0..240 {
                b.step(&mut z, &c, &t, DT);
                z.step(DT);
                assert!(in_the_water(&b, &z), "out of the water: {b:?}");
            }
        }
        // Up under the floating raft at (0, 12): it is lifted, the hull is not.
        let mut b = Sub::at([0.0, 2.0, 10.0], 0.0);
        for _ in 0..360 {
            b.step(&mut z, &Controls { ballast: 1.0, ..DRIFT }, &t, DT);
            z.step(DT);
            assert!(in_the_water(&b, &z), "out of the water under the raft: {b:?}");
        }
        // Diving and climbing hard at full speed, whatever the tilt.
        let mut b = Sub::at([-18.0, 3.0, -24.0], 0.0);
        for k in 0..600 {
            let c = if (k / 90) % 2 == 0 { Controls { ballast: 1.0, ..AHEAD } } else { Controls { ballast: -1.0, ..AHEAD } };
            b.step(&mut z, &c, &t, DT);
            z.step(DT);
            assert!(in_the_water(&b, &z), "step {k}: out of the water: {b:?}");
        }
    }

    #[test]
    fn it_tips_as_it_climbs_and_dives_and_levels_off_at_the_floor_and_the_surface() {
        let mut z = Zone::new(Scene::Water);
        let t = Dive::default();
        // Blown from a stop on the floor (nose up), then flooded back down
        // at a stop (nose down): it tips, never past the most it may, and
        // the drawn hull never dips through the floor.
        let mut b = Sub::at([18.0, HULL_R, -22.0], 0.0);
        let (mut up, mut down) = (0.0f32, 0.0f32);
        for k in 0..480 {
            let c = if k < 120 { Controls { ballast: 1.0, ..DRIFT } } else { Controls { ballast: -1.0, ..DRIFT } };
            b.step(&mut z, &c, &t, DT);
            assert!(drawn_clearance(&b) > -1e-3, "step {k}: the drawn hull is {} m under the floor: {b:?}", -drawn_clearance(&b));
            assert!(b.tilt.abs() <= t.max_tilt + 1e-6, "step {k}: {b:?}");
            up = up.max(b.tilt);
            down = down.min(b.tilt);
        }
        assert!(up > 0.3 && down < -0.3, "it tips nose up rising and nose down sinking: {up} {down}");
        assert!(b.grounded && (b.pos[1] - HULL_R).abs() < 1e-3 && b.tilt.abs() < 1e-3, "and lies level on the floor: {b:?}");
        // Rising at speed it comes up level at the surface.
        run(&mut b, &mut z, Controls { ballast: 1.0, ..AHEAD }, 4.0);
        assert!(b.pos[1] == TOP && b.tilt.abs() < 1e-3, "{b:?}");
        assert!(tilt_room(HULL_R) < 1e-3 && tilt_room(TOP) < 1e-3, "no room to tip at the floor or awash");
    }

    #[test]
    fn a_rammed_sunken_box_tips_and_is_pushed_along_the_floor() {
        let mut z = Zone::new(Scene::Water);
        // Along the floor into the tall sunken box at the middle.
        let mut b = Sub::at([0.0, HULL_R, -8.0], 0.0);
        run(&mut b, &mut z, AHEAD, 3.5);
        for _ in 0..240 {
            z.step(DT);
        }
        assert!(z.knocked() >= 1, "the tall box tipped: {} knocked, {} moved", z.knocked(), z.moved());
        // Along the floor into the low wide sunken box at (-4, -6): pushed along.
        let wide = z.bodies.bodies.iter().position(|x| !x.is_fixed() && x.half == [1.0, 0.3, 1.0] && x.tag == SINKS).unwrap();
        let from = z.bodies.bodies[wide].pos;
        let mut b = Sub::at([-4.0, HULL_R, -14.0], 0.0);
        run(&mut b, &mut z, AHEAD, 3.0);
        let to = z.bodies.bodies[wide].pos;
        assert!(to[2] - from[2] > 0.5, "pushed ahead: {from:?} to {to:?}");
        assert!(b.pos[2] < to[2], "and the hull did not pass through it: {b:?}, the box at {to:?}");
    }

    #[test]
    fn a_floating_box_bobs_when_it_comes_up_under_it_or_rams_it_at_the_surface() {
        let mut z = Zone::new(Scene::Water);
        // Up under the floating cube at (5, -10), the hull's middle under it.
        let float = z.bodies.bodies.iter().position(|x| !x.is_fixed() && x.pos[0] == 5.0 && x.pos[2] == -10.0).unwrap();
        let rest = z.bodies.bodies[float].pos[1];
        let mut b = Sub::at([5.0, 3.0, -10.0], 0.0);
        let (mut high, mut low) = (rest, rest);
        let t = Dive::default();
        for k in 0..600 {
            let c = if k < 150 { Controls { ballast: 1.0, ..DRIFT } } else { Controls { ballast: -1.0, ..DRIFT } };
            b.step(&mut z, &c, &t, DT);
            z.step(DT);
            let y = z.bodies.bodies[float].pos[1];
            high = high.max(y);
            low = low.min(y);
        }
        assert!(high > rest + 0.1, "lifted: {high} from {rest}");
        assert!(low < high - 0.1 && (z.bodies.bodies[float].pos[1] - rest).abs() < 0.3, "and it settles back near where it floats: {low}..{high}, now {}", z.bodies.bodies[float].pos[1]);
        // Awash, ahead into the floating cube at (2, 16): it is pushed on and rocks.
        let cube = z.bodies.bodies.iter().position(|x| !x.is_fixed() && x.pos[0] == 2.0 && x.pos[2] == 16.0).unwrap();
        let from = z.bodies.bodies[cube].pos;
        let mut b = Sub::at([2.0, TOP, 8.0], 0.0);
        let mut rocked = 0.0f32;
        for _ in 0..240 {
            b.step(&mut z, &AHEAD, &t, DT);
            z.step(DT);
            let c = &z.bodies.bodies[cube];
            rocked = rocked.max((c.pos[1] - from[1]).abs()).max(1.0 - c.up()[1]);
        }
        let to = z.bodies.bodies[cube].pos;
        assert!(to[2] - from[2] > 1.0 && rocked > 0.02, "pushed on from {from:?} to {to:?}, rocked {rocked}");
        assert!(in_the_water(&b, &z), "and the hull stays awash: {b:?}");
    }

    #[test]
    fn the_water_rests_as_built_and_holds_its_boxes_where_they_float() {
        let mut z = Zone::new(Scene::Water);
        let start: Vec<V3> = z.bodies.bodies.iter().map(|b| b.pos).collect();
        for _ in 0..600 {
            z.step(DT);
        }
        assert_eq!((z.knocked(), z.moved()), (0, 0), "nothing tips or drifts on its own");
        for (b, s) in z.bodies.bodies.iter().zip(&start) {
            assert!((b.pos[1] - s[1]).abs() < 0.05, "{:?} from {s:?}", b.pos);
        }
        let awake: Vec<String> = z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.asleep).map(|(i, b)| format!("box {i} (weight {}) at {:?} moving {:?} turning {:?}", b.tag, b.pos, b.vel, b.ang)).collect();
        assert!(awake.is_empty(), "every box comes to rest, but not: {awake:#?}");
    }

    #[test]
    fn floating_boxes_that_touch_come_to_rest_together() {
        // A floating cube set down against another, a little high so that it
        // bobs and settles after its neighbour: the water's lift holds both,
        // and once they lie still neither keeps the other awake.
        let mut z = Zone::new(Scene::Water);
        let near = z.bodies.bodies.iter().position(|b| b.tag == crate::scenes::water::FLOATS && b.half == [0.5; 3]).unwrap();
        let at = z.bodies.bodies[near].pos;
        let extra = z.add(evani_physics::bodies::Body::dynamic([at[0] + 0.999, at[1] + 0.03, at[2]], [0.5; 3], 12.0).tagged(crate::scenes::water::FLOATS));
        let mut log = Vec::new();
        let mut last = (false, false);
        for step in 0..600 {
            z.step(DT);
            let now = (z.bodies.bodies[near].asleep, z.bodies.bodies[extra].asleep);
            if now != last {
                log.push((step, now));
                last = now;
            }
        }
        assert_eq!(last, (true, true), "both at rest; (step, (first, second)) {log:?}");
        let both = log.iter().position(|l| l.1 == (true, true));
        assert_eq!(both, Some(log.len() - 1), "once both lie still neither wakes the other: {log:?}");
        assert!((z.bodies.bodies[extra].pos[1] - at[1]).abs() < 0.05, "still afloat: {:?}", z.bodies.bodies[extra].pos);
    }
}
