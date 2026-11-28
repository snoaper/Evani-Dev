//! Get in and out (on foot and in a car): walk up to a car, get in, drive
//! it, get out and walk on. The start of an open-world game where the player
//! goes on foot and drives.
//!
//! * On foot the biped walks, runs and jumps as in Explore ([`crate::foot`],
//!   seen through Explore's orbit camera, [`ExploreCam`]); in the car the car
//!   drives as in Driving ([`crate::car`], the same car with the same
//!   values). One set of inputs drives whichever controller holds the player:
//!   W A S D or the left stick walk the biped or drive the car (up is the
//!   throttle, down the brake and then reverse, across the steering; a pad's
//!   triggers are the throttle and the brake as well, as in Driving), Space
//!   jumps on foot and is the handbrake in the car, Shift runs. E (Enter, a
//!   pad's Y, the touch Enter button) is the one action that changes which
//!   controller they drive.
//! * Getting in works only within `enter_reach` of the driver's door, on the
//!   door side (the car's left) and about the car's height. The biped then
//!   walks to the door by itself, on its own feet (a box in the way stops it,
//!   and the try is given up), steps in over `enter_time` and is seated and
//!   hidden. Getting out takes `exit_time` and puts it beside the car at the
//!   first clear spot of [`EXIT_SPOTS`] (the driver's door first, then the
//!   passenger side, behind, in front, then further out): never inside a
//!   block, a box or the car, and inside the zone. With no clear spot it
//!   stays in the car.
//! * A car left behind is driven by no one: it coasts on with the speed it
//!   had to a stop (Driving's drag), then its handbrake holds it where it
//!   stopped, on the ramp too. The biped is kept out of it.
//! * The camera blends from the orbit camera to the chase camera as the biped
//!   steps in, and back as it steps out, over `camera_blend_time`. Both keep
//!   running; the one drawn ([`blend`]) swings round between them (the point
//!   it looks at, its heading round that point, its distance and its height),
//!   so it never jumps and never goes under the ground.
//!
//! Not in it: traffic, more than one car, passengers or stealing from a
//! driver. Deterministic: the fixed step, and the engine's own sine, cosine
//! and arc tangent.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{atan2, cos, sin};

use crate::camera::{Cam, Chase, ExploreCam, FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, MIN_EYE, NEAR, Orbit, action, ease, inside, look_actions, ray_box, wrap};
use crate::car::{self, BODY_HALF, COAST, Car, Controls};
use crate::foot::{CHEST_Y, FEET_R, Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: on the open ground behind the car's door side,
/// facing up the zone (+z).
pub const START: V3 = [0.0, 0.0, -18.0];
/// Where the car stands at the start, facing up the zone (+z) at the row of
/// cubes 14 m ahead of its nose: lined up a little to the right of the middle
/// cube, so its right front corner meets the middle and the end cube at once
/// and turns them, and the middle one tips (dead on, a corner sphere below
/// the cubes' middles only shoves them along).
pub const CAR_START: V3 = [-5.6, 0.0, -14.0];

/// How far out from the car's middle line the biped stands beside it (m): the
/// car's half width, the biped's feet and a hand's breadth.
const BESIDE: f32 = BODY_HALF[0] + FEET_R + 0.12;
/// How far ahead of or behind the car's middle it stands at the nose or the
/// tail (m).
const END: f32 = BODY_HALF[2] + FEET_R + 0.12;
/// The driver's door on the car's own axes, `(left, ahead)` of its middle
/// (m): where the biped stands to get in, beside the cabin on the left.
pub const DOOR: [f32; 2] = [BESIDE, -0.25];
/// The driver's seat on the car's own axes, `(left, up, ahead)` (m): where
/// the seated (and hidden) biped is.
pub const SEAT: V3 = [0.38, 0.35, -0.25];
/// Where getting out may put the biped, on the car's own axes `(left,
/// ahead)`, in the order they are tried: the first clear one is taken. The
/// driver's door and either side of it, the same on the passenger side,
/// behind and in front, then a metre further out on each side and end.
pub const EXIT_SPOTS: [[f32; 2]; 12] = [
    DOOR,
    [BESIDE, -1.25],
    [BESIDE, 0.75],
    [-BESIDE, -0.25],
    [-BESIDE, -1.25],
    [-BESIDE, 0.75],
    [0.0, -END],
    [0.0, END],
    [BESIDE + 1.0, -0.25],
    [-BESIDE - 1.0, -0.25],
    [0.0, -END - 1.0],
    [0.0, END + 1.0],
];
/// How near the door the biped's walk there ends (m).
const AT_DOOR: f32 = 0.12;
/// Within this of the door (m) the biped slows as it walks there, so it
/// stops on the spot.
const SLOW_IN: f32 = 0.6;
/// How much longer than a straight walk the biped may take to reach the
/// door before the try is given up (s).
const DOOR_SLACK: f32 = 1.0;
/// How far above or below the car the biped may stand and still get in (m).
const DOOR_RISE: f32 = 1.0;
/// A spot is clear when the biped's feet (lifted by this much, a step it
/// takes), its middle and its chest, each a sphere of [`FEET_R`] grown by
/// [`CLEAR_MARGIN`], are out of every block and box (m).
const STEP_UP: f32 = 0.1;
const CLEAR_MARGIN: f32 = 0.03;
/// A car no one drives that is slower than this (m/s) has stopped: its
/// handbrake goes on.
const PARKED_SPEED: f32 = 0.05;
/// The camera blend within this of an end is at the end.
const BLEND_SNAP: f32 = 1e-4;

/// Where things stand when the zone is put back: the biped, the car, and
/// whether the biped starts seated in it. A game moves them (it hands its own
/// copy to [`crate::build_with`]); the tests place them where they need.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// The biped's feet and heading.
    pub biped: V3,
    pub biped_yaw: f32,
    /// The point on the ground under the car's middle, and its heading.
    pub car: V3,
    pub car_yaw: f32,
    /// The biped starts in the car (the input drives the car at once).
    pub in_car: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self { biped: START, biped_yaw: 0.0, car: CAR_START, car_yaw: 0.0, in_car: false }
    }
}

/// Who holds the player now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// On foot: the input walks the biped.
    Foot,
    /// Walking to the door by itself, for `steps` so far.
    ToDoor { steps: u32 },
    /// Stepping in, `steps` so far, from where it stood by the door (on the
    /// car's own axes, `(left, up, ahead)`) to the seat.
    GettingIn { steps: u32, from: V3 },
    /// Seated and hidden: the input drives the car.
    Driving,
    /// Stepping out, `steps` so far, from the seat to the clear spot `to`
    /// (on the car's own axes, `(left, ahead)`).
    GettingOut { steps: u32, to: [f32; 2] },
}

