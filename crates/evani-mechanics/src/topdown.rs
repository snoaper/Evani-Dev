//! Top-down movement: move seen from above and face where you aim, with a
//! dash. The start of a top-down action or adventure game.
//!
//! * W A S D or the left stick move, by the picture (W is up the screen).
//! * The biped faces the aim: the mouse pointer's place on the ground, or the
//!   right stick (the arrow keys); with neither it faces where it goes.
//! * Space dashes: a short burst the way it moves (or faces), then a
//!   cooldown. Dashing into a free box knocks it over.
//! * The camera looks down from above and follows.
//!
//! The walking is [`crate::foot`] (no jump here); this file adds the aim, the
//! dash, the camera and the script of the automatic run.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchControls, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{atan2, cos, sin};
use evani_render::RenderWorld;

use crate::camera::{TopDown, TopDownTune, action, by_picture, ground_under, top_down_tune, wrap};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::biped;
use crate::telemetry::Player;
use crate::zone::{MARK, Zone, mark};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: the low box and, further on, the tall box are up
/// and to the right of the picture (the picture's right is -x).
pub const START: V3 = [3.0, 0.0, -4.0];

/// The top-down actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub aim_x: ActionId,
    pub aim_y: ActionId,
    pub dash: ActionId,
}

/// The values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    walk: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    dash_speed: F32Param,
    dash_time: F32Param,
    dash_cooldown: F32Param,
    cam: TopDownTune,
}

/// The dash: a burst that lasts `left` seconds, and the wait before the next.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dash {
    /// Seconds of burst left (0: not dashing).
    pub left: f32,
    /// Seconds until it may dash again.
    pub cooldown: f32,
    /// The way it dashes, (x, z).
    pub dir: [f32; 2],
}

impl Dash {
    /// The dash button went down: start a burst along `dir` if the last one
    /// is over and the cooldown has run out. True when it started.
    pub fn press(&mut self, dir: [f32; 2], time: f32, cooldown: f32) -> bool {
        if self.left > 0.0 || self.cooldown > 0.0 {
            return false;
        }
        *self = Self { left: time, cooldown, dir };
        true
    }

    /// One fixed step; true while the burst lasts.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.cooldown = (self.cooldown - dt).max(0.0);
        let on = self.left > 0.0;
        self.left = (self.left - dt).max(0.0);
        on
    }
}

/// The starter's state.
pub struct Topdown {
    actions: Actions,
    tune: Tune,
    pub walker: Walker,
    pub dash: Dash,
    /// Where it aims, on the ground (x, z); none: it faces where it goes.
    pub aim: Option<[f32; 2]>,
    mouse: [f32; 2],
    cam: TopDown,
    /// Dashes made.
    pub dashes: u32,
}

/// The touch layout: a move stick on the left, an aim stick on the right,
/// Dash, and the pause button; all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .stick(Stick::two_axis("aim", "aim_x", "aim_y").dynamic(TouchZone::RIGHT_HALF).at(Anchor::BottomRight, 8.0, 16.0).label("Aim"))
        .button(Button::hold("dash", "dash", "Dash").primary().at(Anchor::BottomRight, 4.0, 40.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.topdown.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Topdown, PluginError> {
    let actions = Actions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Move left and right.")?,
        move_y: action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Move up and down the picture.")?,
        aim_x: action(kit, ActionDef::axis("aim_x", &["keys:ArrowLeft/ArrowRight", "pad:axis:2"]), "Aim left and right (the mouse pointer aims too).")?,
        aim_y: action(kit, ActionDef::axis("aim_y", &["keys:ArrowUp/ArrowDown", "pad:axis:3"]), "Aim up and down the picture.")?,
        dash: action(kit, ActionDef::button("dash", &["key:Space", "pad:button:0"]), "Dash: a short burst, then a cooldown.")?,
    };
    kit.touch_controls(touch_layout())?;
    let p = |n: &str| format!("{prefix}.topdown.{n}");
    let tune = Tune {
        walk: kit.param_f32(ParamDef::f32(&p("speed"), 5.0).range(0.5, 15.0).unit("m/s").describe("Its speed"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), 40.0).range(2.0, 200.0).unit("m/s2").describe("How fast it reaches its speed and stops"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), 16.0).range(1.0, 60.0).unit("rad/s").describe("How fast it turns to face the aim"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), 70.0).range(5.0, 300.0).unit("kg").describe("Its weight against the boxes it pushes"))?,
        dash_speed: kit.param_f32(ParamDef::f32(&p("dash_speed"), 14.0).range(2.0, 40.0).unit("m/s").describe("Its speed during a dash"))?,
        dash_time: kit.param_f32(ParamDef::f32(&p("dash_time"), 0.18).range(0.05, 1.0).unit("s").describe("How long a dash lasts"))?,
        dash_cooldown: kit.param_f32(ParamDef::f32(&p("dash_cooldown"), 0.8).range(0.0, 5.0).unit("s").describe("The wait from one dash to the next"))?,
        cam: top_down_tune(kit, &format!("{prefix}.topdown"))?,
    };
    Ok(Topdown { actions, tune, walker: Walker::at(START, 0.0), dash: Dash::default(), aim: None, mouse: [0.0; 2], cam: TopDown::at(START), dashes: 0 })
}

