//! Explore (third person): walk, run and jump around with an orbit camera.
//! The start of an adventure or exploration game.
//!
//! * W A S D or the left stick moves, seen from the camera; Shift runs;
//!   Space jumps (once per press, with coyote time and a jump buffer).
//! * The mouse (held, or through the pointer lock), the arrow keys, the
//!   pad's right stick, the touch look pad or the touch turn stick turn the
//!   camera, which circles the biped, never goes under the ground and comes
//!   in front of any box, the ramp or a step that stands between it and the
//!   biped ([`crate::camera::Orbit::clear`]), so it is never inside one.
//! * The biped stands on the ground, the ramp, the steps and on top of
//!   boxes, and pushes the free boxes it walks into; a tall one tips over.
//!
//! All of the walking is [`crate::foot`]; all this file adds is the input,
//! the camera, its parameters and the script of the automatic run.

use evani_core::input::Input;
use evani_core::params::ParamRegistry;
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::V3;

// The camera's own values live with the other cameras, so a starter that
// uses the Explore camera (Building, Melee, Gather and craft) shares the same code.
pub use crate::camera::{Cam, CamTune, LOOK_AT, cam_tune};
use crate::camera::{ExploreCam, FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, look_actions};
use crate::foot::{Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: facing the low box, the tall box behind it.
pub const START: V3 = [0.0, 0.0, -6.0];

/// The starter's state.
pub struct Explore {
    actions: FootActions,
    look: LookActions,
    foot: FootTune,
    view: ExploreCam,
    pub walker: Walker,
    pub cam: Orbit,
    fov: f32,
    /// The look height last read, for the camera put back by [`Mechanic::reset`].
    look_at: f32,
    /// Since the start: the fastest it went along the ground (m/s), the
    /// jumps it made, and the lowest the camera's eye came (m).
    top_speed: f32,
    jumps: u32,
    cam_lowest: f32,
}

/// The touch layout: a move stick on the left; on the right a look pad to
/// drag (on the mouse's look actions) and a turn stick (on the arrow keys'
/// and the pad's right stick's); Jump and Run buttons and the pause button.
/// Every action a key drives has a control here.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .stick(Stick::two_axis("turn", "look_x", "look_y").fixed().at(Anchor::BottomRight, 24.0, 8.0).label("Turn"))
        .button(Button::hold("jump", "jump", "Jump").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 4.0, 28.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.explore.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Explore, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.explore");
    let cam = Cam::default();
    let mut e = Explore {
        actions,
        look,
        foot: foot_tune(kit, &p, Foot::default())?,
        view: ExploreCam::register(kit, &p, cam)?,
        walker: Walker::at(START, 0.0),
        cam: start_cam(cam.look_height),
        fov: FOV_Y,
        look_at: cam.look_height,
        top_speed: 0.0,
        jumps: 0,
        cam_lowest: 0.0,
    };
    e.restart();
    Ok(e)
}

fn focus(feet: V3, look_at: f32) -> V3 {
    [feet[0], feet[1] + look_at, feet[2]]
}

fn start_cam(look_at: f32) -> Orbit {
    Orbit::behind(focus(START, look_at), 0.0)
}

/// One run of the script: the stick, run and jump.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    run: bool,
    jump: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, run: false, jump: false };
const AHEAD: Auto = Auto { x: 0.0, y: -1.0, run: false, jump: false };

/// The automatic run: walk up to the low box, jump onto it and stand there,
/// run off its far side into the tall box (it tips), then walk off to the
/// right (the camera's right: -x), onto open ground where the camera sees it.
const SCRIPT: &[(u32, Auto)] = &[
    (30, REST),
    (60, AHEAD),
    (1, Auto { jump: true, ..AHEAD }),
    (40, AHEAD),
    (30, REST),
    (90, Auto { run: true, ..AHEAD }),
    (60, Auto { x: 1.0, y: 0.0, run: false, jump: false }),
    (30, REST),
];

impl Explore {
    /// The biped and the camera at the start, the run's own numbers at zero.
    fn restart(&mut self) {
        self.walker = Walker::at(START, 0.0);
        self.cam = start_cam(self.look_at);
        self.top_speed = 0.0;
        self.jumps = 0;
        self.cam_lowest = self.cam.pose(self.fov).eye[1];
    }
}