impl Mode {
    /// In the car or stepping in: the chase camera's turn.
    pub fn seated(self) -> bool {
        matches!(self, Mode::GettingIn { .. } | Mode::Driving)
    }

    /// Its number in the run report: 0 on foot, 1 walking to the door, 2
    /// getting in, 3 driving, 4 getting out.
    pub fn number(self) -> u8 {
        match self {
            Mode::Foot => 0,
            Mode::ToDoor { .. } => 1,
            Mode::GettingIn { .. } => 2,
            Mode::Driving => 3,
            Mode::GettingOut { .. } => 4,
        }
    }
}

/// The starter's own values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Values {
    /// How near the driver's door the biped must be to get in (m).
    pub reach: f32,
    /// Stepping in, once at the door, and getting out (s).
    pub enter_time: f32,
    pub exit_time: f32,
    /// The camera's swing between the orbit and the chase camera (s).
    pub blend_time: f32,
}

impl Default for Values {
    fn default() -> Self {
        Self { reach: 2.0, enter_time: 0.8, exit_time: 0.6, blend_time: 0.7 }
    }
}

/// The starter's own values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    pub reach: F32Param,
    pub enter_time: F32Param,
    pub exit_time: F32Param,
    pub blend_time: F32Param,
}

impl Tune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Values {
        Values { reach: r.f32(self.reach), enter_time: r.f32(self.enter_time), exit_time: r.f32(self.exit_time), blend_time: r.f32(self.blend_time) }
    }
}

/// The starter's own actions; the walking ones and the look are
/// [`foot_actions`] and [`look_actions`], as in Explore.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub foot: FootActions,
    pub look: LookActions,
    /// Get in or out: the one action that changes which controller the
    /// input drives.
    pub enter: ActionId,
    /// A pad's triggers in the car, as in Driving (no key: W and S are the
    /// walking keys, which drive the car too).
    pub throttle: ActionId,
    pub brake: ActionId,
}

/// The touch layout, one for both controllers: a move stick on the left
/// (walk, or drive: up the throttle, down the brake, across the steering); on
/// the right a look pad and a turn stick for the orbit camera, Jump (the
/// handbrake in the car), Run, Enter (get in or out) and the pause button.
/// Every action a key drives has a control here.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .stick(Stick::two_axis("turn", "look_x", "look_y").fixed().at(Anchor::BottomRight, 24.0, 8.0).label("Turn"))
        .button(Button::hold("jump", "jump", "Jump").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::tap("enter", "enter", "Enter").at(Anchor::BottomRight, 4.0, 44.0))
        .pause("pause")
}

/// The starter's state.
pub struct EnterExit {
    actions: Actions,
    tune: Tune,
    foot: FootTune,
    view: ExploreCam,
    car_tune: car::Tune,
    car_view: car::View,
    /// Where the biped and the car start.
    pub layout: Layout,
    pub walker: Walker,
    pub car: Car,
    pub mode: Mode,
    /// The car stands still with no one in it: its handbrake holds it, at
    /// `hold` (x, z and heading).
    pub parked: bool,
    hold: [f32; 3],
    pub orbit: Orbit,
    pub chase: Chase,
    /// The drawn camera, from 0 (the orbit camera) to 1 (the chase camera).
    pub blend: f32,
    /// The orbit camera's field of view and look height last read.
    fov: f32,
    look_at: f32,
    /// Since the start: times it got in and out, presses of E that did
    /// nothing (out of reach, no clear spot, a walk to the door given up),
    /// the car's fastest speed (m/s), and the drawn camera's lowest eye (m)
    /// and longest move in one step (m).
    entries: u32,
    exits: u32,
    refused: u32,
    car_top: f32,
    cam_lowest: f32,
    cam_jump: f32,
    last_eye: Option<V3>,
}

/// Register the starter under `prefix` (parameters `<prefix>.enterexit.*`:
/// its own values, the walk and the orbit camera under `.foot`, the car and
/// the chase camera under `.car`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<EnterExit, PluginError> {
    let actions = Actions {
        foot: foot_actions(kit, "Run while held (on foot).")?,
        look: look_actions(kit)?,
        enter: action(kit, ActionDef::button("enter", &["key:KeyE", "key:Enter", "pad:button:3"]), "Get in the car (near its door) or out of it.")?,
        throttle: action(kit, ActionDef::button("throttle", &["pad:button:7"]), "Throttle in the car (a pad's right trigger; W and the stick drive it too).")?,
        brake: action(kit, ActionDef::button("brake", &["pad:button:6"]), "Brake, then reverse, in the car (a pad's left trigger; S and the stick too).")?,
    };
    kit.touch_controls(touch_layout())?;
    let base = format!("{prefix}.enterexit");
    let p = |n: &str| format!("{base}.{n}");
    let d = Values::default();
    let tune = Tune {
        reach: kit.param_f32(ParamDef::f32(&p("enter_reach"), d.reach).range(0.5, 6.0).unit("m").describe("How near the car's driver's door (on its left) the biped must be for E to get it in; it walks the rest of the way to the door by itself"))?,
        enter_time: kit.param_f32(ParamDef::f32(&p("enter_time"), d.enter_time).range(0.1, 3.0).unit("s").describe("How long the biped takes to step in and sit down, once it is at the door"))?,
        exit_time: kit.param_f32(ParamDef::f32(&p("exit_time"), d.exit_time).range(0.1, 3.0).unit("s").describe("How long getting out takes, from the seat to the clear spot beside the car"))?,
        blend_time: kit.param_f32(ParamDef::f32(&p("camera_blend_time"), d.blend_time).range(0.05, 3.0).unit("s").describe("How long the camera takes to swing from the orbit camera on foot to the chase camera in the car, and back"))?,
    };
    let cam = Cam::default();
    let foot_base = format!("{base}.foot");
    let mut e = EnterExit {
        actions,
        tune,
        foot: foot_tune(kit, &foot_base, Foot::default())?,
        view: ExploreCam::register(kit, &foot_base, cam)?,
        car_tune: car::tune(kit, &format!("{base}.car"))?,
        car_view: car::View::default(),
        layout: Layout::default(),
        walker: Walker::at(START, 0.0),
        car: Car::at(CAR_START, 0.0),
        mode: Mode::Foot,
        parked: true,
        hold: [CAR_START[0], CAR_START[2], 0.0],
        orbit: Orbit::behind(START, 0.0),
        chase: Chase::behind(CAR_START, 0.0),
        blend: 0.0,
        fov: FOV_Y,
        look_at: cam.look_height,
        entries: 0,
        exits: 0,
        refused: 0,
        car_top: 0.0,
        cam_lowest: 0.0,
        cam_jump: 0.0,
        last_eye: None,
    };
    e.restart();
    Ok(e)
}

