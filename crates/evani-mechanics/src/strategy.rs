//! Tower view: look down from above, select units and send them somewhere.
//! The start of a strategy game.
//!
//! * W A S D or the left stick pan the camera; the mouse wheel, the = and -
//!   keys or the + and - buttons zoom. The camera stays inside the zone.
//! * A click or a tap on a unit selects it; Q (or the All button) selects
//!   every unit. They all start selected.
//! * A right click on the ground sends the selected units there; on touch a
//!   tap on the ground does. E or Space (or the Send button) sends them to
//!   the middle of the view, so keys, pads and touch can order with no
//!   pointer.
//! * Units walk to where they are sent, side by side, going round the fixed
//!   blocks in the way (blocks that stand together are one obstacle, and the
//!   way round it is by its corners); they push the free boxes they walk
//!   into, and a tall one tips.
//!
//! Each unit is a [`crate::foot::Walker`]; this file adds the camera, the
//! selection, the orders, the steering and the script of the automatic run.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input, PointerKind};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchControls, TouchLayout};
use evani_physics::bodies::V3;
use evani_render::RenderWorld;

use crate::camera::{FOV_Y, action, ground_under};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::{biped, rotate};
use crate::telemetry::Player;
use crate::zone::{FREE, MARK, Zone, mark};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the three units start; the first is the lead (the run's numbers
/// follow it).
pub const STARTS: [V3; 3] = [[0.0, 0.0, -10.0], [-2.0, 0.0, -11.0], [2.0, 0.0, -11.0]];
/// Where each selected unit goes, from the place ordered: side by side.
const RANKS: [[f32; 2]; 3] = [[0.0, 0.0], [-1.4, -0.8], [1.4, -0.8]];
/// The room a unit leaves round a fixed block (m).
const ROOM: f32 = 0.6;
/// How far outside an obstacle's corner a unit aims (m), and how far inside
/// its edge a way must go to count as across it (m): a way along its side or
/// past its corner is clear.
const OUT: f32 = 0.1;
const EDGE: f32 = 0.02;
/// A unit this slow for this long gives its order up (m/s, s).
const STUCK: (f32, f32) = (0.3, 1.5);

/// The tower view's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub pan_x: ActionId,
    pub pan_y: ActionId,
    pub zoom: ActionId,
    pub order: ActionId,
    pub send: ActionId,
    pub all: ActionId,
}

/// The values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    speed: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    pan: F32Param,
    zoom: F32Param,
    zoom_min: F32Param,
    zoom_max: F32Param,
    pick: F32Param,
    arrive: F32Param,
    fov: F32Param,
}

/// One unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unit {
    pub walker: Walker,
    pub selected: bool,
    /// Where it was sent (x, z); none: it stands.
    pub goal: Option<[f32; 2]>,
    slow: f32,
}

/// An obstacle on the ground plan: its least and its most (x, z).
pub type Plan = ([f32; 2], [f32; 2]);

/// What stands in the way of a unit whose feet are at height `feet`: the
/// ground plan of every fixed block that is more than a step high there,
/// grown by [`ROOM`]. Plans that touch are joined into one (the rectangle
/// round them): the three steps stand side by side and are one wall. Taken
/// one by one, the way round the middle step led into its neighbour and back,
/// and a unit wedged between the two answers.
pub fn obstacles(zone: &Zone, feet: f32) -> Vec<Plan> {
    let mut plans: Vec<Plan> = Vec::new();
    for b in zone.bodies.bodies.iter().filter(|b| b.is_fixed() && b.pos[1] + b.half[1] > feet + 0.3) {
        // How far the block reaches along x and z, whichever way it is turned.
        let axes = [rotate(b.rot, [1.0, 0.0, 0.0]), rotate(b.rot, [0.0, 1.0, 0.0]), rotate(b.rot, [0.0, 0.0, 1.0])];
        let reach = |k: usize| axes.iter().zip(b.half).map(|(a, h)| (a[k] * h).abs()).sum::<f32>() + ROOM;
        let (rx, rz) = (reach(0), reach(2));
        let mut plan: Plan = ([b.pos[0] - rx, b.pos[2] - rz], [b.pos[0] + rx, b.pos[2] + rz]);
        // Join it with each plan it touches (nearer than a corner's aim on
        // each side), and the joined one with the rest again.
        let mut k = 0;
        while k < plans.len() {
            let o = plans[k];
            if (0..2).all(|a| plan.0[a] - 2.0 * OUT < o.1[a] && o.0[a] - 2.0 * OUT < plan.1[a]) {
                plan = ([plan.0[0].min(o.0[0]), plan.0[1].min(o.0[1])], [plan.1[0].max(o.1[0]), plan.1[1].max(o.1[1])]);
                plans.swap_remove(k);
                k = 0;
            } else {
                k += 1;
            }
        }
        plans.push(plan);
    }
    plans
}

