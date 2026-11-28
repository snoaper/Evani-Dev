//! First person: walk, run, jump and look through the player's eyes. The
//! start of a first-person game.
//!
//! * W A S D or the left stick move, the way it looks; Shift runs; Space
//!   jumps.
//! * The mouse looks around through the pointer lock, which is asked for
//!   only after a click inside the game (Esc gives the pointer back). The
//!   arrow keys, the pad's right stick and a look pad on touch look too.
//! * The biped stands on the ground, the ramp, the steps and on top of
//!   boxes, and pushes the free boxes it walks into, as in Explore.
//!
//! All of the walking is [`crate::foot`]; this file adds the look, the eye
//! camera and the script of the automatic run. The biped is still drawn, so
//! looking down shows its own body and its shadow.

use evani_core::camera::CameraPose;
use evani_core::input::Input;
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{cos, radians, sin};

use crate::camera::{LOOK_PAD_SENSITIVITY, LookActions, look_actions, wrap};
use crate::foot::{Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: facing the low box, the tall box behind it (as
/// Explore).
pub const START: V3 = [0.0, 0.0, -6.0];
/// How far it can look up and down (degrees from level).
pub const TILT_LIMIT: f32 = 85.0;

/// The starter's state.
pub struct FirstPerson {
    actions: FootActions,
    look: LookActions,
    foot: FootTune,
    sens: F32Param,
    rate: F32Param,
    eye_height: F32Param,
    eye_ahead: F32Param,
    fov: F32Param,
    pub walker: Walker,
    /// The heading it looks along, and how far it looks up (radians).
    pub yaw: f32,
    pub tilt: f32,
    view: [f32; 3],
}

/// The touch layout: a move stick on the left, a look pad on the right, Jump
/// and Run buttons and the pause button, all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 4.0, 26.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.firstperson.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<FirstPerson, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.firstperson");
    let q = |n: &str| format!("{p}.{n}");
    Ok(FirstPerson {
        actions,
        look,
        foot: foot_tune(kit, &p, Foot::default())?,
        sens: kit.param_f32(ParamDef::f32(&q("mouse_sens"), 0.12).range(0.01, 1.0).unit("deg/px").describe("Turn per pixel of mouse or look pad"))?,
        rate: kit.param_f32(ParamDef::f32(&q("look_rate"), 120.0).range(10.0, 360.0).unit("deg/s").describe("Turn rate on the arrow keys and the pad's right stick"))?,
        eye_height: kit.param_f32(ParamDef::f32(&q("eye_height"), 1.62).range(0.5, 2.5).unit("m").describe("How high above its feet the eye is"))?,
        eye_ahead: kit.param_f32(ParamDef::f32(&q("eye_ahead"), 0.25).range(0.0, 1.0).unit("m").describe("How far ahead of its middle the eye is (clear of its own head)"))?,
        fov: kit.param_f32(ParamDef::f32(&q("fov_y"), 70.0).range(20.0, 110.0).unit("deg").describe("The vertical field of view"))?,
        walker: Walker::at(START, 0.0),
        yaw: 0.0,
        tilt: 0.0,
        view: [1.62, 0.25, 70.0],
    })
}

/// A stick's (x, y) as a direction on the ground for a player looking along
/// heading `yaw` (stick up is ahead, stick right is to its right).
pub fn steer(yaw: f32, x: f32, y: f32) -> [f32; 2] {
    let (fx, fz) = (sin(yaw), cos(yaw));
    [fx * -y - fz * x, fz * -y + fx * x]
}

/// One run of the script: the stick, run and jump, and the look turning
/// (degrees a second; left and up are positive).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    run: bool,
    jump: bool,
    turn: f32,
    tilt: f32,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, run: false, jump: false, turn: 0.0, tilt: 0.0 };
const AHEAD: Auto = Auto { y: -1.0, ..REST };

/// The automatic run: walk up to the low box, jump onto it and stand there
/// with a look down at its own feet and up again, run off the far side into
/// the tall box (it tips), then a quarter turn to the right and a walk the
/// new way.
const SCRIPT: &[(u32, Auto)] = &[
    (30, REST),
    (60, AHEAD),
    (1, Auto { jump: true, ..AHEAD }),
    (40, AHEAD),
    (30, Auto { tilt: -120.0, ..REST }),
    (30, Auto { tilt: 120.0, ..REST }),
    (90, Auto { run: true, ..AHEAD }),
    (45, Auto { turn: -120.0, ..REST }),
    (60, AHEAD),
    (30, REST),
];

impl FirstPerson {
    fn eye(&self) -> V3 {
        let [height, ahead, _] = self.view;
        let w = self.walker.pos;
        [w[0] + sin(self.yaw) * ahead, w[1] + height, w[2] + cos(self.yaw) * ahead]
    }
}

impl Mechanic for FirstPerson {
    fn id(&self) -> &'static str {
        "firstperson"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.yaw = 0.0;
        self.tilt = 0.0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, sens, rate) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = [r.f32(self.eye_height), r.f32(self.eye_ahead), r.f32(self.fov)];
            (self.foot.values(&r), r.f32(self.sens), r.f32(self.rate))
        };
        // Look first, then move the way it looks.
        let (a, (turn, down)) = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                (a, (radians(a.turn) * s.dt, radians(-a.tilt) * s.dt))
            }
            None => (REST, self.look.turn(s.world, sens, rate, s.dt)),
        };
        self.yaw = wrap(self.yaw + turn);
        let limit = radians(TILT_LIMIT);
        self.tilt = (self.tilt - down).clamp(-limit, limit);
        let input = match s.auto {
            Some(_) => FootInput { dir: steer(self.yaw, a.x, a.y), run: a.run, jump: a.jump, held: true, air_jumps: 0 },
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                FootInput { dir: steer(self.yaw, i.value(k.move_x).clamp(-1.0, 1.0), i.value(k.move_y).clamp(-1.0, 1.0)), run: i.down(k.run), jump: i.just_pressed(k.jump), held: i.down(k.jump), air_jumps: 0 }
            }
        };
        self.walker.step(s.zone, &input, &t, s.dt);
        // Its body faces the way it looks.
        self.walker.yaw = self.yaw;
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        let eye = self.eye();
        let flat = cos(self.tilt);
        let target = [eye[0] + sin(self.yaw) * flat, eye[1] + sin(self.tilt), eye[2] + cos(self.yaw) * flat];
        d.rw.camera = CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg: self.view[2] };
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("speed", self.walker.speed()), ("heading", self.yaw), ("tilt", self.tilt)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_moves_the_way_it_looks() {
        // Looking along +z: ahead is +z, and the right of the view is -x.
        let f = steer(0.0, 0.0, -1.0);
        assert!(f[0].abs() < 1e-6 && (f[1] - 1.0).abs() < 1e-6, "{f:?}");
        let r = steer(0.0, 1.0, 0.0);
        assert!((r[0] + 1.0).abs() < 1e-6 && r[1].abs() < 1e-6, "{r:?}");
        // After a quarter turn to the right (the heading falls): ahead is -x.
        let f = steer(-core::f32::consts::FRAC_PI_2, 0.0, -1.0);
        assert!((f[0] + 1.0).abs() < 1e-5 && f[1].abs() < 1e-5, "{f:?}");
    }
}