/// A point on the car's own axes, `(left, up, ahead)` (m), in the world.
fn on_car(car: &Car, local: V3) -> V3 {
    let p = car.point([local[0], local[2]]);
    [p[0], car.pos[1] + local[1], p[1]]
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn lerp3(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// The camera between two others: `k` 0 is `a`, 1 is `b`, eased in and out.
/// The point it looks at moves straight across; the eye swings round it the
/// short way, its distance out and its height over that point moving
/// between the two. Its height is then between the two eyes' heights, so a
/// blend of two cameras above the ground stays above it (and is held at
/// [`MIN_EYE`] in any case).
pub fn blend(a: &CameraPose, b: &CameraPose, k: f32) -> CameraPose {
    let s = smooth(k);
    // At either end, that camera exactly (on foot it is Explore's own view).
    if s <= 0.0 {
        return *a;
    }
    if s >= 1.0 {
        return *b;
    }
    let mix = |x: f32, y: f32| x + (y - x) * s;
    let target = lerp3(a.target, b.target, s);
    let out = |p: &CameraPose| [p.eye[0] - p.target[0], p.eye[1] - p.target[1], p.eye[2] - p.target[2]];
    let (oa, ob) = (out(a), out(b));
    let flat = |o: V3| (o[0] * o[0] + o[2] * o[2]).sqrt();
    let (ha, hb) = (atan2(oa[0], oa[2]), atan2(ob[0], ob[2]));
    let heading = ha + wrap(hb - ha) * s;
    let (reach, rise) = (mix(flat(oa), flat(ob)), mix(oa[1], ob[1]));
    let eye = [target[0] + sin(heading) * reach, (target[1] + rise).max(MIN_EYE), target[2] + cos(heading) * reach];
    CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg: mix(a.fov_y_deg, b.fov_y_deg) }
}

/// Keep the biped out of the car: where its feet and chest overlap the
/// car's room ([`BODY_HALF`], grown by the biped's radius) it is moved out
/// across the nearer side, and stops moving into it. Above the roof it is
/// left alone.
pub fn keep_out(w: &mut Walker, car: &Car) {
    if w.pos[1] > car.pos[1] + BODY_HALF[1] * 2.0 || w.pos[1] + CHEST_Y + FEET_R < car.pos[1] {
        return;
    }
    let l = car.local([w.pos[0], w.pos[2]]);
    let (hx, hz) = (BODY_HALF[0] + FEET_R, BODY_HALF[2] + FEET_R);
    let (dx, dz) = (hx - l[0].abs(), hz - l[1].abs());
    if dx <= 0.0 || dz <= 0.0 {
        return;
    }
    let (to, normal) = if dx < dz { ([hx * l[0].signum(), l[1]], [l[0].signum(), 0.0]) } else { ([l[0], hz * l[1].signum()], [0.0, l[1].signum()]) };
    let p = car.point(to);
    let (o, n) = (car.point([0.0, 0.0]), car.point(normal));
    let n = [n[0] - o[0], n[1] - o[1]];
    w.pos[0] = p[0];
    w.pos[2] = p[1];
    let into = w.vel[0] * n[0] + w.vel[2] * n[1];
    if into < 0.0 {
        w.vel[0] -= n[0] * into;
        w.vel[2] -= n[1] * into;
    }
}

/// Whether the biped could stand at `spot` beside `car` (on its own axes,
/// `(left, ahead)`): inside the zone, and its feet (a step up), middle and
/// chest out of every block and box. The car's own room is never a spot.
pub fn clear(zone: &Zone, car: &Car, spot: [f32; 2]) -> bool {
    let (hx, hz) = (BODY_HALF[0] + FEET_R, BODY_HALF[2] + FEET_R);
    if spot[0].abs() < hx && spot[1].abs() < hz {
        return false;
    }
    let p = car.point(spot);
    let edge = zone.half - FEET_R;
    if p[0].abs() > edge || p[1].abs() > edge {
        return false;
    }
    let y = car.pos[1];
    [FEET_R + STEP_UP, (FEET_R + CHEST_Y) * 0.5, CHEST_Y].into_iter().all(|h| {
        let c = [p[0], y + h, p[1]];
        zone.bodies.bodies.iter().all(|b| !inside(c, b, FEET_R + CLEAR_MARGIN))
    })
}

/// The first clear spot of [`EXIT_SPOTS`] beside `car`.
pub fn exit_spot(zone: &Zone, car: &Car) -> Option<[f32; 2]> {
    EXIT_SPOTS.into_iter().find(|s| clear(zone, car, *s))
}

/// Whether a biped at `feet` may get in `car`: on the door side (left of the
/// car's flank), within `reach` of the driver's door and about the car's
/// height.
pub fn can_enter(car: &Car, feet: V3, reach: f32) -> bool {
    let l = car.local([feet[0], feet[2]]);
    let (dx, dz) = (l[0] - DOOR[0], l[1] - DOOR[1]);
    l[0] >= BODY_HALF[0] && dx * dx + dz * dz <= reach * reach && (feet[1] - car.pos[1]).abs() <= DOOR_RISE
}

/// What the player (or the script) asks this step: one set of inputs for
/// both controllers.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Pad {
    /// The stick or W A S D, as a pad has them (x right, y down).
    x: f32,
    y: f32,
    run: bool,
    /// Space went down this step, and is down.
    jump: bool,
    held: bool,
    /// E went down this step.
    enter: bool,
    /// A pad's triggers (0 to 1).
    throttle: f32,
    brake: f32,
}

impl Pad {
    /// On foot: Explore's walk, seen from the orbit camera.
    fn walk(&self, cam: &Orbit) -> FootInput {
        FootInput { dir: cam.steer(self.x.clamp(-1.0, 1.0), self.y.clamp(-1.0, 1.0)), run: self.run, jump: self.jump, held: self.held, air_jumps: 0 }
    }

    /// In the car: Driving's pedals and steering from the same inputs.
    fn drive(&self) -> Controls {
        let y = self.y.clamp(-1.0, 1.0);
        Controls { steer: self.x.clamp(-1.0, 1.0), throttle: (-y).max(self.throttle).clamp(0.0, 1.0), brake: y.max(self.brake).clamp(0.0, 1.0), handbrake: self.held }
    }
}

