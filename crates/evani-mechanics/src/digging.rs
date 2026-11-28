//! Underground digging: dig down and sideways through ground made of
//! blocks. The start of a mining or tunnelling game.
//!
//! * W A S D or the left stick moves and Space jumps, as in Explore
//!   ([`crate::foot`]). E, held, digs the block ahead: the one at its feet
//!   first, then the one at its head, so two digs open a way through. C,
//!   held, digs the block it stands on. Each dig takes the dig time.
//! * The ground is a grid of 1 m blocks ([`crate::scenes::dig`]). The biped
//!   falls into dug space and walks in the tunnels it leaves; the lowest
//!   layer is bedrock and can't be dug.
//! * A box that rested on a dug-away block falls with physics.
//! * Below the top, the blocks above its head are left out of the picture (a
//!   cutaway), so the camera sees into a tunnel.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{cos, radians, sin};
use evani_render::MeshId;

use crate::camera::{FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, OrbitTune, action, look_actions, orbit_tune};
use crate::foot::{Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::{Frame, biped_on};
use crate::scenes::dig::{LAYERS, TOP, centre, column};
use crate::telemetry::Player;
use crate::zone::{MARK, Scene, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: on the field's top at its rim, the tall box ahead
/// to its left.
pub const START: V3 = [3.5, TOP, -1.5];
const LOOK_AT: f32 = 1.3;
/// How steeply the camera looks down at the start (degrees): into a pit.
const CAM_PITCH: f32 = 60.0;

/// One block of the field: column, row, layer.
pub type Cell = (usize, usize, usize);

/// The layer the biped's feet are in.
pub fn feet_layer(y: f32) -> usize {
    (y + 0.25).max(0.0) as usize
}

/// The block a dig would take from where the biped stands, facing `yaw`:
/// `down` the one it stands on, else the one ahead at its feet, or failing
/// that at its head. None when there is nothing to dig there (air, bedrock,
/// the field's edge).
pub fn target(zone: &Zone, pos: V3, yaw: f32, down: bool) -> Option<Cell> {
    let (ix, iz) = column(pos)?;
    let lf = feet_layer(pos[1]);
    if down {
        return (lf >= 2 && zone.dig.solid(ix, iz, lf - 1)).then_some((ix, iz, lf - 1));
    }
    // Ahead: the neighbour its heading points at most.
    let (s, c) = (sin(yaw), cos(yaw));
    let (dx, dz) = if s.abs() > c.abs() { (if s > 0.0 { 1 } else { -1 }, 0) } else { (0, if c > 0.0 { 1 } else { -1 }) };
    let (ax, az) = (ix as i32 + dx, iz as i32 + dz);
    if ax < 0 || az < 0 {
        return None;
    }
    let (ax, az) = (ax as usize, az as usize);
    [lf, lf + 1].into_iter().find(|l| *l >= 1 && *l < LAYERS && zone.dig.solid(ax, az, *l)).map(|l| (ax, az, l))
}

/// The starter's state.
pub struct Digging {
    actions: FootActions,
    dig: ActionId,
    dig_down: ActionId,
    look: LookActions,
    foot: FootTune,
    orbit: OrbitTune,
    dig_time: F32Param,
    cutaway: F32Param,
    pub walker: Walker,
    pub cam: Orbit,
    /// The block being dug, and for how long (s).
    pub digging: Option<(Cell, f32)>,
    /// The dig time as last read (the mark on the block grows against it).
    time: f32,
    fov: f32,
}

/// The touch layout: Explore's, with Dig and Down buttons.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("dig", "dig", "Dig").primary().at(Anchor::BottomRight, 20.0, 6.0))
        .button(Button::hold("dig_down", "dig_down", "Down").at(Anchor::BottomRight, 20.0, 28.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 4.0, 26.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.digging.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Digging, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let dig = action(kit, ActionDef::button("dig", &["key:KeyE", "pad:button:2"]), "Hold to dig the block ahead.")?;
    let dig_down = action(kit, ActionDef::button("dig_down", &["key:KeyC", "pad:button:1"]), "Hold to dig the block underfoot.")?;
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.digging");
    Ok(Digging {
        actions,
        dig,
        dig_down,
        look,
        foot: foot_tune(kit, &p, Foot::default())?,
        orbit: orbit_tune(kit, &p)?,
        dig_time: kit.param_f32(ParamDef::f32(&format!("{p}.dig_time"), 0.35).range(0.05, 5.0).unit("s").describe("How long a block takes to dig"))?,
        cutaway: kit.param_f32(ParamDef::f32(&format!("{p}.cutaway"), 1.0).range(0.0, 1.0).step(1.0).describe("1 leaves the blocks above its head out of the picture while it is below the top, so the camera sees into a tunnel; 0 draws them all"))?,
        walker: Walker::at(START, 0.0),
        cam: start_cam(),
        digging: None,
        time: 0.35,
        fov: FOV_Y,
    })
}

fn focus(feet: V3) -> V3 {
    [feet[0], feet[1] + LOOK_AT, feet[2]]
}

fn start_cam() -> Orbit {
    let mut cam = Orbit::behind(focus(START), 0.0);
    cam.pitch = radians(CAM_PITCH);
    cam
}

/// One run of the script: the stick, and the two dig buttons.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    dig: bool,
    down: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, dig: false, down: false };
const AHEAD: Auto = Auto { y: -1.0, ..REST };
const DIG: Auto = Auto { dig: true, ..REST };
const DOWN: Auto = Auto { down: true, ..REST };

/// The automatic run: dig the block underfoot and drop into the pit, dig the
/// block ahead (the tall box that stood on it falls over the rim), walk into
/// its place, dig down to the bedrock (which can't be dug), then dig a
/// two-block way ahead under the top layer and walk into the tunnel.
const SCRIPT: &[(u32, Auto)] = &[(20, REST), (45, DOWN), (30, DIG), (70, REST), (40, AHEAD), (45, DOWN), (45, DOWN), (30, DOWN), (30, DIG), (30, DIG), (45, AHEAD), (30, REST)];

impl Mechanic for Digging {
    fn id(&self) -> &'static str {
        "digging"
    }

    fn scene(&self) -> Scene {
        Scene::Dig
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.cam = start_cam();
        self.digging = None;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, time, cutaway) = {
            let r = s.world.res::<ParamRegistry>();
            (self.foot.values(&r), r.f32(self.dig_time), r.f32(self.cutaway) > 0.5)
        };
        self.time = time;
        let (stick, run, jump, held, dig, down) = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                ([a.x, a.y], false, false, false, a.dig, a.down)
            }
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                ([i.value(a.move_x).clamp(-1.0, 1.0), i.value(a.move_y).clamp(-1.0, 1.0)], i.down(a.run), i.just_pressed(a.jump), i.down(a.jump), i.down(self.dig), i.down(self.dig_down))
            }
        };
        self.walker.step(s.zone, &FootInput { dir: self.cam.steer(stick[0], stick[1]), run, jump, held, air_jumps: 0 }, &t, s.dt);
        // Digging: standing, a button held on the same block for the dig time.
        let w = &self.walker;
        let aim = if w.grounded && (dig || down) { target(s.zone, w.pos, w.yaw, down && !dig) } else { None };
        self.digging = match (aim, self.digging) {
            (Some(cell), Some((was, spent))) if cell == was => Some((cell, spent + s.dt)),
            (Some(cell), _) => Some((cell, s.dt)),
            (None, _) => None,
        };
        if let Some(((ix, iz, l), spent)) = self.digging
            && spent >= time
        {
            let zone = &mut *s.zone;
            zone.dig.dig(&mut zone.bodies, ix, iz, l);
            self.digging = None;
        }
        // The cutaway: below the top, nothing above its head is drawn.
        s.zone.dig.cut = if cutaway && column(self.walker.pos).is_some() { feet_layer(self.walker.pos[1]) as f32 + 2.0 } else { f32::MAX };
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
        biped_on(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded, d.zone.floor_under([w.pos[0], w.pos[1] + 0.3, w.pos[2]]));
        // The block being dug: a dark mark on the face towards the biped (or
        // on its top), growing as the dig goes on.
        if let Some(((ix, iz, l), spent)) = self.digging {
            let c = centre(ix, iz, l);
            let share = (spent / self.time.max(0.01)).clamp(0.0, 1.0);
            let size = 0.2 + 0.7 * share;
            let (at, scale) = if column(w.pos) == Some((ix, iz)) {
                ([c[0], c[1] + 0.5, c[2]], [size, 0.04, size])
            } else if (w.pos[0] - c[0]).abs() > (w.pos[2] - c[2]).abs() {
                ([c[0] + 0.5 * (w.pos[0] - c[0]).signum(), c[1], c[2]], [0.04, size, size])
            } else {
                ([c[0], c[1], c[2] + 0.5 * (w.pos[2] - c[2]).signum()], [size, size, 0.04])
            };
            Frame::facing(at, 0.0).part(d.rw, &d.paint, MeshId::CUBE, [0.0; 3], [0.0, 0.0, 0.0, 1.0], scale, MARK);
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![("speed", self.walker.speed()), ("height", self.walker.pos[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::dig::TALL;

    const DT: f32 = 1.0 / 60.0;

    fn stand(z: &mut Zone, w: &mut Walker, seconds: f32) {
        let t = Foot::default();
        for _ in 0..(seconds * 60.0) as u32 {
            w.step(z, &FootInput::default(), &t, DT);
            z.step(DT);
        }
    }

    #[test]
    fn the_field_rests_as_built_and_the_biped_walks_its_top_without_tripping_on_the_seams() {
        let mut z = Zone::new(Scene::Dig);
        for _ in 0..480 {
            z.step(DT);
        }
        assert_eq!((z.knocked(), z.moved()), (0, 0), "nothing falls or creeps on its own");
        // Across the top, over seven seams, at a slant.
        let mut w = Walker::at([-3.5, TOP, 3.4], 0.0);
        let t = Foot::default();
        let mut air = 0;
        for _ in 0..100 {
            w.step(&mut z, &FootInput { dir: [1.0, -0.1], ..Default::default() }, &t, DT);
            air += u32::from(!w.grounded);
        }
        assert!(air == 0 && (w.pos[1] - TOP).abs() < 1e-3 && w.pos[0] > 2.5 && (w.speed() - 4.0).abs() < 0.05, "{air} steps in the air, {w:?}");
    }

    #[test]
    fn digging_takes_the_block_ahead_or_below_and_never_the_bedrock() {
        let mut z = Zone::new(Scene::Dig);
        let col = column(START).unwrap();
        // On the top there is nothing ahead at its feet or head; below is the top block.
        assert_eq!(target(&z, START, 0.0, false), None);
        assert_eq!(target(&z, START, 0.0, true), Some((col.0, col.1, LAYERS - 1)));
        assert!(z.dig.dig(&mut z.bodies, col.0, col.1, LAYERS - 1) && !z.dig.dig(&mut z.bodies, col.0, col.1, LAYERS - 1));
        // It falls into the dug space.
        let mut w = Walker::at(START, 0.0);
        stand(&mut z, &mut w, 1.0);
        assert!(w.grounded && (w.pos[1] - (TOP - 1.0)).abs() < 1e-3, "{w:?}");
        // In the pit, the block ahead (+z) is at its feet; facing +x there is none (the rim).
        assert_eq!(target(&z, w.pos, 0.0, false), Some((col.0, col.1 + 1, LAYERS - 1)));
        assert_eq!(target(&z, w.pos, core::f32::consts::FRAC_PI_2, false), None);
        // Down to the bedrock: it can't be dug.
        for l in (1..LAYERS - 1).rev() {
            assert!(z.dig.dig(&mut z.bodies, col.0, col.1, l));
        }
        stand(&mut z, &mut w, 1.5);
        assert!((w.pos[1] - 1.0).abs() < 1e-3 && target(&z, w.pos, 0.0, true).is_none() && !z.dig.dig(&mut z.bodies, col.0, col.1, 0), "{w:?}");
        // Ahead there: its feet first, then its head.
        assert_eq!(target(&z, w.pos, 0.0, false), Some((col.0, col.1 + 1, 1)));
        z.dig.dig(&mut z.bodies, col.0, col.1 + 1, 1);
        assert_eq!(target(&z, w.pos, 0.0, false), Some((col.0, col.1 + 1, 2)));
    }

    #[test]
    fn a_box_on_a_dug_away_block_falls() {
        let mut z = Zone::new(Scene::Dig);
        let tall = z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.pos == TALL).unwrap();
        for _ in 0..120 {
            z.step(DT);
        }
        let (ix, iz) = column(TALL).unwrap();
        assert!(z.dig.dig(&mut z.bodies, ix, iz, LAYERS - 1));
        for _ in 0..300 {
            z.step(DT);
        }
        let b = z.bodies.bodies[tall];
        assert!(b.pos[1] < TALL[1] - 0.5, "it fell: {:?}", b.pos);
        assert_eq!(z.knocked(), 1, "and over: up {:?}", b.up());
    }
}
