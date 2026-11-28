//! Platformer (side view): run and jump seen from the side, with coyote
//! time, a jump buffer, a short hop on a short press and one double jump.
//! The start of a platform game.
//!
//! * A D or the left stick run; Space (or W, or the up arrow) jumps, and
//!   again in the air for the double jump.
//! * Movement is held to one plane (the lane along x at [`LANE`]); the
//!   camera looks at it from the side and follows.
//! * The biped lands on boxes and ledges and pushes the free boxes it runs
//!   into; a tall one tips over.
//!
//! All of the running and jumping is [`crate::foot`]; this file adds the
//! lane, the side camera, the ledges and boxes of its own and the script of
//! the automatic run.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::{Body, V3};

use crate::camera::{FOV_Y, MIN_EYE, action, ease};
use crate::foot::{Foot, FootInput, FootTune, Walker, foot_tune_one_speed};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// The lane the biped is held to (z): an open strip of the zone.
pub const LANE: f32 = -16.0;
/// Where it starts along the lane.
pub const START: V3 = [-11.0, 0.0, LANE];
/// Facing along the lane (+x): forward is `(sin, 0, cos)`.
const FACE: f32 = core::f32::consts::FRAC_PI_2;
/// Along the lane (x): the low box to land on, the two ledges (each its
/// middle and the height of its top; half its length is [`LEDGE_HALF`]) and
/// the tall box that tips.
pub const LOW_BOX_X: f32 = -5.0;
pub const LEDGES: [(f32, f32); 2] = [(0.75, 1.6), (6.0, 2.4)];
pub const LEDGE_HALF: f32 = 1.75;
pub const TALL_BOX_X: f32 = 13.0;

/// The platformer's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub run: ActionId,
    pub jump: ActionId,
}

/// The starter's state.
pub struct Platformer {
    actions: Actions,
    foot: FootTune,
    air_jumps: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
    pub walker: Walker,
    /// The point the side camera looks at (it trails the biped).
    focus: V3,
    view: [f32; 3],
    /// Double jumps made.
    pub double_jumps: u32,
}

/// The touch layout: a run stick on the left, Jump on the right, the pause
/// button; all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new().stick(Stick::horizontal("run", "move_x").at(Anchor::BottomLeft, 8.0, 16.0).label("Run")).button(Button::hold("jump", "jump", "Jump").primary().at(Anchor::BottomRight, 4.0, 6.0)).pause("pause")
}

/// The walking values a platformer starts from: one speed, and more say in
/// the air than on a walk.
fn foot() -> Foot {
    Foot { walk: 6.0, run: 6.0, air: 0.7, ..Foot::default() }
}

/// Register the starter under `prefix` (parameters `<prefix>.platformer.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Platformer, PluginError> {
    let actions = Actions {
        run: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Run left and right.")?,
        jump: action(kit, ActionDef::button("jump", &["key:Space", "key:KeyW", "key:ArrowUp", "pad:button:0"]), "Jump; again in the air: the double jump.")?,
    };
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.platformer");
    let q = |n: &str| format!("{p}.{n}");
    Ok(Platformer {
        actions,
        foot: foot_tune_one_speed(kit, &p, foot())?,
        air_jumps: kit.param_f32(ParamDef::f32(&q("air_jumps"), 1.0).range(0.0, 3.0).step(1.0).describe("Jumps allowed in the air after the first (1: a double jump)"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&q("cam_distance"), 13.0).range(4.0, 40.0).unit("m").describe("How far to the side the camera stands"))?,
        cam_height: kit.param_f32(ParamDef::f32(&q("cam_height"), 2.2).range(0.0, 12.0).unit("m").describe("How far above the biped the camera stands"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&q("cam_lag"), 6.0).range(1.0, 60.0).unit("1/s").describe("How fast the camera catches up with the biped (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&q("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
        walker: Walker::at(START, FACE),
        focus: START,
        view: [13.0, 2.2, FOV_Y],
        double_jumps: 0,
    })
}

/// One run of the script: the stick, and the jump button (down this step,
/// and held).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    jump: bool,
    held: bool,
}

const REST: Auto = Auto { x: 0.0, jump: false, held: false };
const RIGHT: Auto = Auto { x: 1.0, jump: false, held: false };
/// The jump button going down, then held, while running right.
const PRESS: Auto = Auto { x: 1.0, jump: true, held: true };
const HOLD: Auto = Auto { x: 1.0, jump: false, held: true };