const REST: Pad = Pad { x: 0.0, y: 0.0, run: false, jump: false, held: false, enter: false, throttle: 0.0, brake: 0.0 };
const ENTER: Pad = Pad { enter: true, ..REST };
const GAS: Pad = Pad { y: -1.0, ..REST };
const BRAKE: Pad = Pad { y: 1.0, ..REST };
const HANDBRAKE: Pad = Pad { jump: true, held: true, ..REST };

/// The automatic run, in its parts ([`SCRIPT`]): it stands; walks towards
/// the car's driver's door until it is within reach; presses E, walks the
/// rest of the way to the door by itself, steps in and sits (the camera
/// swings round to the chase camera); full throttle up the zone into the
/// row of cubes, which it shoves and knocks over; brakes, then the handbrake
/// holds it to a stop; presses E and gets out at the driver's door (the
/// camera swings back to the orbit camera); waits; walks away from the car,
/// straight out to its left over open ground; stands.
pub const PARTS: [u32; 11] = [20, 65, 1, 100, 122, 40, 45, 1, 50, 90, 30];

/// [`PARTS`]: the input of each. The walking stick is read from the orbit
/// camera, which faces up the zone (+z) on foot and trails the car while it
/// is driven, so stick up and to the right is towards the door, and stick
/// left (the camera's left, +x) is away from the car's left side.
const SCRIPT: &[(u32, Pad)] = &[
    (PARTS[0], REST),
    (PARTS[1], Pad { x: 0.742, y: -0.671, ..REST }),
    (PARTS[2], ENTER),
    (PARTS[3], REST),
    (PARTS[4], GAS),
    (PARTS[5], BRAKE),
    (PARTS[6], HANDBRAKE),
    (PARTS[7], ENTER),
    (PARTS[8], REST),
    (PARTS[9], Pad { x: -1.0, ..REST }),
    (PARTS[10], REST),
];

impl EnterExit {
    /// The biped, the car and both cameras at the start; the run's own
    /// numbers at zero.
    fn restart(&mut self) {
        let l = self.layout;
        self.car = Car::at(l.car, l.car_yaw);
        self.chase = Chase::behind(l.car, l.car_yaw);
        (self.mode, self.blend, self.parked) = if l.in_car { (Mode::Driving, 1.0, false) } else { (Mode::Foot, 0.0, false) };
        if !l.in_car {
            self.park();
        }
        let (feet, yaw) = if l.in_car { (self.seat(), l.car_yaw) } else { (l.biped, l.biped_yaw) };
        self.walker = Walker::at(feet, yaw);
        self.orbit = Orbit::behind([feet[0], feet[1] + self.look_at, feet[2]], yaw);
        (self.entries, self.exits, self.refused, self.car_top, self.cam_jump) = (0, 0, 0, 0.0, 0.0);
        self.last_eye = None;
        self.cam_lowest = self.pose().eye[1];
    }

    /// No one in it and stopped: the handbrake goes on and holds the car
    /// where it is.
    fn park(&mut self) {
        self.parked = true;
        self.hold = [self.car.pos[0], self.car.pos[2], self.car.yaw];
        self.car.vel = [0.0; 2];
    }

    /// The camera drawn now: the orbit and the chase camera, blended.
    pub fn pose(&self) -> CameraPose {
        blend(&self.orbit.pose(self.fov), &self.car_view.pose(&self.chase), self.blend)
    }

    /// The input this step: the script's, or the player's.
    fn pad(&self, s: &Step<'_>) -> Pad {
        if let Some(step) = s.auto {
            return script_at(SCRIPT, step).unwrap_or(REST);
        }
        let i = s.world.res::<Input>();
        let (f, a) = (self.actions.foot, self.actions);
        Pad { x: i.value(f.move_x), y: i.value(f.move_y), run: i.down(f.run), jump: i.just_pressed(f.jump), held: i.down(f.jump), enter: i.just_pressed(a.enter), throttle: i.value(a.throttle), brake: i.value(a.brake) }
    }

    /// The biped's place now as the drawn and counted player: its feet on
    /// foot, the seat in the car.
    fn seat(&self) -> V3 {
        on_car(&self.car, SEAT)
    }

    /// E: get in when near the door, out when there is a clear spot; else
    /// nothing (counted).
    fn press(&mut self, zone: &Zone, reach: f32) {
        match self.mode {
            Mode::Foot if can_enter(&self.car, self.walker.pos, reach) => self.mode = Mode::ToDoor { steps: 0 },
            Mode::Driving => match exit_spot(zone, &self.car) {
                Some(to) => self.mode = Mode::GettingOut { steps: 0, to },
                None => self.refused += 1,
            },
            Mode::Foot => self.refused += 1,
            // Getting in or out already.
            _ => {}
        }
    }