/// One run of the script: the move stick, the aim stick and the dash button.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    aim: [f32; 2],
    dash: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, aim: [0.0; 2], dash: false };
const UP: Auto = Auto { y: -1.0, ..REST };
/// Up and to the right of the picture, at the tall box; aimed the same way.
const AT_BOX: Auto = Auto { x: 0.6, y: -0.8, aim: [0.6, -0.8], dash: false };

/// The automatic run: up the picture past the low box, a turn towards the
/// tall box and a dash into it (it tips), then back down to the left with
/// the aim held up the picture (it walks one way and faces another).
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (70, UP),
    (24, AT_BOX),
    (1, Auto { dash: true, ..AT_BOX }),
    (30, AT_BOX),
    (30, REST),
    (80, Auto { x: -0.7, y: 0.7, aim: [0.0, -1.0], dash: false }),
    (30, REST),
];

impl Mechanic for Topdown {
    fn id(&self) -> &'static str {
        "topdown"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.dash = Dash::default();
        self.aim = None;
        self.cam.focus = START;
        self.dashes = 0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (foot, dash_speed, dash_time, dash_cooldown, lag) = {
            let r = s.world.res::<ParamRegistry>();
            let t = &self.tune;
            let (view, lag) = t.cam.values(&r);
            self.cam.view = view;
            let walk = r.f32(t.walk);
            (Foot { walk, run: walk, accel: r.f32(t.accel), turn: r.f32(t.turn), mass: r.f32(t.mass), ..Foot::default() }, r.f32(t.dash_speed), r.f32(t.dash_time), r.f32(t.dash_cooldown), lag)
        };
        let pos = self.walker.pos;
        let (a, pointer) = match s.auto {
            Some(step) => (script_at(SCRIPT, step).unwrap_or_default(), None),
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                let a = Auto { x: i.value(k.move_x).clamp(-1.0, 1.0), y: i.value(k.move_y).clamp(-1.0, 1.0), aim: [i.value(k.aim_x).clamp(-1.0, 1.0), i.value(k.aim_y).clamp(-1.0, 1.0)], dash: i.just_pressed(k.dash) };
                // The mouse aims once it moves; never on touch, where the first finger is on a stick.
                let touch = s.world.try_res::<TouchControls>().is_some_and(|t| t.active());
                let m = i.mouse_pos();
                let moved = m != self.mouse;
                self.mouse = m;
                (a, (moved && !touch).then_some(m))
            }
        };
        // The aim: the right stick while it is pushed, else the pointer's place on the ground once it moved.
        if a.aim[0] * a.aim[0] + a.aim[1] * a.aim[1] > 0.09 {
            let d = by_picture(a.aim[0], a.aim[1]);
            self.aim = Some([pos[0] + d[0] * 4.0, pos[2] + d[1] * 4.0]);
        } else if let Some(px) = pointer {
            let viewport = s.world.try_res::<RenderWorld>().map_or([0.0; 2], |rw| rw.viewport_css);
            if let Some(g) = ground_under(&self.cam.pose(), viewport, px) {
                self.aim = Some([g[0], g[2]]);
            }
        } else if s.auto.is_some() {
            self.aim = None;
        }
        let mut dir = by_picture(a.x, a.y);
        let moving = dir[0] * dir[0] + dir[1] * dir[1] > 0.01;
        if a.dash {
            let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
            let way = if moving { [dir[0] / len, dir[1] / len] } else { [sin(self.walker.yaw), cos(self.walker.yaw)] };
            if self.dash.press(way, dash_time, dash_cooldown) {
                self.dashes += 1;
            }
        }
        let mut t = foot;
        if self.dash.tick(s.dt) {
            // The burst: at once at dash speed, the way it started.
            dir = self.dash.dir;
            t.walk = dash_speed;
            t.run = dash_speed;
            t.accel = dash_speed / s.dt.max(1e-4);
        }
        let facing = self.walker.yaw;
        self.walker.step(s.zone, &FootInput { dir, run: false, jump: false, held: false, air_jumps: 0 }, &t, s.dt);
        // It faces the aim, whichever way it walks.
        if let Some(aim) = self.aim {
            let (dx, dz) = (aim[0] - self.walker.pos[0], aim[1] - self.walker.pos[2]);
            if dx * dx + dz * dz > 0.04 {
                let step = foot.turn * s.dt;
                self.walker.yaw = wrap(facing + wrap(atan2(dx, dz) - facing).clamp(-step, step));
            } else {
                self.walker.yaw = facing;
            }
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
        // A mark on the ground ahead of it: which way it faces, read from above.
        mark(d.rw, &d.paint, [w.pos[0] + sin(w.yaw) * 1.1, w.pos[1], w.pos[2] + cos(w.yaw) * 1.1], [0.3, 0.3], MARK);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("speed", self.walker.speed()), ("dashes", self.dashes as f32), ("facing", self.walker.yaw)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_is_a_short_burst_and_then_a_wait() {
        let dt = 1.0 / 60.0;
        let mut d = Dash::default();
        assert!(d.press([0.0, 1.0], 0.18, 0.8));
        assert!(!d.press([1.0, 0.0], 0.18, 0.8), "not again while it lasts");
        let mut burst = 0;
        let mut ready = None;
        for k in 0..120 {
            let on = d.tick(dt);
            // Counted until the next dash starts: the press below starts one
            // as soon as it may, and that burst is not the first one's.
            if ready.is_none() {
                burst += u32::from(on);
                if d.press([1.0, 0.0], 0.18, 0.8) {
                    ready = Some(k);
                }
            }
        }
        assert!((10..=12).contains(&burst), "0.18 s of burst: {burst} steps");
        let ready = ready.unwrap();
        assert!((46..=49).contains(&ready), "the next dash after the 0.8 s wait: step {ready}");
        assert_eq!(d.dir, [1.0, 0.0]);
    }

    #[test]
    fn the_picture_has_up_the_screen_ahead_and_the_camera_above() {
        assert_eq!(by_picture(0.0, -1.0), [0.0, 1.0]);
        assert_eq!(by_picture(1.0, 0.0), [-1.0, 0.0]);
        let p = TopDown::at([2.0, 0.0, 3.0]).pose();
        assert!(p.eye[1] > 15.0 && p.eye[2] < 3.0 && p.target == [2.0, 0.0, 3.0]);
        // The pointer's place on the ground agrees with the picture: its
        // middle is the point the camera looks at, its right is -x, up is +z.
        let g = ground_under(&p, [800.0, 600.0], [400.0, 300.0]).unwrap();
        assert!((g[0] - 2.0).abs() < 1e-3 && (g[2] - 3.0).abs() < 1e-3, "{g:?}");
        let right = ground_under(&p, [800.0, 600.0], [600.0, 300.0]).unwrap();
        let up = ground_under(&p, [800.0, 600.0], [400.0, 100.0]).unwrap();
        assert!(right[0] < 1.0 && up[2] > 4.0, "{right:?} {up:?}");
    }
}