/// Whether `at` (x, z) is inside `plan`.
fn inside(at: [f32; 2], plan: &Plan) -> bool {
    (0..2).all(|k| at[k] > plan.0[k] + EDGE && at[k] < plan.1[k] - EDGE)
}

/// How far along the straight way from `a` to `b` (0 to 1) it enters `plan`;
/// none: it does not cross it.
fn crossing(a: [f32; 2], b: [f32; 2], plan: &Plan) -> Option<f32> {
    let (mut enter, mut leave) = (0.0f32, 1.0f32);
    for k in 0..2 {
        let (lo, hi) = (plan.0[k] + EDGE, plan.1[k] - EDGE);
        let d = b[k] - a[k];
        if d.abs() < 1e-6 {
            if a[k] <= lo || a[k] >= hi {
                return None;
            }
        } else {
            let (u, v) = ((lo - a[k]) / d, (hi - a[k]) / d);
            enter = enter.max(u.min(v));
            leave = leave.min(u.max(v));
            if enter >= leave {
                return None;
            }
        }
    }
    Some(enter)
}

/// The first corner of the shortest way from `from` round `plan` to `to`:
/// by its corners, each [`OUT`] clear of it, one way round or the other.
fn round(plan: &Plan, from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let (lo, hi) = ([plan.0[0] - OUT, plan.0[1] - OUT], [plan.1[0] + OUT, plan.1[1] + OUT]);
    // In order round the plan: a corner's neighbours are the one before and the one after.
    let corners = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
    let far = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let clear = |a: [f32; 2], b: [f32; 2]| crossing(a, b, plan).is_none();
    let mut best: Option<(f32, [f32; 2])> = None;
    for (k, first) in corners.iter().enumerate() {
        if !clear(from, *first) {
            continue;
        }
        // From this corner straight to the place, or on round the plan
        // corner by corner, each way round.
        for next in [1, 3] {
            let (mut at, mut len, mut i) = (*first, far(from, *first), k);
            for _ in 0..4 {
                if clear(at, to) {
                    let whole = len + far(at, to);
                    if best.is_none_or(|b| whole < b.0) {
                        best = Some((whole, *first));
                    }
                    break;
                }
                i = (i + next) % 4;
                len += far(at, corners[i]);
                at = corners[i];
            }
        }
    }
    best.map_or(to, |b| b.1)
}

/// The way for a unit at `pos` to walk towards `goal` (x, z): straight at
/// it, or at the corner that starts the shorter way round the first obstacle
/// that lies across the way ([`obstacles`]). A free box is no obstacle: it
/// is pushed.
pub fn steer_round(zone: &Zone, pos: V3, goal: [f32; 2]) -> [f32; 2] {
    let from = [pos[0], pos[2]];
    // A place inside an obstacle (on a block, or in the room round it) is
    // walked straight at: that obstacle is not gone round.
    let plans: Vec<Plan> = obstacles(zone, pos[1]).into_iter().filter(|p| !inside(goal, p)).collect();
    let mut aim = goal;
    if let Some(p) = plans.iter().find(|p| inside(from, p)) {
        // Standing in a block's room (pushed there, or sent there before):
        // straight out through the nearest side first.
        let gaps = [from[0] - p.0[0], p.1[0] - from[0], from[1] - p.0[1], p.1[1] - from[1]];
        let ways = [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]];
        let nearest = (1..4).fold(0, |m, k| if gaps[k] < gaps[m] { k } else { m });
        return ways[nearest];
    }
    // The first obstacle across the way gives a corner to walk to; the way
    // to that corner is looked at the same way (the blocks are few).
    for _ in 0..4 {
        let first = plans.iter().filter_map(|p| crossing(from, aim, p).map(|t| (t, p))).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, plan)) = first else {
            break;
        };
        aim = round(plan, from, aim);
    }
    let to = [aim[0] - from[0], aim[1] - from[1]];
    let dist = (to[0] * to[0] + to[1] * to[1]).sqrt();
    if dist < 1e-4 { [0.0; 2] } else { [to[0] / dist, to[1] / dist] }
}