    /// One step of the biped, whoever holds it.
    fn step_biped(&mut self, zone: &mut Zone, pad: &Pad, foot: &Foot, u: &Values, dt: f32) {
        let steps_of = |secs: f32| ((secs / dt).round()).max(1.0) as u32;
        match self.mode {
            Mode::Foot => {
                self.walker.step(zone, &pad.walk(&self.orbit), foot, dt);
                keep_out(&mut self.walker, &self.car);
            }
            Mode::ToDoor { steps } => {
                let door = self.car.point(DOOR);
                let gap = [door[0] - self.walker.pos[0], door[1] - self.walker.pos[2]];
                let far = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt();
                if far <= AT_DOOR {
                    let l = self.car.local([self.walker.pos[0], self.walker.pos[2]]);
                    self.mode = Mode::GettingIn { steps: 0, from: [l[0], self.walker.pos[1] - self.car.pos[1], l[1]] };
                    return self.step_biped(zone, pad, foot, u, dt);
                }
                // Its own walk there, slowing as it comes in so it stops on the spot.
                let k = (far / SLOW_IN).min(1.0) / far;
                let input = FootInput { dir: [gap[0] * k, gap[1] * k], ..FootInput::default() };
                self.walker.step(zone, &input, foot, dt);
                keep_out(&mut self.walker, &self.car);
                let limit = steps_of(u.reach / foot.walk.max(0.1) + DOOR_SLACK);
                self.mode = if steps + 1 >= limit {
                    // Something stands in the way, or the car moved off.
                    self.refused += 1;
                    Mode::Foot
                } else {
                    Mode::ToDoor { steps: steps + 1 }
                };
            }
            Mode::GettingIn { steps, from } => {
                let (n, total) = (steps + 1, steps_of(u.enter_time));
                let k = smooth(n as f32 / total as f32);
                let w = &mut self.walker;
                w.pos = on_car(&self.car, lerp3(from, SEAT, k));
                w.yaw = wrap(w.yaw + wrap(self.car.yaw - w.yaw) * ease(10.0, dt).max(k));
                (w.vel, w.on_box, w.grounded) = ([0.0; 3], None, true);
                self.mode = if n >= total {
                    self.entries += 1;
                    Mode::Driving
                } else {
                    Mode::GettingIn { steps: n, from }
                };
            }
            Mode::Driving => {
                let w = &mut self.walker;
                w.pos = on_car(&self.car, SEAT);
                w.yaw = self.car.yaw;
                (w.vel, w.on_box, w.grounded) = ([0.0; 3], None, true);
            }
            Mode::GettingOut { steps, to } => {
                let (n, total) = (steps + 1, steps_of(u.exit_time));
                let k = smooth(n as f32 / total as f32);
                self.walker.pos = on_car(&self.car, lerp3(SEAT, [to[0], 0.0, to[1]], k));
                self.walker.yaw = self.car.yaw;
                if n < total {
                    self.mode = Mode::GettingOut { steps: n, to };
                    return;
                }
                // Out: on its feet at the spot, if it is still clear (the car
                // may have rolled on meanwhile); else the next clear one; with
                // none it stays in.
                match Some(to).filter(|t| clear(zone, &self.car, *t)).or_else(|| exit_spot(zone, &self.car)) {
                    Some(spot) => {
                        let p = self.car.point(spot);
                        self.walker = Walker::at([p[0], self.car.pos[1], p[1]], self.car.yaw);
                        self.exits += 1;
                        self.mode = Mode::Foot;
                    }
                    None => {
                        self.refused += 1;
                        self.walker.pos = self.seat();
                        self.mode = Mode::Driving;
                    }
                }
            }
        }
    }

    /// Keep the orbit camera in front of the car when it stands between the
    /// camera and the biped (as [`Orbit::clear`] does for the zone's boxes).
    fn clear_of_car(&mut self, margin: f32) {
        if let Some(t) = ray_box(self.orbit.focus, self.orbit.back(), self.orbit.reach(), &self.car.body(), margin) {
            self.orbit.room = self.orbit.room.min(t.max(NEAR));
        }
    }
}

impl Mechanic for EnterExit {
    fn id(&self) -> &'static str {
        "enterexit"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.restart();
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (u, foot, drive, lags, margin) = {
            let r = s.world.res::<ParamRegistry>();
            self.car_view = self.car_tune.view(&r);
            (self.tune.values(&r), self.foot.values(&r), self.car_tune.values(&r), self.car_tune.lags(&r), self.view.cam.values(&r).margin)
        };
        let pad = self.pad(s);
        // The one action that changes which controller the input drives.
        if pad.enter {
            self.press(s.zone, u.reach);
        }

        // The car: driven only with the biped in it. Left to itself it
        // coasts on with the speed it had, then its handbrake holds it.
        let controls = if self.mode == Mode::Driving { pad.drive() } else { Controls { handbrake: self.parked, ..COAST } };
        self.car.step(s.zone, &controls, &drive, s.dt);
        let still = self.car.vel[0].abs() < PARKED_SPEED && self.car.vel[1].abs() < PARKED_SPEED;
        if self.mode == Mode::Driving {
            self.parked = false;
        } else if self.parked {
            // Held where it stopped: its corners still ride the ground and
            // push the boxes that run into it, but it is not moved.
            (self.car.pos[0], self.car.pos[2], self.car.yaw, self.car.vel) = (self.hold[0], self.hold[1], self.hold[2], [0.0; 2]);
        } else if still {
            self.park();
        }
        self.car_top = self.car_top.max(self.car.forward_speed());

        self.step_biped(s.zone, &pad, &foot, &u, s.dt);

        // The cameras: the chase camera always trails the car; the orbit
        // camera trails the biped and, while it is in the car, swings round
        // behind the car with the chase camera, so getting out starts from
        // there. The drawn one moves between them over the blend time.
        self.chase.follow_split(self.car.pos, self.car.yaw, lags[0], lags[1], s.dt);
        let seated = self.mode.seated();
        if seated {
            self.orbit.yaw = wrap(self.orbit.yaw + wrap(self.chase.yaw - self.orbit.yaw) * ease(lags[0], s.dt));
        }
        let look = if s.auto.is_some() || seated { None } else { Some(&self.actions.look) };
        (self.fov, self.look_at) = self.view.step(s.world, &mut self.orbit, look, self.walker.pos, &s.zone.bodies, s.dt);
        self.clear_of_car(margin);
        let by = s.dt / u.blend_time.max(s.dt);
        let b = self.blend + if seated { by } else { -by };
        // The last step's sum lands on the end (not a hair short of it).
        self.blend = if b >= 1.0 - BLEND_SNAP { 1.0 } else if b <= BLEND_SNAP { 0.0 } else { b };