impl Mechanic for Explore {
    fn id(&self) -> &'static str {
        "explore"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.restart();
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let t = self.foot.values(&s.world.res::<ParamRegistry>());
        let input = match s.auto {
            // The script's stick is read from the start camera, which stands still.
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                FootInput { dir: self.cam.steer(a.x, a.y), run: a.run, jump: a.jump, held: true, air_jumps: 0 }
            }
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                FootInput { dir: self.cam.steer(i.value(a.move_x).clamp(-1.0, 1.0), i.value(a.move_y).clamp(-1.0, 1.0)), run: i.down(a.run), jump: i.just_pressed(a.jump), held: i.down(a.jump), air_jumps: 0 }
            }
        };
        let jumps = self.walker.jumps;
        self.walker.step(s.zone, &input, &t, s.dt);
        self.jumps += u32::from(self.walker.jumps > jumps);
        self.top_speed = self.top_speed.max(self.walker.speed());

        // The camera: turned by the look input within its tilt limits (none
        // while the automatic run plays, so the run is the same every time),
        // trailing the biped, then kept clear of the boxes, the ramp and the steps.
        let look = if s.auto.is_some() { None } else { Some(&self.look) };
        (self.fov, self.look_at) = self.view.step(s.world, &mut self.cam, look, self.walker.pos, &s.zone.bodies, s.dt);
        self.cam_lowest = self.cam_lowest.min(self.cam.pose(self.fov).eye[1]);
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
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("speed", self.walker.speed()), ("top_speed", self.top_speed), ("jumps", self.jumps as f32), ("heading", self.walker.yaw), ("cam_lowest", self.cam_lowest)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{MIN_EYE, PITCH_MAX, PITCH_MIN, inside};
    use crate::zone::Scene;
    use evani_physics::collide::trig::radians;
    use core::f32::consts::{PI, TAU};

    const DT: f32 = 1.0 / 60.0;

    /// The biped's look point at `feet`, and the camera that circles it,
    /// settled for a second where it stands (a fixed camera, kept clear when
    /// `clear` is set).
    fn settled(zone: &Zone, feet: V3, yaw: f32, pitch_deg: f32, clear: bool) -> Orbit {
        let c = Cam::default();
        let mut o = Orbit::behind(focus(feet, c.look_height), yaw);
        o.turn_within((0.0, radians(pitch_deg) - o.pitch), radians(c.pitch_min), radians(c.pitch_max));
        if clear {
            for _ in 0..60 {
                o.clear(&zone.bodies, c.margin, c.glide, DT);
            }
        }
        o
    }

    #[test]
    fn the_camera_is_never_inside_a_box_the_ramp_or_a_step_nor_under_the_ground_however_it_is_turned() {
        let zone = Zone::new(Scene::Shared);
        // Where the biped can stand: by both sides of the platform and its
        // front, beside the ramp and on it, by the steps and in front of the
        // tallest, beside the stack, on the low box, by the pyramid, on the
        // platform, and in the open.
        let spots: [V3; 13] = [
            [-7.6, 0.0, 16.0],
            [-12.4, 0.0, 16.0],
            [-10.0, 0.0, 18.4],
            [-7.6, 0.0, 9.0],
            [-10.0, 1.0, 10.0],
            [7.1, 0.0, 3.5],
            [9.0, 0.0, 6.9],
            [5.0, 0.0, 6.0],
            [0.0, 0.6, 0.0],
            [0.0, 0.0, 12.3],
            [-10.0, 2.0, 16.0],
            [15.0, 0.0, -15.0],
            [0.0, 0.0, -6.0],
        ];
        let (mut checked, mut kept_out) = (0, 0);
        for feet in spots {
            for k in 0..24 {
                let yaw = -PI + TAU * k as f32 / 24.0;
                for pitch in [PITCH_MIN, 0.0, 10.0, 20.0, 45.0, PITCH_MAX] {
                    let eye = settled(&zone, feet, yaw, pitch, true).pose(FOV_Y).eye;
                    assert!(eye[1] >= MIN_EYE, "above the ground: feet {feet:?}, heading {yaw}, tilt {pitch}: {eye:?}");
                    for b in &zone.bodies.bodies {
                        assert!(!inside(eye, b, 0.0), "outside every box: feet {feet:?}, heading {yaw}, tilt {pitch}: eye {eye:?} in the box at {:?}", b.pos);
                    }
                    checked += 1;
                    // Without the room-keeping the same camera would be in a box.
                    let bare = settled(&zone, feet, yaw, pitch, false).pose(FOV_Y).eye;
                    kept_out += usize::from(zone.bodies.bodies.iter().any(|b| inside(bare, b, 0.0)));
                }
            }
        }
        println!("explore camera: {checked} views checked, {kept_out} of them kept out of a box");
        // 18 of the 1872 when this was written.
        assert!(kept_out >= 15, "the test bites: {kept_out} views would have been inside a box without it");
    }

    #[test]
    fn the_camera_comes_in_at_once_and_glides_back_out() {
        let zone = Zone::new(Scene::Shared);
        let c = Cam::default();
        // Beside the platform's side (x -8), looking along +x at the biped: the platform is right behind the camera.
        let mut o = Orbit::behind(focus([-7.6, 0.0, 16.0], c.look_height), core::f32::consts::FRAC_PI_2);
        o.clear(&zone.bodies, c.margin, c.glide, DT);
        assert!(o.reach() < 0.5, "in front of the platform at once: {}", o.reach());
        // The way clears (the biped walked on): the camera glides out, it does not jump.
        let open = Zone::new(Scene::Shared);
        let mut o2 = o;
        o2.focus = focus([15.0, 0.0, -15.0], c.look_height);
        o2.clear(&open.bodies, c.margin, c.glide, DT);
        assert!(o2.reach() > o.reach() && o2.reach() < 1.0, "a glide, not a jump: {} to {}", o.reach(), o2.reach());
        for _ in 0..180 {
            o2.clear(&open.bodies, c.margin, c.glide, DT);
        }
        assert!((o2.reach() - o2.dist).abs() < 0.01, "back out to its distance: {}", o2.reach());
    }

    #[test]
    fn its_tilt_is_held_within_its_own_limits() {
        let mut o = Orbit::behind([0.0, 1.3, 0.0], 0.0);
        o.turn_within((0.0, 10.0), radians(-20.0), radians(30.0));
        assert!((o.pitch - radians(30.0)).abs() < 1e-6, "{}", o.pitch);
        o.turn_within((0.0, -10.0), radians(-20.0), radians(30.0));
        assert!((o.pitch - radians(-20.0)).abs() < 1e-6, "{}", o.pitch);
        // Limits the wrong way round give the lower one, never a panic.
        o.turn_within((0.0, 1.0), radians(40.0), radians(30.0));
        assert!((o.pitch - radians(40.0)).abs() < 1e-6, "{}", o.pitch);
    }
}