/// The starter's state.
pub struct Strategy {
    actions: Actions,
    tune: Tune,
    pub units: [Unit; 3],
    /// The point of the ground the camera looks at (x, z), and its height.
    pub focus: [f32; 2],
    pub height: f32,
    fov: f32,
    /// Orders given, and orders a unit gave up because it was held up.
    pub orders: u32,
    pub gave_up: u32,
}

/// The touch layout: a pan stick on the left; Send, All and the two zoom
/// buttons on the right; the pause button. A tap on a unit selects it, a
/// tap on the ground sends the selected units there.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("pan", "pan_x", "pan_y").fixed().at(Anchor::BottomLeft, 8.0, 16.0).label("Pan"))
        .button(Button::tap("send", "send", "Send").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("all", "all", "All").at(Anchor::BottomRight, 22.0, 6.0))
        .button(Button::hold("zoom_in", "zoom", "+").value(-1.0).at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::hold("zoom_out", "zoom", "-").at(Anchor::BottomRight, 22.0, 28.0))
        .pause("pause")
}

fn units() -> [Unit; 3] {
    STARTS.map(|p| Unit { walker: Walker::at(p, 0.0), selected: true, goal: None, slow: 0.0 })
}

/// Register the starter under `prefix` (parameters `<prefix>.strategy.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Strategy, PluginError> {
    let actions = Actions {
        pan_x: action(kit, ActionDef::axis("pan_x", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Pan the camera left and right.")?,
        pan_y: action(kit, ActionDef::axis("pan_y", &["keys:KeyW/KeyS", "keys:ArrowUp/ArrowDown", "pad:axis:1"]), "Pan the camera up and down the picture.")?,
        zoom: action(kit, ActionDef::axis("zoom", &["mouse:wheel", "keys:Equal/Minus", "pad:axis:3"]), "Zoom in and out.")?,
        order: action(kit, ActionDef::button("order", &["mouse:2"]), "Send the selected units to the pointer's place on the ground.")?,
        send: action(kit, ActionDef::button("send", &["key:KeyE", "key:Space", "pad:button:0"]), "Send the selected units to the middle of the view.")?,
        all: action(kit, ActionDef::button("all", &["key:KeyQ", "pad:button:3"]), "Select every unit.")?,
    };
    kit.touch_controls(touch_layout())?;
    let p = |n: &str| format!("{prefix}.strategy.{n}");
    let tune = Tune {
        speed: kit.param_f32(ParamDef::f32(&p("unit_speed"), 4.0).range(0.5, 15.0).unit("m/s").describe("A unit's walking speed"))?,
        accel: kit.param_f32(ParamDef::f32(&p("unit_accel"), 30.0).range(2.0, 120.0).unit("m/s2").describe("How fast a unit reaches its speed and stops"))?,
        turn: kit.param_f32(ParamDef::f32(&p("unit_turn_rate"), 10.0).range(1.0, 40.0).unit("rad/s").describe("How fast a unit turns to face where it goes"))?,
        mass: kit.param_f32(ParamDef::f32(&p("unit_mass"), 70.0).range(5.0, 300.0).unit("kg").describe("A unit's weight against the boxes it pushes"))?,
        pan: kit.param_f32(ParamDef::f32(&p("pan_speed"), 0.9).range(0.1, 4.0).unit("1/s").describe("How fast the camera pans, per metre of its height"))?,
        zoom: kit.param_f32(ParamDef::f32(&p("zoom_speed"), 14.0).range(1.0, 60.0).unit("m/s").describe("How fast the keys and buttons zoom"))?,
        zoom_min: kit.param_f32(ParamDef::f32(&p("zoom_min"), 8.0).range(3.0, 30.0).unit("m").describe("The lowest the camera comes"))?,
        zoom_max: kit.param_f32(ParamDef::f32(&p("zoom_max"), 40.0).range(10.0, 80.0).unit("m").describe("The highest the camera goes"))?,
        pick: kit.param_f32(ParamDef::f32(&p("select_radius"), 1.2).range(0.3, 5.0).unit("m").describe("How near a unit a click or tap must be to select it"))?,
        arrive: kit.param_f32(ParamDef::f32(&p("arrive_radius"), 0.25).range(0.05, 2.0).unit("m").describe("How near its place a unit stops"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Strategy { actions, tune, units: units(), focus: [0.0, -6.0], height: 20.0, fov: FOV_Y, orders: 0, gave_up: 0 })
}

/// The tower camera: above the point it looks at and a little behind it
/// (-z), so up the picture is +z and the right of the picture is -x.
fn pose(focus: [f32; 2], height: f32, fov: f32) -> CameraPose {
    CameraPose { eye: [focus[0], height, focus[1] - height * 0.6], target: [focus[0], 0.0, focus[1]], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// A script step's command.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Cmd {
    #[default]
    None,
    /// Select the units whose bit is set (the lead is bit 0).
    Select(u8),
    /// Send the selected units to this place (x, z).
    Send([f32; 2]),
}

/// One run of the script: the pan stick, the zoom and a command.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    pan: [f32; 2],
    zoom: f32,
    cmd: Cmd,
}

const WAIT: Auto = Auto { pan: [0.0; 2], zoom: 0.0, cmd: Cmd::None };

/// The automatic run: all three sent up past the low box; the lead alone
/// sent on through the tall box (it tips); then all three sent across to
/// beyond the steps, which they walk round, with the camera panning after
/// them and zooming out.
const SCRIPT: &[(u32, Auto)] = &[
    (20, WAIT),
    (1, Auto { cmd: Cmd::Send([3.0, -1.0]), ..WAIT }),
    (150, Auto { pan: [0.0, -0.25], ..WAIT }),
    (1, Auto { cmd: Cmd::Select(1), ..WAIT }),
    (1, Auto { cmd: Cmd::Send([-0.9, 7.0]), ..WAIT }),
    (150, WAIT),
    (1, Auto { cmd: Cmd::Select(7), ..WAIT }),
    (1, Auto { cmd: Cmd::Send([13.0, 2.0]), ..WAIT }),
    (120, Auto { pan: [-0.3, 0.0], zoom: 0.4, ..WAIT }),
    (220, WAIT),
];

impl Strategy {
    /// Send the selected units to `place` (x, z), side by side.
    pub fn send(&mut self, place: [f32; 2]) {
        let mut rank = 0;
        for u in self.units.iter_mut().filter(|u| u.selected) {
            u.goal = Some([place[0] + RANKS[rank][0], place[1] + RANKS[rank][1]]);
            u.slow = 0.0;
            rank += 1;
        }
        self.orders += u32::from(rank > 0);
    }

    /// The unit nearest `place` (x, z) within `radius`.
    pub fn unit_at(&self, place: [f32; 2], radius: f32) -> Option<usize> {
        let far = |u: &Unit| (u.walker.pos[0] - place[0]).powi(2) + (u.walker.pos[2] - place[1]).powi(2);
        (0..self.units.len()).filter(|k| far(&self.units[*k]) <= radius * radius).min_by(|a, b| far(&self.units[*a]).total_cmp(&far(&self.units[*b])))
    }
}

impl Mechanic for Strategy {
    fn id(&self) -> &'static str {
        "strategy"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.units = units();
        self.focus = [0.0, -6.0];
        self.height = 20.0;
        self.orders = 0;
        self.gave_up = 0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (foot, pan, zoom, limits, pick, arrive) = {
            let r = s.world.res::<ParamRegistry>();
            let t = &self.tune;
            self.fov = r.f32(t.fov);
            let speed = r.f32(t.speed);
            (Foot { walk: speed, run: speed, accel: r.f32(t.accel), turn: r.f32(t.turn), mass: r.f32(t.mass), ..Foot::default() }, r.f32(t.pan), r.f32(t.zoom), [r.f32(t.zoom_min), r.f32(t.zoom_max)], r.f32(t.pick), r.f32(t.arrive))
        };
        let a = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                let view = pose(self.focus, self.height, self.fov);
                let size = s.world.try_res::<RenderWorld>().map_or([0.0; 2], |rw| rw.viewport_css);
                // A click or tap that is not on a touch control: on a unit it
                // selects it; on the ground, on touch, it sends.
                let on_control = s.world.try_res::<TouchControls>().is_some_and(|t| (0..t.layout().controls.len()).any(|c| t.is_held(c)));
                let pointer = i.primary_pointer();
                let mut cmd = Cmd::None;
                if pointer.pressed
                    && !on_control
                    && let Some(g) = ground_under(&view, size, pointer.press_pos)
                {
                    match self.unit_at([g[0], g[2]], pick) {
                        Some(u) => cmd = Cmd::Select(1 << u),
                        None if pointer.kind == PointerKind::Touch => cmd = Cmd::Send([g[0], g[2]]),
                        None => {}
                    }
                }
                if i.just_pressed(k.order)
                    && let Some(g) = ground_under(&view, size, i.mouse_pos())
                {
                    cmd = Cmd::Send([g[0], g[2]]);
                }
                if i.just_pressed(k.send) {
                    cmd = Cmd::Send(self.focus);
                }
                if i.just_pressed(k.all) {
                    cmd = Cmd::Select(7);
                }
                Auto { pan: [i.value(k.pan_x).clamp(-1.0, 1.0), i.value(k.pan_y).clamp(-1.0, 1.0)], zoom: i.value(k.zoom), cmd }
            }
        };
        // The camera: zoom (a wheel notch is a tenth; keys and buttons at
        // their rate), pan by the picture, kept inside the zone.
        self.height = if a.zoom.abs() > 1.5 { self.height * if a.zoom > 0.0 { 1.1 } else { 1.0 / 1.1 } } else { self.height + a.zoom * zoom * s.dt };
        self.height = self.height.clamp(limits[0].min(limits[1]), limits[1].max(limits[0]));
        let edge = s.zone.half - 4.0;
        self.focus[0] = (self.focus[0] - a.pan[0] * pan * self.height * s.dt).clamp(-edge, edge);
        self.focus[1] = (self.focus[1] - a.pan[1] * pan * self.height * s.dt).clamp(-edge, edge);
        match a.cmd {
            Cmd::None => {}
            Cmd::Select(mask) => self.units.iter_mut().enumerate().for_each(|(k, u)| u.selected = mask & (1 << k) != 0),
            Cmd::Send(place) => self.send(place),
        }
        for u in &mut self.units {
            let dir = match u.goal {
                Some(g) if (g[0] - u.walker.pos[0]).powi(2) + (g[1] - u.walker.pos[2]).powi(2) > arrive * arrive => steer_round(s.zone, u.walker.pos, g),
                _ => {
                    u.goal = None;
                    [0.0; 2]
                }
            };
            u.walker.step(s.zone, &FootInput { dir, run: false, jump: false, held: false, air_jumps: 0 }, &foot, s.dt);
            // Held up for too long (the place is inside a block): it gives the order up.
            u.slow = if u.goal.is_some() && u.walker.speed() < STUCK.0 { u.slow + s.dt } else { 0.0 };
            if u.slow > STUCK.1 {
                u.goal = None;
                self.gave_up += 1;
            }
        }
    }

    fn player(&self) -> Player {
        let lead = &self.units[0].walker;
        Player { pos: lead.pos, on_box: lead.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = pose(self.focus, self.height, self.fov);
        for u in &self.units {
            let w = &u.walker;
            // A light square under a selected unit, a dark one where it is going.
            if u.selected {
                mark(d.rw, &d.paint, [w.pos[0], w.pos[1] + 0.02, w.pos[2]], [1.3, 1.3], FREE);
            }
            if let Some(g) = u.goal {
                mark(d.rw, &d.paint, [g[0], 0.02, g[1]], [0.4, 0.4], MARK);
            }
            biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let walking = self.units.iter().filter(|u| u.goal.is_some()).count();
        let selected = self.units.iter().filter(|u| u.selected).count();
        vec![("orders", self.orders as f32), ("selected", selected as f32), ("walking", walking as f32), ("gave_up", self.gave_up as f32), ("cam_height", self.height), ("cam_x", self.focus[0]), ("cam_z", self.focus[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    #[test]
    fn a_unit_goes_straight_when_the_way_is_clear_and_round_a_fixed_block_when_not() {
        let z = Zone::new(Scene::Shared);
        // Open ground: straight at the goal.
        let d = steer_round(&z, [20.0, 0.0, -20.0], [20.0, -10.0]);
        assert!(d[0].abs() < 1e-6 && (d[1] - 1.0).abs() < 1e-6, "{d:?}");
        // The steps (x 7.5 to 10.5, z -2.5 to 6.5) lie across the way from x 4 to x 14 at z 2: it bears off to one side.
        let d = steer_round(&z, [4.0, 0.0, 2.0], [14.0, 2.0]);
        assert!(d[0] > 0.3 && d[1].abs() > 0.3, "{d:?}");
        // A free box in the way is not gone round: it is pushed.
        let d = steer_round(&z, [0.0, 0.0, -6.0], [0.0, 6.0]);
        assert!(d[0].abs() < 1e-6 && d[1] > 0.99, "{d:?}");
        // Walked step by step, it gets round the steps to the far side.
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([4.0, 0.0, 2.0], 0.0);
        let foot = Foot::default();
        for _ in 0..420 {
            let dir = steer_round(&z, w.pos, [14.0, 2.0]);
            w.step(&mut z, &FootInput { dir, ..Default::default() }, &foot, 1.0 / 60.0);
        }
        assert!((w.pos[0] - 14.0).abs() < 0.6 && (w.pos[2] - 2.0).abs() < 0.6 && w.pos[1] < 0.05, "{w:?}");
    }

    #[test]
    fn blocks_that_stand_together_are_one_obstacle_and_the_way_round_is_by_its_nearer_end() {
        let z = Zone::new(Scene::Shared);
        // The shared zone's fixed blocks are two obstacles: the ramp with its
        // platform, and the three steps (x 7.5 to 10.5, z -2.5 to 6.5), each
        // with the room round it.
        let mut plans = obstacles(&z, 0.0);
        plans.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        assert_eq!(plans.len(), 2, "{plans:?}");
        let is = |p: &Plan, lo: [f32; 2], hi: [f32; 2]| (0..2).all(|k| (p.0[k] - lo[k]).abs() < 0.01 && (p.1[k] - hi[k]).abs() < 0.01);
        assert!(is(&plans[0], [-12.6, 5.4], [-7.4, 18.6]), "the ramp and its platform: {:?}", plans[0]);
        assert!(is(&plans[1], [6.9, -3.1], [11.1, 7.1]), "the three steps: {:?}", plans[1]);
        // Across the steps it goes round the end that gives the shorter way.
        let d = steer_round(&z, [4.0, 0.0, 4.0], [14.0, 4.0]);
        assert!(d[0] > 0.3 && d[1] > 0.3, "round their far end: {d:?}");
        let d = steer_round(&z, [4.0, 0.0, 0.0], [14.0, 0.0]);
        assert!(d[0] > 0.3 && d[1] < -0.3, "round their near end: {d:?}");
        // Past their end the way is clear again: straight at the place.
        let d = steer_round(&z, [11.3, 0.0, -3.3], [14.0, 2.0]);
        assert!((d[0] - 2.7 / (2.7f32 * 2.7 + 5.3 * 5.3).sqrt()).abs() < 1e-5 && d[1] > 0.8, "{d:?}");
        // A place on a block is walked straight at (the block stops the unit, which then gives the order up).
        let d = steer_round(&z, [4.0, 0.0, 2.0], [9.0, 2.0]);
        assert!((d[0] - 1.0).abs() < 1e-6 && d[1].abs() < 1e-6, "{d:?}");
        // Where a unit used to wedge, against the steps' side between the
        // first and the second: it steps straight out of their room, then
        // goes round and gets there.
        assert_eq!(steer_round(&z, [7.15, 0.0, 1.6], [14.0, 2.0]), [-1.0, 0.0]);
        let mut z = Zone::new(Scene::Shared);
        let mut w = Walker::at([7.15, 0.0, 1.6], 0.0);
        let foot = Foot::default();
        let mut slow = 0;
        for _ in 0..420 {
            let dir = steer_round(&z, w.pos, [14.0, 2.0]);
            w.step(&mut z, &FootInput { dir, ..Default::default() }, &foot, 1.0 / 60.0);
            slow += u32::from(w.speed() < 1.0 && (w.pos[0] - 14.0).abs() > 0.6);
        }
        assert!((w.pos[0] - 14.0).abs() < 0.6 && (w.pos[2] - 2.0).abs() < 0.6 && slow < 12, "there, and never held up on the way ({slow} slow steps): {w:?}");
    }
}