        let eye = self.pose().eye;
        self.cam_lowest = self.cam_lowest.min(eye[1]);
        if let Some(l) = self.last_eye {
            self.cam_jump = self.cam_jump.max(((eye[0] - l[0]).powi(2) + (eye[1] - l[1]).powi(2) + (eye[2] - l[2]).powi(2)).sqrt());
        }
        self.last_eye = Some(eye);
    }

    fn player(&self) -> Player {
        if self.mode == Mode::Driving {
            return Player { pos: self.seat(), on_box: self.car.on_box };
        }
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.pose();
        self.car_view.draw(d.rw, &d.paint, &self.car);
        let w = &self.walker;
        match self.mode {
            // Seated: hidden.
            Mode::Driving => {}
            Mode::Foot | Mode::ToDoor { .. } => biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded),
            Mode::GettingIn { .. } | Mode::GettingOut { .. } => biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, 0.0, false),
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let gap = ((self.walker.pos[0] - self.car.pos[0]).powi(2) + (self.walker.pos[2] - self.car.pos[2]).powi(2)).sqrt();
        vec![
            ("mode", f32::from(self.mode.number())),
            ("in_car", f32::from(u8::from(self.mode == Mode::Driving))),
            ("entries", self.entries as f32),
            ("exits", self.exits as f32),
            ("refused", self.refused as f32),
            ("car_top_speed", self.car_top),
            ("car_speed", self.car.forward_speed()),
            ("car_x", self.car.pos[0]),
            ("car_z", self.car.pos[2]),
            ("car_heading", self.car.yaw),
            ("parked", f32::from(u8::from(self.parked))),
            ("from_car", gap),
            ("blend", self.blend),
            ("cam_lowest", self.cam_lowest),
            ("cam_jump", self.cam_jump),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::{Paint, Scene};
    use evani_core::App;
    use evani_core::input::{KeyCode, RawEvent};
    use evani_core::play::PlayMode;
    use evani_core::plugin::{KitPlugin, LookData};
    use evani_physics::bodies::Body;
    use evani_render::RenderWorld;

    const FRAME: f64 = 1000.0 / 60.0;
    /// An open corner of the zone, away from every box and block.
    const OPEN: V3 = [16.0, 0.0, -20.0];

    /// The starter as a game puts it in, with the biped and the car where
    /// `layout` says.
    struct Placed(Layout);

    impl KitPlugin for Placed {
        fn name(&self) -> &'static str {
            "mechanics"
        }

        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            let layout = self.0;
            crate::build_with(kit, "kit.mechanics", move |kit, prefix| {
                let mut e = build(kit, prefix)?;
                e.layout = layout;
                Ok(Box::new(e))
            })
        }

        fn free_roam(&self) -> bool {
            true
        }
    }

    fn app(layout: Layout) -> App {
        let mut a = App::new("t").with_play_mode(PlayMode::FreeRoam).with_kit(Placed(layout));
        a.start();
        a
    }

    fn key(a: &mut App, code: &str, down: bool) {
        a.world.res_mut::<Input>().handle(&RawEvent::Key { code: KeyCode::new(code).unwrap(), down });
    }

    fn press_e(a: &mut App) {
        key(a, "KeyE", true);
        a.run_headless(1, FRAME);
        key(a, "KeyE", false);
    }

    fn own(a: &App, name: &str) -> f32 {
        a.world.res::<crate::Active>().0.report().iter().find(|(k, _)| *k == name).map_or(f32::NAN, |kv| kv.1)
    }

    fn player(a: &App) -> V3 {
        a.world.res::<crate::Active>().0.player().pos
    }

    /// The meshes the starter draws (the car, and the biped unless it is seated).
    fn drawn(a: &App) -> (usize, CameraPose) {
        let look = LookData::default();
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<crate::Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        (rw.meshes.len(), rw.camera)
    }

    /// The biped standing `out` m out from the car's driver's door (on its
    /// left), the car at [`OPEN`] turned `yaw`.
    fn by_the_door(yaw: f32, out: f32) -> Layout {
        let car = Car::at(OPEN, yaw);
        let p = car.point([DOOR[0] + out, DOOR[1]]);
        Layout { biped: [p[0], 0.0, p[1]], biped_yaw: yaw, car: OPEN, car_yaw: yaw, in_car: false }
    }

    #[test]
    fn getting_in_needs_the_door_side_within_reach_and_about_the_cars_height() {
        let car = Car::at(OPEN, 0.4);
        let at = |l: [f32; 2], y: f32| {
            let p = car.point(l);
            [p[0], y, p[1]]
        };
        assert!(can_enter(&car, at(DOOR, 0.0), 2.0), "at the door");
        assert!(can_enter(&car, at([DOOR[0] + 1.9, DOOR[1]], 0.0), 2.0) && !can_enter(&car, at([DOOR[0] + 2.1, DOOR[1]], 0.0), 2.0), "within the reach only");
        // The passenger side is not the door side, however long the reach.
        assert!(!can_enter(&car, at([-DOOR[0], DOOR[1]], 0.0), 5.0) && can_enter(&car, at([DOOR[0] + 2.1, DOOR[1]], 0.0), 5.0));
        // Off the ground beside it (on a box, mid-jump high up): no.
        assert!(!can_enter(&car, at(DOOR, 1.5), 2.0) && can_enter(&car, at(DOOR, 0.6), 2.0));

        // In play: E on the passenger side does nothing (counted).
        let car = Car::at(OPEN, 0.0);
        let p = car.point([-DOOR[0] - 0.5, DOOR[1]]);
        let mut a = app(Layout { biped: [p[0], 0.0, p[1]], biped_yaw: 0.0, ..by_the_door(0.0, 0.0) });
        a.run_headless(10, FRAME);
        press_e(&mut a);
        a.run_headless(30, FRAME);
        assert_eq!((own(&a, "mode"), own(&a, "refused")), (0.0, 1.0), "on the passenger side, E is refused");

        // On the door side, 1.5 m out: it walks to the door, steps in over
        // enter_time (0.8 s, 48 steps) and is seated and hidden.
        let mut a = app(by_the_door(0.0, 1.5));
        a.run_headless(10, FRAME);
        let (on_foot, _) = drawn(&a);
        press_e(&mut a);
        let (mut seen, mut getting_in, mut start) = (vec![own(&a, "mode") as u8], 0u32, player(&a));
        for _ in 0..200 {
            a.run_headless(1, FRAME);
            let m = own(&a, "mode") as u8;
            if seen.last() != Some(&m) {
                seen.push(m);
            }
            if m == 1 {
                start = player(&a);
            }
            getting_in += u32::from(m == 2);
        }
        assert_eq!(seen, vec![1, 2, 3], "walk to the door, get in, drive");
        let door = Car::at(OPEN, 0.0).point(DOOR);
        assert!(((start[0] - door[0]).powi(2) + (start[2] - door[1]).powi(2)).sqrt() <= AT_DOOR + 0.01, "it walked to the door first: {start:?} for the door at {door:?}");
        assert_eq!(getting_in + 1, 48, "it stepped in over enter_time, seated on the 48th step");
        let (seated, _) = drawn(&a);
        assert!(seated + 5 < on_foot && own(&a, "entries") == 1.0, "seated, the biped is hidden: {seated} meshes against {on_foot} on foot");

        // A longer enter_reach lets it get in from further off.
        let mut a = app(by_the_door(0.0, 3.0));
        a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.enterexit.enter_reach", evani_core::params::ParamValue::F32(3.5)).unwrap();
        a.run_headless(10, FRAME);
        press_e(&mut a);
        a.run_headless(150, FRAME);
        assert_eq!(own(&a, "mode"), 3.0, "3 m out, with a reach of 3.5 m");
    }

    #[test]
    fn a_box_in_the_way_to_the_door_gives_the_try_up() {
        // The biped 1.8 m out from the door, a fixed block between.
        let l = by_the_door(0.0, 1.8);
        let mut a = app(l);
        let car = Car::at(OPEN, 0.0);
        let mid = car.point([DOOR[0] + 0.9, DOOR[1]]);
        a.world.res_mut::<Zone>().add(Body::fixed([mid[0], 1.0, mid[1]], [0.15, 1.0, 1.5]));
        a.run_headless(5, FRAME);
        press_e(&mut a);
        a.run_headless(200, FRAME);
        assert_eq!((own(&a, "mode"), own(&a, "entries"), own(&a, "refused")), (0.0, 0.0, 1.0), "it could not reach the door, and is on foot again");
    }

    #[test]
    fn getting_out_takes_the_first_clear_spot_never_inside_a_block_a_box_or_the_car() {
        let spheres_clear = |zone: &Zone, car: &Car, spot: [f32; 2]| {
            let p = car.point(spot);
            let l = car.local(p);
            let outside_car = l[0].abs() >= BODY_HALF[0] + FEET_R || l[1].abs() >= BODY_HALF[2] + FEET_R;
            outside_car && [FEET_R, CHEST_Y].into_iter().all(|h| zone.bodies.bodies.iter().all(|b| !inside([p[0], car.pos[1] + h, p[1]], b, FEET_R)))
        };
        let yaw = 0.4;
        let car = Car::at(OPEN, yaw);
        let turn = [0.0, (yaw * 0.5).sin(), 0.0, (yaw * 0.5).cos()];
        let block = |car: &Car, l: [f32; 2], half: V3| {
            let p = car.point(l);
            Body::fixed([p[0], half[1], p[1]], half).rotated(turn)
        };
        // In the open: the driver's door.
        let mut z = Zone::new(Scene::Shared);
        assert_eq!(exit_spot(&z, &car), Some(DOOR));
        // A wall along the driver's side: the passenger door.
        z.add(block(&car, [BESIDE + 0.2, 0.0], [0.3, 1.0, 2.5]));
        assert_eq!(exit_spot(&z, &car), Some([-BESIDE, -0.25]));
        // And a free box at the passenger door: the passenger side behind it.
        z.add(Body::dynamic({
            let p = car.point([-BESIDE, -0.1]);
            [p[0], 0.5, p[1]]
        }, [0.5; 3], 12.0));
        let s = exit_spot(&z, &car);
        assert_eq!(s, Some([-BESIDE, -1.25]));
        // Walls on both sides: behind it.
        z.add(block(&car, [-BESIDE - 0.2, 0.0], [0.3, 1.0, 2.5]));
        assert_eq!(exit_spot(&z, &car), Some([0.0, -END]));
        // Boxed in all round, near and a metre out: no spot, it stays in.
        z.add(block(&car, [0.0, -END - 0.4], [2.5, 1.0, 1.2]));
        z.add(block(&car, [0.0, END + 0.4], [2.5, 1.0, 1.2]));
        z.add(block(&car, [BESIDE + 1.0, 0.0], [0.6, 1.0, 2.5]));
        z.add(block(&car, [-BESIDE - 1.0, 0.0], [0.6, 1.0, 2.5]));
        assert_eq!(exit_spot(&z, &car), None);
        // Every spot it may take is clear by the biped's own spheres.
        let open = Zone::new(Scene::Shared);
        for s in EXIT_SPOTS {
            assert!(!clear(&open, &car, s) || spheres_clear(&open, &car, s), "{s:?}");
        }
        // The zone's edge on the driver's side (heading -z, its left is -x): the passenger door.
        let edge = Car::at([-(HALF_ZONE - BODY_HALF[0] - 0.1), 0.0, -20.0], core::f32::consts::PI);
        assert_eq!(exit_spot(&open, &edge), Some([-BESIDE, -0.25]));
        // Beside the steps' side, the driver's side against them (heading +z, its left is +x).
        let steps = Car::at([7.5 - BODY_HALF[0] - 0.1, 0.0, 2.0], 0.0);
        let s = exit_spot(&open, &steps);
        assert!(s.is_some_and(|s| s[0] < 0.0 && spheres_clear(&open, &steps, s)), "the passenger side: {s:?}");
    }

    const HALF_ZONE: f32 = crate::zone::HALF;

    #[test]
    fn it_gets_out_on_the_passenger_side_when_a_block_stands_at_the_drivers_door_and_stays_in_when_boxed_in() {
        // Seated in the car beside the steps, its driver's side against them.
        let at = [7.5 - BODY_HALF[0] - 0.1, 0.0, 2.0];
        let mut a = app(Layout { car: at, car_yaw: 0.0, in_car: true, ..Layout::default() });
        a.run_headless(5, FRAME);
        assert_eq!(own(&a, "mode"), 3.0, "it starts in the car");
        press_e(&mut a);
        a.run_headless(60, FRAME);
        let p = player(&a);
        assert!(own(&a, "mode") == 0.0 && p[0] < at[0] - BODY_HALF[0], "out on the passenger side: {p:?}");
        let z = a.world.res::<Zone>();
        assert!(z.bodies.bodies.iter().all(|b| !inside([p[0], p[1] + FEET_R, p[2]], b, FEET_R - 0.01) && !inside([p[0], p[1] + CHEST_Y, p[2]], b, FEET_R - 0.01)), "and not inside a block: {p:?}");
    }

    #[test]
    fn a_car_left_moving_coasts_on_to_a_stop_then_stays_where_it_was_left() {
        // Seated, along open ground up the zone's right side.
        let mut a = app(Layout { car: [16.0, 0.0, -25.0], car_yaw: 0.0, in_car: true, ..Layout::default() });
        a.run_headless(5, FRAME);
        key(&mut a, "KeyW", true);
        a.run_headless(36, FRAME);
        key(&mut a, "KeyW", false);
        let left_at = own(&a, "car_speed");
        press_e(&mut a);
        // No one drives it: it never speeds up, and it is still moving as the biped gets out.
        let (mut speeds, mut out_at) = (vec![left_at], None);
        for k in 0..400 {
            a.run_headless(1, FRAME);
            speeds.push(own(&a, "car_speed"));
            if out_at.is_none() && own(&a, "mode") == 0.0 {
                out_at = Some((k, player(&a), own(&a, "car_speed")));
            }
        }
        let (_, feet, speed_out) = out_at.unwrap();
        assert!(left_at > 4.0 && speed_out > 2.5, "left at {left_at} m/s, still {speed_out} m/s as the biped got out: its speed kept");
        assert!(speeds.windows(2).all(|w| w[1] <= w[0] + 1e-6), "it coasts down, never up: {speeds:?}");
        assert!(own(&a, "car_speed") == 0.0 && own(&a, "parked") == 1.0, "stopped and held");
        assert!(player(&a) == feet, "the biped stays where it got out: {feet:?} to {:?}", player(&a));
        let stopped = [own(&a, "car_x"), own(&a, "car_z")];
        a.run_headless(180, FRAME);
        assert_eq!([own(&a, "car_x"), own(&a, "car_z")], stopped, "and the car stays where it stopped");
        assert!(stopped[1] > -25.0 + 3.0, "it coasted on: {stopped:?}");

        // Left on the ramp, its handbrake holds it there.
        let mut a = app(Layout { car: [-10.0, 1.0, 10.0], car_yaw: 0.0, ..Layout::default() });
        a.run_headless(30, FRAME);
        let held = [own(&a, "car_x"), own(&a, "car_z")];
        a.run_headless(120, FRAME);
        assert!(own(&a, "car_speed") == 0.0 && (own(&a, "car_z") - held[1]).abs() < 0.01, "held on the ramp: {held:?} to {}", own(&a, "car_z"));
    }

    #[test]
    fn the_biped_is_kept_out_of_the_car() {
        // Walking straight at the car's flank: it stops against it, and the car does not move.
        let l = by_the_door(0.0, 2.0);
        let mut a = app(Layout { biped_yaw: -core::f32::consts::FRAC_PI_2, ..l });
        a.run_headless(5, FRAME);
        key(&mut a, "KeyW", true);
        a.run_headless(120, FRAME);
        key(&mut a, "KeyW", false);
        let car = Car::at(OPEN, 0.0);
        let side = car.local({
            let p = player(&a);
            [p[0], p[2]]
        });
        assert!(side[0] >= BODY_HALF[0] + FEET_R - 1e-4 && side[0] < BODY_HALF[0] + FEET_R + 0.1, "against the car's flank, never in it: {side:?}");
        assert_eq!([own(&a, "car_x"), own(&a, "car_z")], [OPEN[0], OPEN[2]]);
        // Put inside it, it is moved out across the nearer side.
        let mut w = Walker::at(OPEN, 0.0);
        w.pos[0] += 0.5;
        w.vel = [-2.0, 0.0, 0.0];
        keep_out(&mut w, &car);
        assert!((w.pos[0] - (OPEN[0] + BODY_HALF[0] + FEET_R)).abs() < 1e-5 && w.vel[0] == 0.0, "{w:?}");
    }

    #[test]
    fn the_camera_blends_from_the_orbit_to_the_chase_camera_and_back_over_the_blend_time_never_under_the_ground() {
        // Two cameras on opposite sides of their targets: the blend swings
        // round, never through the point it looks at, never below the lower eye.
        let a = CameraPose { eye: [0.0, 3.5, -6.0], target: [0.0, 1.3, 0.0], up: [0.0, 1.0, 0.0], fov_y_deg: 55.0 };
        let b = CameraPose { eye: [1.0, 0.31, 9.0], target: [1.0, 0.8, 1.0], up: [0.0, 1.0, 0.0], fov_y_deg: 60.0 };
        assert_eq!(blend(&a, &b, 0.0), a);
        let end = blend(&a, &b, 1.0);
        assert!(end.eye.iter().zip(b.eye).all(|(x, y)| (x - y).abs() < 1e-4) && end.target == b.target, "{end:?}");
        let mut last = a.eye;
        for k in 0..=100 {
            let c = blend(&a, &b, k as f32 / 100.0);
            let out = ((c.eye[0] - c.target[0]).powi(2) + (c.eye[2] - c.target[2]).powi(2)).sqrt();
            assert!(c.eye[1] >= b.eye[1] - 1e-4 && c.eye[1] >= MIN_EYE && out >= 6.0 - 1e-3, "step {k}: {c:?}");
            let moved = ((c.eye[0] - last[0]).powi(2) + (c.eye[1] - last[1]).powi(2) + (c.eye[2] - last[2]).powi(2)).sqrt();
            assert!(moved < 0.5, "step {k}: moved {moved}");
            last = c.eye;
        }

        // In play: getting in, the drawn camera reaches the chase camera in
        // camera_blend_time (0.3 s here, 18 steps), then back on getting out.
        let mut a = app(by_the_door(0.0, 0.0));
        a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.enterexit.camera_blend_time", evani_core::params::ParamValue::F32(0.3)).unwrap();
        a.run_headless(10, FRAME);
        let (mut blends, mut eyes) = (Vec::new(), vec![drawn(&a).1.eye]);
        for _ in 0..2 {
            press_e(&mut a);
            for k in 0..100 {
                if k > 0 {
                    a.run_headless(1, FRAME);
                }
                blends.push(own(&a, "blend"));
                eyes.push(drawn(&a).1.eye);
            }
        }
        let rising: Vec<&f32> = blends.iter().filter(|b| **b > 0.0 && **b < 1.0).collect();
        assert_eq!(rising.len(), 17 * 2, "18 steps each way, the in-between ones: {blends:?}");
        assert!(blends[99] == 1.0 && blends[199] == 0.0 && own(&a, "mode") == 0.0, "chase in the car, orbit out of it");
        for w in eyes.windows(2) {
            let moved = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
            assert!(moved < 0.8 && w[1][1] >= MIN_EYE, "no cut and never under the ground: {:?} to {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn its_own_values_are_parameters_with_a_range_a_unit_and_a_description() {
        let a = app(Layout::default());
        let reg = a.world.res::<ParamRegistry>();
        for name in ["enter_reach", "enter_time", "exit_time", "camera_blend_time"] {
            let d = reg.defs().iter().find(|d| d.name == format!("kit.mechanics.enterexit.{name}")).unwrap_or_else(|| panic!("{name}"));
            let evani_core::params::ParamValue::F32(v) = d.default else { panic!("{name}") };
            assert!(d.min < v && v < d.max && !d.unit.is_empty() && !d.description.is_empty(), "{d:?}");
        }
        // Explore's walk and camera, and Driving's car and chase camera, under their own names.
        for name in ["foot.walk_speed", "foot.jump_speed", "foot.cam_distance", "foot.look_height", "car.top_speed", "car.handbrake", "car.cam_distance", "car.cam_lag"] {
            assert!(reg.id(&format!("kit.mechanics.enterexit.{name}")).is_some(), "{name}");
        }
        assert_eq!(Values::default(), Values { reach: 2.0, enter_time: 0.8, exit_time: 0.6, blend_time: 0.7 });
    }
}