/// The automatic run: run to the low box and jump onto it, stand there; a
/// jump and a double jump up to the first ledge; a jump across to the
/// second; run off its end, and on into the tall box (it tips).
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (23, RIGHT),
    (1, PRESS),
    (30, HOLD),
    (40, REST),
    (6, RIGHT),
    (1, PRESS),
    (15, HOLD),
    (1, PRESS),
    (38, HOLD),
    (40, REST),
    (16, RIGHT),
    (1, PRESS),
    (30, HOLD),
    (40, REST),
    (84, RIGHT),
    (90, REST),
];

impl Mechanic for Platformer {
    fn id(&self) -> &'static str {
        "platformer"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.walker = Walker::at(START, FACE);
        self.focus = START;
        self.double_jumps = 0;
        // Its own blocks, all on the lane: a low wide box to land on, two
        // ledges in the air (the first needs the double jump), a tall thin
        // box that tips and a small stack past it.
        zone.add(Body::dynamic([LOW_BOX_X, 0.3, LANE], [1.0, 0.3, 0.8], 40.0).tagged(101));
        for (x, top) in LEDGES {
            zone.add(Body::fixed([x, top - 0.1, LANE], [LEDGE_HALF, 0.1, 0.8]));
        }
        zone.add(Body::dynamic([TALL_BOX_X, 0.9, LANE], [0.25, 0.9, 0.25], 12.0).tagged(102));
        for k in 0..2 {
            zone.add(Body::dynamic([TALL_BOX_X + 4.0, 0.5 + k as f32, LANE], [0.5; 3], 12.0).tagged(103 + k));
        }
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, air_jumps, lag) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = [r.f32(self.cam_distance), r.f32(self.cam_height), r.f32(self.fov)];
            (self.foot.values(&r), r.f32(self.air_jumps).round().clamp(0.0, 3.0) as u8, r.f32(self.cam_lag))
        };
        let a = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                Auto { x: i.value(self.actions.run).clamp(-1.0, 1.0), jump: i.just_pressed(self.actions.jump), held: i.down(self.actions.jump) }
            }
        };
        let before = self.walker.jumps;
        self.walker.step(s.zone, &FootInput { dir: [a.x, 0.0], run: false, jump: a.jump, held: a.held, air_jumps }, &t, s.dt);
        if self.walker.jumps > before && self.walker.jumps >= 2 {
            self.double_jumps += 1;
        }
        // Held to its plane: whatever pushed it sideways is taken back.
        self.walker.pos[2] = LANE;
        self.walker.vel[2] = 0.0;
        let k = ease(lag, s.dt);
        let w = self.walker.pos;
        self.focus.iter_mut().zip(w).for_each(|(f, t)| *f += (t - *f) * k);
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        // From the side: +x is to the right of the picture.
        let [dist, height, fov] = self.view;
        let f = self.focus;
        d.rw.camera = CameraPose { eye: [f[0], (f[1] + height).max(MIN_EYE), LANE + dist], target: [f[0], f[1] + 1.0, LANE], up: [0.0, 1.0, 0.0], fov_y_deg: fov };
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("speed", self.walker.speed()), ("double_jumps", self.double_jumps as f32), ("lane_z", self.walker.pos[2]), ("height", self.walker.pos[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    /// The highest the biped gets from the ground with `air` air jumps, the
    /// second press 14 steps after the first.
    fn height(air: u8) -> f32 {
        let t = foot();
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([20.0, 0.0, LANE], FACE);
        let mut top = 0.0f32;
        for k in 0..90 {
            let i = FootInput { dir: [0.0, 0.0], run: false, jump: k == 0 || k == 14, held: true, air_jumps: air };
            w.step(&mut z, &i, &t, DT);
            top = top.max(w.pos[1]);
        }
        top
    }

    #[test]
    fn the_double_jump_reaches_a_ledge_a_single_jump_cannot() {
        let (one, two) = (height(0), height(1));
        assert!(one < LEDGES[0].1 && two > LEDGES[0].1 + 0.2, "one jump {one} m, with the double jump {two} m, the ledge {} m", LEDGES[0].1);
    }
}
