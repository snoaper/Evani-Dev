//! Building: place, turn and remove grey building pieces on a snap grid,
//! with a see-through preview. The start of a building, base-building or
//! creator game.
//!
//! * Four pieces, each a grey block in one cell of a grid of `grid_size`
//!   (1 m) cells ([`Kind`]): a **floor** (a slab 0.1 m thick at the bottom of
//!   its cell), a **wall** (on one edge of its cell), a **ramp** (rising one
//!   level across its cell: 45 degrees) and a **pillar** (up the middle of
//!   its cell). 1 2 3 4 (or the Floor, Wall, Ramp and Pillar buttons) pick
//!   one; R (or Turn) turns it a quarter turn. A piece faces the way the
//!   camera looks, plus its turns: a ramp rises away from the camera, a wall
//!   stands on the cell's far edge.
//! * The camera is Explore's orbit camera ([`crate::camera::Orbit`] with
//!   [`crate::camera::Cam`]), looking over the biped's right shoulder
//!   (`cam_shoulder`); the point it aims at, the middle of the picture, is
//!   where the preview goes, at most `reach` from the biped ([`aim`]). The
//!   preview snaps to the grid cell there and to the edges of the pieces
//!   already placed ([`target`]): aimed at a floor, a floor goes on past its
//!   nearest edge; aimed at a ramp's upper half, the next piece goes on past
//!   its top (a stair); aimed at a side, the next piece goes beside it.
//! * The preview is see-through: its edges and a few slats, `preview_opacity`
//!   of it filled; light grey where the piece can go, dark where it cannot.
//! * Support ([`Build`]): a piece goes only where it touches the ground or a
//!   placed piece that is held up, at most `support_depth` pieces from one
//!   on the ground, and never inside a block, a box or the biped ([`Fit`]).
//! * Right click (or Remove) takes away the piece aimed at, and with it every
//!   piece that is no longer held up; a free box that rested on one wakes and
//!   falls with physics. Held, Place and Remove repeat every `place_interval`.
//! * The biped walks and stands on what it built: up and down the ramps, onto
//!   a floor (a step), on a floor on pillars.
//! * The start: the shared zone's low wide box sits on a deck two levels up
//!   (three floors in a row, the first on two stacked pillars), the
//!   starter's own start build, placed under the same rules, so there is a
//!   built floor under a free box to take away.
//! * Not in it: resources, costs, build timers or saving the build.

use std::collections::{BTreeMap, VecDeque};

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::pointer_lock;
use evani_core::touch::{Anchor, Button, ControlSize, LookPad, Stick, TouchControls, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, Quat, V3};
use evani_physics::collide::trig::radians;
use evani_render::math::quat_mul;
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::camera::{Cam, CamTune, FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, OrbitTune, action, axes, cam_tune, look_actions, orbit_tune};
use crate::foot::{CHEST_R, CHEST_Y, FEET_R, Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::biped_on;
use crate::telemetry::Player;
use crate::zone::{MARK, PIECE_TAG, Paint, Zone, ramp_turn};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// A floor's thickness (m): a step the biped walks up without a jump.
pub const FLOOR_T: f32 = 0.1;
/// A wall's thickness (m).
pub const WALL_T: f32 = 0.12;
/// A pillar's width, as a share of the grid.
pub const PILLAR_W: f32 = 0.3;
/// The most pieces at once and the highest layer: a bound on the work a step
/// does, not a cost.
pub const MAX_PIECES: usize = 400;
pub const MAX_LAYERS: i32 = 12;
/// How much a piece is shrunk when it is held against the zone's blocks,
/// its free boxes and the biped (m): touching them is fine, overlapping not.
const CLEAR: f32 = 0.02;
/// Where the biped starts: on open ground in front of the deck, facing it.
pub const START: V3 = [-2.9, 0.0, -4.2];
/// The shared zone's low wide box (half sizes), the one the deck holds up.
pub const LOW_BOX: V3 = [1.0, 0.3, 1.0];
/// The camera's tilt at the start (degrees).
const CAM_PITCH: f32 = 20.0;
/// How far below level the camera may tilt by default (degrees): further
/// than Explore's, to aim up at the underside of a floor.
const PITCH_MIN: f32 = -30.0;
/// The preview's greys: where it can go, and where it cannot.
pub const LIGHT: f32 = 0.88;
pub const DARK: f32 = 0.12;
/// The preview's edge bars (m).
const FRAME: f32 = 0.03;

/// The start build: two pillars stacked in one cell and three floors in a
/// row on top of them (the second and third held up through the first).
/// The low wide box lies across the floors.
pub const DECK: [(Kind, [i32; 3]); 5] = [(Kind::Pillar, [-1, 0, -1]), (Kind::Pillar, [-1, 1, -1]), (Kind::Floor, [-1, 2, -1]), (Kind::Floor, [0, 2, -1]), (Kind::Floor, [1, 2, -1])];

/// A piece kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Floor,
    Wall,
    Ramp,
    Pillar,
}

impl Kind {
    /// In the order of the keys 1 2 3 4.
    pub const ALL: [Kind; 4] = [Kind::Floor, Kind::Wall, Kind::Ramp, Kind::Pillar];

    fn index(self) -> u32 {
        match self {
            Kind::Floor => 0,
            Kind::Wall => 1,
            Kind::Ramp => 2,
            Kind::Pillar => 3,
        }
    }
}

/// The way quarter turn `t` faces on the ground, (x, z): 0 +z, 1 +x, 2 -z,
/// 3 -x (headings in quarter turns, as the camera counts them).
pub fn dir(t: u8) -> (i32, i32) {
    match t % 4 {
        0 => (0, 1),
        1 => (1, 0),
        2 => (0, -1),
        _ => (-1, 0),
    }
}

/// The quarter turn nearest heading `yaw` (radians).
pub fn quadrant(yaw: f32) -> u8 {
    ((yaw * core::f32::consts::FRAC_2_PI).round() as i32).rem_euclid(4) as u8
}

/// The turn about the vertical by quarter turn `t`, exact.
fn yaw_turn(t: u8) -> Quat {
    let s = core::f32::consts::FRAC_1_SQRT_2;
    match t % 4 {
        0 => [0.0, 0.0, 0.0, 1.0],
        1 => [0.0, s, 0.0, s],
        2 => [0.0, 1.0, 0.0, 0.0],
        _ => [0.0, s, 0.0, -s],
    }
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(v: V3) -> V3 {
    let l = dot(v, v).sqrt();
    if l > 1e-6 { mul(v, 1.0 / l) } else { [0.0; 3] }
}
fn sign(v: f32) -> i32 {
    if v < 0.0 { -1 } else { 1 }
}

/// One piece: its kind, its cell and its quarter turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    /// Its cell: column along x, layer (0 on the ground), column along z.
    pub cell: [i32; 3],
    /// Quarter turns ([`dir`]): the edge a wall stands on, the way a ramp
    /// rises (a floor and a pillar look the same every way).
    pub turn: u8,
}

/// Where a piece is in the world: an oriented box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub pos: V3,
    pub rot: Quat,
    pub half: V3,
}

impl Piece {
    pub fn new(kind: Kind, cell: [i32; 3], turn: u8) -> Self {
        Self { kind, cell, turn: turn % 4 }
    }

    /// The place it takes: two pieces with the same slot can't both be.
    /// A floor has the bottom of its cell; a ramp or a pillar its middle; a
    /// wall the edge it stands on (shared with the cell beyond it).
    pub fn slot(&self) -> (u8, [i32; 3]) {
        let [i, k, j] = self.cell;
        match self.kind {
            Kind::Floor => (0, self.cell),
            Kind::Ramp | Kind::Pillar => (1, self.cell),
            Kind::Wall => match dir(self.turn) {
                (0, dz) => (2, [i, k, j + dz.max(0)]),
                (dx, _) => (3, [i + dx.max(0), k, j]),
            },
        }
    }

    /// Where it joins other pieces, in half cells (x, height, z; a level is
    /// two). Pieces that share a joint touch and hold each other up; a joint
    /// at height 0 is on the ground. A floor joins at its middle and the
    /// middles of its four edges; a pillar at its foot and its top; a wall
    /// along its foot and its top, at the middle of its face and at its two
    /// ends; a ramp at its foot, its top and the middles of its two sides.
    pub fn joints(&self) -> Vec<[i32; 3]> {
        let [i, k, j] = self.cell;
        let (x, y, z) = (2 * i + 1, 2 * k, 2 * j + 1);
        let (dx, dz) = dir(self.turn);
        // Across the way it faces.
        let (ax, az) = (dz.abs(), dx.abs());
        match self.kind {
            Kind::Floor => vec![[x, y, z], [x - 1, y, z], [x + 1, y, z], [x, y, z - 1], [x, y, z + 1]],
            Kind::Pillar => vec![[x, y, z], [x, y + 2, z]],
            Kind::Wall => {
                let (ex, ez) = (x + dx, z + dz);
                vec![[ex, y, ez], [ex, y + 2, ez], [ex, y + 1, ez], [ex - ax, y + 1, ez - az], [ex + ax, y + 1, ez + az]]
            }
            Kind::Ramp => vec![[x - dx, y, z - dz], [x + dx, y + 2, z + dz], [x - ax, y + 1, z - az], [x + ax, y + 1, z + az]],
        }
    }

    /// Its box in the world on a grid of `g` metres.
    pub fn shape(&self, g: f32) -> Shape {
        let [i, k, j] = self.cell;
        let (cx, cz, foot) = ((i as f32 + 0.5) * g, (j as f32 + 0.5) * g, k as f32 * g);
        let (dx, dz) = dir(self.turn);
        let (fx, fz) = (dx as f32, dz as f32);
        let level = [0.0, 0.0, 0.0, 1.0];
        match self.kind {
            Kind::Floor => Shape { pos: [cx, foot + FLOOR_T * 0.5, cz], rot: level, half: [g * 0.5, FLOOR_T * 0.5, g * 0.5] },
            Kind::Pillar => Shape { pos: [cx, foot + g * 0.5, cz], rot: level, half: [g * PILLAR_W * 0.5, g * 0.5, g * PILLAR_W * 0.5] },
            Kind::Wall => {
                let half = if dz != 0 { [g * 0.5, g * 0.5, WALL_T * 0.5] } else { [WALL_T * 0.5, g * 0.5, g * 0.5] };
                Shape { pos: [cx + fx * g * 0.5, foot + g * 0.5, cz + fz * g * 0.5], rot: level, half }
            }
            Kind::Ramp => {
                // A slab as thick as a floor whose top runs from a floor's
                // top at the low edge to the next level's floor top at the
                // high edge, so it meets a floor at either end flush. On
                // the ground its foot reaches on down to it, a floor's
                // thickness before the cell, so there is no step onto it.
                let e = if k == 0 { FLOOR_T } else { 0.0 };
                let (pitch, len) = ramp_turn(g + e, g + e);
                let s = core::f32::consts::FRAC_1_SQRT_2;
                let along = -e * 0.5 + s * FLOOR_T * 0.5;
                let y = foot + FLOOR_T + (g - e) * 0.5 - s * FLOOR_T * 0.5;
                Shape { pos: [cx + fx * along, y, cz + fz * along], rot: quat_mul(yaw_turn(self.turn), pitch), half: [g * 0.5, FLOOR_T * 0.5, len * 0.5] }
            }
        }
    }

    /// Its fixed box for the zone, tagged as a piece.
    pub fn body(&self, g: f32) -> Body {
        let s = self.shape(g);
        Body::fixed(s.pos, s.half).rotated(s.rot).tagged(PIECE_TAG + self.kind.index())
    }
}

/// Whether a piece can go where it is asked to, and if not why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// It can go there.
    Fits,
    /// A piece is there already.
    Taken,
    /// It would touch neither the ground nor a piece that is held up (or be
    /// more than the support depth from the ground).
    Unheld,
    /// It would be inside one of the zone's blocks or boxes.
    Blocked,
    /// It would be inside the biped.
    Biped,
    /// Outside the zone, too high, or the build is at its most pieces.
    Outside,
}

/// The pieces built, how each is held up, and their boxes in the zone.
#[derive(Debug, Clone, Default)]
pub struct Build {
    pub pieces: Vec<Piece>,
    /// By piece: how many pieces it is from one that touches the ground (0:
    /// it touches it).
    pub held: Vec<u32>,
    /// The grid this build is on (m).
    pub grid: f32,
    /// The zone's own boxes come first; the pieces' boxes follow from here,
    /// in the pieces' order.
    pub base: usize,
}

impl Build {
    /// An empty build on a grid of `grid` metres, after the zone's own boxes.
    pub fn new(zone: &Zone, grid: f32) -> Self {
        Self { pieces: Vec::new(), held: Vec::new(), grid, base: zone.bodies.bodies.len() }
    }

    /// Put the pieces' boxes into the zone, after its own.
    pub fn sync(&self, zone: &mut Zone) {
        zone.bodies.bodies.truncate(self.base);
        for p in &self.pieces {
            zone.bodies.add(p.body(self.grid));
        }
    }

    /// The piece in `slot`.
    pub fn at(&self, slot: (u8, [i32; 3])) -> Option<usize> {
        self.pieces.iter().position(|p| p.slot() == slot)
    }

    /// How many pieces `p` would be from the ground: 0 when it touches it,
    /// else one more than the nearest held piece it touches; none when it
    /// touches no held piece.
    pub fn support(&self, p: &Piece) -> Option<u32> {
        let joints = p.joints();
        if joints.iter().any(|j| j[1] == 0) {
            return Some(0);
        }
        self.pieces.iter().zip(&self.held).filter(|(q, _)| q.joints().iter().any(|j| joints.contains(j))).map(|(_, h)| h + 1).min()
    }

    /// Whether `p` can go in: its slot is free, it is held up within
    /// `depth`, it is inside the zone and not inside any of the zone's own
    /// boxes or the biped standing at `biped`.
    pub fn fits(&self, zone: &Zone, p: &Piece, biped: V3, depth: u32) -> Fit {
        let g = self.grid;
        let [i, k, j] = p.cell;
        let inside = |c: i32| c as f32 * g >= -zone.half && (c as f32 + 1.0) * g <= zone.half;
        if !(0..MAX_LAYERS).contains(&k) || !inside(i) || !inside(j) || self.pieces.len() >= MAX_PIECES {
            return Fit::Outside;
        }
        if self.at(p.slot()).is_some() {
            return Fit::Taken;
        }
        if !self.support(p).is_some_and(|d| d <= depth) {
            return Fit::Unheld;
        }
        let s = p.shape(g);
        if zone.bodies.bodies.iter().take(self.base).any(|b| overlaps(&s, b)) {
            return Fit::Blocked;
        }
        if biped_spheres(biped).into_iter().any(|(c, r)| sphere_in(&s, c, r)) {
            return Fit::Biped;
        }
        Fit::Fits
    }

    /// Add `p` (call [`Build::fits`] first). False when it is not held up.
    pub fn place(&mut self, zone: &mut Zone, p: Piece, depth: u32) -> bool {
        let Some(h) = self.support(&p).filter(|d| *d <= depth) else {
            return false;
        };
        self.pieces.push(p);
        self.held.push(h);
        // The new piece can give pieces already placed a shorter way to the
        // ground: work every depth out again (with no limit, so nothing that
        // stood is taken away here).
        let _ = self.settle(u32::MAX);
        self.sync(zone);
        true
    }

    /// Take away piece `i` and every piece no longer held up within `depth`
    /// once it is gone; the free boxes that touched any of them wake, so one
    /// that rested on them falls. The pieces taken away, `i` first.
    pub fn remove(&mut self, zone: &mut Zone, i: usize, depth: u32) -> Vec<Piece> {
        if i >= self.pieces.len() {
            return Vec::new();
        }
        let first = self.pieces.remove(i);
        self.held.remove(i);
        let mut gone = vec![first];
        gone.extend(self.settle(depth));
        self.sync(zone);
        for p in &gone {
            let (lo, hi) = bounds(&p.shape(self.grid), 0.1);
            for k in 0..self.base {
                let Some(b) = zone.bodies.bodies.get(k).copied() else {
                    break;
                };
                let (blo, bhi) = bounds(&Shape { pos: b.pos, rot: b.rot, half: b.half }, 0.0);
                if !b.is_fixed() && (0..3).all(|a| blo[a] <= hi[a] && bhi[a] >= lo[a]) {
                    zone.bodies.apply_impulse(k, b.pos, [0.0; 3]);
                }
            }
        }
        gone
    }

    /// Work out again how far every piece is from the ground through the
    /// pieces it touches, and take out those not held within `depth`.
    fn settle(&mut self, depth: u32) -> Vec<Piece> {
        let mut at: BTreeMap<[i32; 3], Vec<usize>> = BTreeMap::new();
        for (i, p) in self.pieces.iter().enumerate() {
            for j in p.joints() {
                at.entry(j).or_default().push(i);
            }
        }
        let mut held = vec![u32::MAX; self.pieces.len()];
        let mut next = VecDeque::new();
        for (i, p) in self.pieces.iter().enumerate() {
            if p.joints().iter().any(|j| j[1] == 0) {
                held[i] = 0;
                next.push_back(i);
            }
        }
        while let Some(i) = next.pop_front() {
            if held[i] >= depth {
                continue;
            }
            for j in self.pieces[i].joints() {
                for &k in at.get(&j).map(Vec::as_slice).unwrap_or(&[]) {
                    if held[k] == u32::MAX {
                        held[k] = held[i] + 1;
                        next.push_back(k);
                    }
                }
            }
        }
        let mut gone = Vec::new();
        let (mut pieces, mut kept) = (Vec::new(), Vec::new());
        for (p, h) in self.pieces.drain(..).zip(held) {
            if h <= depth {
                pieces.push(p);
                kept.push(h);
            } else {
                gone.push(p);
            }
        }
        (self.pieces, self.held) = (pieces, kept);
        gone
    }
}

/// The corners of the upright box around `s`, grown by `grow` (m).
fn bounds(s: &Shape, grow: f32) -> (V3, V3) {
    let a = axes(s.rot);
    let r: V3 = core::array::from_fn(|w| (0..3).map(|k| s.half[k] * a[k][w].abs()).sum::<f32>() + grow);
    (sub(s.pos, r), add(s.pos, r))
}

/// The biped standing at `feet` as three spheres: its feet, its middle and
/// its chest.
fn biped_spheres(feet: V3) -> [(V3, f32); 3] {
    let at = |h: f32| [feet[0], feet[1] + h, feet[2]];
    [(at(FEET_R), FEET_R), (at((FEET_R + CHEST_Y) * 0.5), CHEST_R), (at(CHEST_Y), CHEST_R)]
}

/// Whether the sphere at `c` of radius `r` goes into `s` (by more than the
/// clearance).
fn sphere_in(s: &Shape, c: V3, r: f32) -> bool {
    let a = axes(s.rot);
    let d = sub(c, s.pos);
    let out: f32 = (0..3).map(|k| (dot(d, a[k]).abs() - s.half[k]).max(0.0)).map(|e| e * e).sum();
    let r = (r - CLEAR).max(0.0);
    out < r * r
}

/// Whether `s`, shrunk by the clearance, overlaps the zone's box `b`: no
/// separating axis among the two boxes' faces and their edges' crosses.
fn overlaps(s: &Shape, b: &Body) -> bool {
    let (a, c) = (axes(s.rot), axes(b.rot));
    let ha = s.half.map(|h| (h - CLEAR).max(0.0));
    let t = sub(b.pos, s.pos);
    let mut tests = [[0.0; 3]; 15];
    tests[..3].copy_from_slice(&a);
    tests[3..6].copy_from_slice(&c);
    for (n, (x, y)) in a.iter().flat_map(|x| c.iter().map(move |y| (x, y))).enumerate() {
        tests[6 + n] = cross(*x, *y);
    }
    tests.iter().filter(|l| dot(**l, **l) > 1e-8).all(|l| {
        let ra: f32 = (0..3).map(|k| ha[k] * dot(a[k], *l).abs()).sum();
        let rb: f32 = (0..3).map(|k| b.half[k] * dot(c[k], *l).abs()).sum();
        dot(t, *l).abs() < ra + rb
    })
}

/// How far a line from `from` along unit `d` goes before it enters box
/// `b`, and the outward face it enters through. None when it misses, or
/// starts inside it.
pub fn ray_hit(from: V3, d: V3, b: &Body) -> Option<(f32, V3)> {
    let rel = sub(from, b.pos);
    let (mut enter, mut exit, mut normal) = (f32::NEG_INFINITY, f32::INFINITY, [0.0; 3]);
    for (axis, half) in axes(b.rot).into_iter().zip(b.half) {
        let (o, v) = (dot(rel, axis), dot(d, axis));
        if v.abs() < 1e-9 {
            if o.abs() > half {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((-half - o) / v, (half - o) / v);
        let (near, far, face) = if t0 < t1 { (t0, t1, -1.0) } else { (t1, t0, 1.0) };
        if near > enter {
            enter = near;
            normal = mul(axis, face);
        }
        exit = exit.min(far);
    }
    (enter <= exit && enter >= 0.0).then_some((enter, normal))
}

/// What an aim met.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    /// Nothing within reach: the aim is in the air at its end.
    Air,
    Ground,
    /// A built piece (its index in the build).
    Piece(usize),
    /// One of the zone's own boxes (a block or a free box; its index).
    Box(usize),
}

/// Where the camera aims: the point, the face there (pointing out; none in
/// the air) and what it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub point: V3,
    pub normal: V3,
    pub hit: Hit,
}

/// What the line from `from` along unit `d` meets first within `reach`
/// metres: the ground, a piece or one of the zone's boxes, else the air at
/// its end. `base` is where the build's boxes start in the zone.
pub fn aim(zone: &Zone, base: usize, from: V3, d: V3, reach: f32) -> Aim {
    let (mut best, mut normal, mut hit) = (reach, [0.0; 3], Hit::Air);
    if let Some(g) = zone.bodies.ground
        && d[1] < -1e-6
    {
        let t = (from[1] - g) / -d[1];
        if (0.0..best).contains(&t) {
            (best, normal, hit) = (t, [0.0, 1.0, 0.0], Hit::Ground);
        }
    }
    for (i, b) in zone.bodies.bodies.iter().enumerate() {
        if let Some((t, n)) = ray_hit(from, d, b)
            && t < best
        {
            (best, normal, hit) = (t, n, if i >= base { Hit::Piece(i - base) } else { Hit::Box(i) });
        }
    }
    Aim { point: add(from, mul(d, best)), normal, hit }
}

/// The piece of `kind`, turned `turn`, that `aim` puts down: in the grid
/// cell just off the face it met, snapped to the piece it met.
///
/// * On a floor's top: a wall, ramp or pillar stands on it; a floor (or a
///   piece that finds the floor's cell taken) goes on past its nearest edge.
/// * On a ramp's top: past its top end, one level up, from its upper half
///   (the next stair); before its foot from its lower half.
/// * On a pillar's top: on top of it. On a wall's top: on top of it, in the
///   cell on the side the camera looks into (`forward`, the camera's way on
///   the ground).
/// * Anywhere else (a side, an underside, the ground, a block, a box, the
///   air): the cell there, on the level nearest for a floor; when that is
///   taken, the cell beyond the face it met.
pub fn target(build: &Build, aim: &Aim, kind: Kind, turn: u8, forward: [f32; 2]) -> Piece {
    let g = build.grid;
    let put = |cell: [i32; 3]| Piece::new(kind, [cell[0], cell[1].max(0), cell[2]], turn);
    let n = aim.normal;
    if let Hit::Piece(i) = aim.hit
        && n[1] > 0.5
        && let Some(on) = build.pieces.get(i)
    {
        let [ci, ck, cj] = on.cell;
        let (dx, dz) = dir(on.turn);
        let off = [aim.point[0] - (ci as f32 + 0.5) * g, aim.point[2] - (cj as f32 + 0.5) * g];
        match on.kind {
            Kind::Floor => {
                let here = put(on.cell);
                if kind != Kind::Floor && build.at(here.slot()).is_none() {
                    return here;
                }
                let (ex, ez) = if off[0].abs() > off[1].abs() { (sign(off[0]), 0) } else { (0, sign(off[1])) };
                return put([ci + ex, ck, cj + ez]);
            }
            Kind::Ramp => {
                let along = off[0] * dx as f32 + off[1] * dz as f32;
                return if along >= 0.0 { put([ci + dx, ck + 1, cj + dz]) } else { put([ci - dx, ck, cj - dz]) };
            }
            Kind::Pillar => return put([ci, ck + 1, cj]),
            Kind::Wall => {
                let beyond = forward[0] * dx as f32 + forward[1] * dz as f32 >= 0.0;
                return if beyond { put([ci + dx, ck + 1, cj + dz]) } else { put([ci, ck + 1, cj]) };
            }
        }
    }
    let q = add(aim.point, mul(n, 0.01));
    let level = if kind == Kind::Floor { (q[1] / g).round() } else { (q[1] / g).floor() };
    let cell = [(q[0] / g).floor() as i32, level as i32, (q[2] / g).floor() as i32];
    let p = put(cell);
    if build.at(p.slot()).is_none() {
        return p;
    }
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    let step = if ay >= ax && ay >= az {
        [0, sign(n[1]), 0]
    } else if ax >= az {
        [sign(n[0]), 0, 0]
    } else {
        [0, 0, sign(n[2])]
    };
    put([cell[0] + step[0], cell[1] + step[1], cell[2] + step[2]])
}

/// The building actions.
#[derive(Debug, Clone, Copy)]
pub struct BuildActions {
    pub place: ActionId,
    pub remove: ActionId,
    pub rotate: ActionId,
    /// Floor, wall, ramp, pillar: the keys 1 2 3 4.
    pub pick: [ActionId; 4],
}

/// Register the building actions.
pub fn build_actions(kit: &mut PluginContext) -> Result<BuildActions, PluginError> {
    Ok(BuildActions {
        place: action(kit, ActionDef::button("place", &["mouse:0", "pad:button:7"]), "Place the piece where the preview is; held, again every place interval.")?,
        remove: action(kit, ActionDef::button("remove", &["mouse:2", "pad:button:6"]), "Remove the piece aimed at, and what it alone held up.")?,
        rotate: action(kit, ActionDef::button("rotate", &["key:KeyR", "pad:button:3"]), "Turn the piece a quarter turn.")?,
        pick: [
            action(kit, ActionDef::button("pick_floor", &["key:Digit1", "pad:button:12"]), "Pick the floor.")?,
            action(kit, ActionDef::button("pick_wall", &["key:Digit2", "pad:button:14"]), "Pick the wall.")?,
            action(kit, ActionDef::button("pick_ramp", &["key:Digit3", "pad:button:15"]), "Pick the ramp.")?,
            action(kit, ActionDef::button("pick_pillar", &["key:Digit4", "pad:button:13"]), "Pick the pillar.")?,
        ],
    })
}

/// The starter's own values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tune {
    /// A grid cell's side (m).
    pub grid: f32,
    /// How far from the camera's aim point over the shoulder the preview may be (m).
    pub reach: f32,
    /// The least time between two pieces placed or removed (s).
    pub interval: f32,
    /// How much of the preview is filled (0 its edges only, 1 solid).
    pub opacity: f32,
    /// How many pieces a piece may be from the ground.
    pub depth: u32,
    /// How far right of the biped the camera looks (m).
    pub shoulder: f32,
}

impl Default for Tune {
    fn default() -> Self {
        Self { grid: 1.0, reach: 6.0, interval: 0.25, opacity: 0.35, depth: 6, shoulder: 0.6 }
    }
}

/// The starter's own values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct BuildTune {
    pub grid: F32Param,
    pub reach: F32Param,
    pub interval: F32Param,
    pub opacity: F32Param,
    pub depth: F32Param,
    pub shoulder: F32Param,
}

/// Register the building parameters under `prefix` (`kit.<id>.building`).
pub fn build_tune(kit: &mut PluginContext, prefix: &str, d: Tune) -> Result<BuildTune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    Ok(BuildTune {
        grid: kit.param_f32(ParamDef::f32(&p("grid_size"), d.grid).range(0.5, 2.0).unit("m").describe("The side of a grid cell; a build keeps its grid, an empty one (or the start build after a reset) takes this"))?,
        reach: kit.param_f32(ParamDef::f32(&p("reach"), d.reach).range(1.0, 12.0).unit("m").describe("How far past the biped's shoulder the aim, and so the preview, can be"))?,
        interval: kit.param_f32(ParamDef::f32(&p("place_interval"), d.interval).range(0.05, 2.0).unit("s").describe("The least time between two pieces placed or removed while the button is held"))?,
        opacity: kit.param_f32(ParamDef::f32(&p("preview_opacity"), d.opacity).range(0.0, 1.0).unit("fraction").describe("How much of the see-through preview is filled: 0 only its edges, 1 solid"))?,
        depth: kit.param_f32(ParamDef::f32(&p("support_depth"), d.depth as f32).range(1.0, 32.0).step(1.0).unit("pieces").describe("How many pieces a piece may be from one that touches the ground and still be held up"))?,
        shoulder: kit.param_f32(ParamDef::f32(&p("cam_shoulder"), d.shoulder).range(0.0, 1.5).unit("m").describe("How far right of the biped the camera looks, so the aim in the middle of the picture is clear of it"))?,
    })
}

impl BuildTune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Tune {
        Tune { grid: r.f32(self.grid), reach: r.f32(self.reach), interval: r.f32(self.interval), opacity: r.f32(self.opacity), depth: r.f32(self.depth).round().max(1.0) as u32, shoulder: r.f32(self.shoulder) }
    }
}

/// The starter's state.
pub struct Building {
    actions: FootActions,
    look: LookActions,
    act: BuildActions,
    foot: FootTune,
    orbit: OrbitTune,
    cam_tune: CamTune,
    tune: BuildTune,
    pub walker: Walker,
    pub cam: Orbit,
    pub build: Build,
    /// The piece in hand, and its quarter turns on top of the camera's.
    pub kind: Kind,
    pub turns: u8,
    /// Where the camera aims, and the piece it would put there with whether
    /// it fits (none before the first step).
    pub aim: Option<Aim>,
    pub preview: Option<(Piece, Fit)>,
    /// Until the next piece may be placed or removed (s).
    cooldown: f32,
    fov: f32,
    /// The values last read, for the start build put back by a reset and for
    /// the draw.
    cam_vals: Cam,
    vals: Tune,
    /// Since the start: pieces placed, pieces removed by the player, and
    /// pieces that went with them.
    pub placed: u32,
    pub removed: u32,
    pub fell: u32,
}

/// The touch layout: Explore's move stick, look pad and turn stick, Jump and
/// Run; Place, Remove and Turn; one button per piece; the pause button.
/// Every action a key drives has a control here.
pub fn touch_layout() -> TouchLayout {
    let piece = |id: &str, action: &str, label: &str, x: f32| Button::tap(id, action, label).size(ControlSize::Small).at(Anchor::TopLeft, x, 3.0);
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .stick(Stick::two_axis("turn", "look_x", "look_y").fixed().at(Anchor::BottomRight, 44.0, 24.0).label("Look"))
        .button(Button::hold("place", "place", "Place").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("remove", "remove", "Remove").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::tap("rotate", "rotate", "Turn").at(Anchor::BottomRight, 24.0, 28.0))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 24.0, 6.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 44.0, 6.0))
        .button(piece("floor", "pick_floor", "Floor", 3.0))
        .button(piece("wall", "pick_wall", "Wall", 15.0))
        .button(piece("ramp", "pick_ramp", "Ramp", 27.0))
        .button(piece("pillar", "pick_pillar", "Pillar", 39.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.building.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Building, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let look = look_actions(kit)?;
    let act = build_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.building");
    let cam_vals = Cam { pitch_min: PITCH_MIN, ..Cam::default() };
    let vals = Tune::default();
    Ok(Building {
        actions,
        look,
        act,
        foot: foot_tune(kit, &p, Foot::default())?,
        orbit: orbit_tune(kit, &p)?,
        cam_tune: cam_tune(kit, &p, cam_vals)?,
        tune: build_tune(kit, &p, vals)?,
        walker: Walker::at(START, 0.0),
        cam: Orbit::behind(START, 0.0),
        build: Build::default(),
        kind: Kind::Floor,
        turns: 0,
        aim: None,
        preview: None,
        cooldown: 0.0,
        fov: FOV_Y,
        cam_vals,
        vals,
        placed: 0,
        removed: 0,
        fell: 0,
    })
}

/// What the player (or the script) does this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Controls {
    /// The move stick.
    x: f32,
    y: f32,
    run: bool,
    jump: bool,
    held: bool,
    /// The camera's turn this step (heading, tilt; radians).
    turn: (f32, f32),
    /// Held.
    place: bool,
    remove: bool,
    /// Pressed this step.
    rotate: bool,
    pick: Option<Kind>,
}

/// One run of the script: the move stick, the look stick (as the arrow
/// keys), and the building buttons; `pick` 1 to 4 is a key 1 2 3 4.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    look_y: f32,
    place: bool,
    remove: bool,
    rotate: bool,
    pick: u8,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, look_y: 0.0, place: false, remove: false, rotate: false, pick: 0 };
const PLACE: Auto = Auto { place: true, ..REST };
/// The camera's left (+x while it looks along +z) and right, ahead and back.
const LEFT: Auto = Auto { x: -1.0, ..REST };
const RIGHT: Auto = Auto { x: 1.0, ..REST };
const AHEAD: Auto = Auto { y: -1.0, ..REST };
const BACK: Auto = Auto { y: 1.0, ..REST };

/// The automatic run (the camera looks along +z throughout). Place a floor
/// on the ground ahead and a wall on its far edge; turn the ramp a quarter
/// (rising +x), step left and place a ramp on the ground beside the floor,
/// step up close and aim at its upper half for the next ramp a level up
/// (the stair ends at the deck the low wide box lies on); walk round onto
/// the floor and up both ramps to stand at the top; walk back down and
/// round to below the deck's middle floor, look up at its underside and
/// remove it: the floor past it goes with it, and the low wide box tips
/// off the deck to the ground.
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (1, PLACE),
    (19, REST),
    (1, Auto { pick: 2, ..REST }),
    (1, PLACE),
    (19, REST),
    (1, Auto { pick: 3, rotate: true, ..REST }),
    (15, LEFT),
    (25, REST),
    (1, PLACE),
    (19, REST),
    (37, AHEAD),
    (4, LEFT),
    (30, REST),
    (1, PLACE),
    (19, REST),
    (50, RIGHT),
    (19, AHEAD),
    (10, REST),
    (60, LEFT),
    (40, REST),
    (60, RIGHT),
    (38, BACK),
    (99, LEFT),
    (30, REST),
    (18, Auto { look_y: -1.0, ..REST }),
    (20, REST),
    (1, Auto { remove: true, ..REST }),
    (150, REST),
];

impl Building {
    /// The point the camera looks at: over the biped's right shoulder.
    fn focus(&self, feet: V3) -> V3 {
        let [fx, fz] = self.cam.forward();
        let s = self.vals.shoulder;
        [feet[0] - fz * s, feet[1] + self.cam_vals.look_height, feet[2] + fx * s]
    }

    /// The start: the biped and the camera, the low wide box lifted onto
    /// the start build, the counts at zero.
    fn restart(&mut self, zone: &mut Zone) {
        self.walker = Walker::at(START, 0.0);
        self.cam = Orbit::behind(START, 0.0);
        self.cam.pitch = radians(CAM_PITCH);
        self.cam.focus = self.focus(START);
        (self.kind, self.turns, self.aim, self.preview, self.cooldown) = (Kind::Floor, 0, None, None, 0.0);
        (self.placed, self.removed, self.fell) = (0, 0, 0);
        let g = self.vals.grid;
        self.build = Build::new(zone, g);
        if let Some(b) = zone.bodies.bodies.iter_mut().find(|b| !b.is_fixed() && b.half == LOW_BOX) {
            // Across the deck's three floors, its middle over the second.
            b.pos = [0.4 * g, 2.0 * g + FLOOR_T + LOW_BOX[1], -0.5 * g];
        }
        zone.mark_start();
        for (kind, cell) in DECK {
            let p = Piece::new(kind, cell, 0);
            if self.build.fits(zone, &p, START, self.vals.depth) == Fit::Fits {
                self.build.place(zone, p, self.vals.depth);
            }
        }
    }

    /// The aim and the piece it would put down, with whether it fits.
    fn look_for(&self, zone: &Zone) -> (Aim, Piece, Fit) {
        let pose = self.cam.pose(self.fov);
        let a = aim(zone, self.build.base, pose.target, unit(sub(pose.target, pose.eye)), self.vals.reach);
        let p = target(&self.build, &a, self.kind, (quadrant(self.cam.yaw) + self.turns) % 4, self.cam.forward());
        (a, p, self.build.fits(zone, &p, self.walker.pos, self.vals.depth))
    }
}

impl Mechanic for Building {
    fn id(&self) -> &'static str {
        "building"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.restart(zone);
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, c, rate, v) = {
            let r = s.world.res::<ParamRegistry>();
            (self.foot.values(&r), self.cam_tune.values(&r), r.f32(self.orbit.rate), self.tune.values(&r))
        };
        (self.cam_vals, self.vals) = (c, v);
        // A build keeps its grid; an empty one takes the parameter's.
        if self.build.pieces.is_empty() {
            self.build.grid = v.grid;
        }
        let ctl = match s.auto {
            // The script's sticks are read from the camera, which only tilts.
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                let pick = a.pick.checked_sub(1).and_then(|k| Kind::ALL.get(usize::from(k))).copied();
                Controls { x: a.x, y: a.y, held: true, turn: (0.0, radians(a.look_y * rate * s.dt)), place: a.place, remove: a.remove, rotate: a.rotate, pick, ..Controls::default() }
            }
            None => {
                let sens = s.world.res::<ParamRegistry>().f32(self.orbit.sens);
                let turn = self.look.turn(s.world, sens, rate, s.dt);
                let i = s.world.res::<Input>();
                let a = self.actions;
                // A left click before the pointer lock is taken asks for it
                // (and looks while held); it places once the lock is on.
                let touch = s.world.try_res::<TouchControls>().is_some_and(|t| t.active());
                let asking = i.down(self.look.grab) && !pointer_lock::locked(s.world) && !touch;
                let pick = Kind::ALL.into_iter().zip(self.act.pick).find(|(_, id)| i.just_pressed(*id)).map(|(k, _)| k);
                Controls {
                    x: i.value(a.move_x).clamp(-1.0, 1.0),
                    y: i.value(a.move_y).clamp(-1.0, 1.0),
                    run: i.down(a.run),
                    jump: i.just_pressed(a.jump),
                    held: i.down(a.jump),
                    turn,
                    place: i.down(self.act.place) && !asking,
                    remove: i.down(self.act.remove),
                    rotate: i.just_pressed(self.act.rotate),
                    pick,
                }
            }
        };
        self.walker.step(s.zone, &FootInput { dir: self.cam.steer(ctl.x, ctl.y), run: ctl.run, jump: ctl.jump, held: ctl.held, air_jumps: 0 }, &t, s.dt);
        // The Explore camera: turned within its tilt, trailing the point over
        // the shoulder, kept clear of the boxes, the blocks and the pieces.
        self.cam.turn_within(ctl.turn, radians(c.pitch_min), radians(c.pitch_max));
        let focus = self.focus(self.walker.pos);
        self.fov = self.orbit.drive(s.world, &mut self.cam, None, focus, s.dt);
        self.cam.clear(&s.zone.bodies, c.margin, c.glide, s.dt);

        if let Some(k) = ctl.pick {
            self.kind = k;
        }
        if ctl.rotate {
            self.turns = (self.turns + 1) % 4;
        }
        self.cooldown = (self.cooldown - s.dt).max(0.0);
        let (a, p, fit) = self.look_for(s.zone);
        let mut acted = false;
        if self.cooldown <= 0.0 {
            if ctl.place && fit == Fit::Fits && self.build.place(s.zone, p, v.depth) {
                self.placed += 1;
                acted = true;
            } else if ctl.remove
                && let Hit::Piece(i) = a.hit
            {
                let gone = self.build.remove(s.zone, i, v.depth);
                self.removed += 1;
                self.fell += gone.len().saturating_sub(1) as u32;
                acted = true;
            }
        }
        if acted {
            self.cooldown = v.interval;
        }
        let (a, p, fit) = if acted { self.look_for(s.zone) } else { (a, p, fit) };
        (self.aim, self.preview) = (Some(a), Some((p, fit)));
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
        let floor = if w.grounded { w.pos[1] } else { d.zone.floor_under(w.pos) };
        biped_on(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded, floor);
        if let Some((p, fit)) = self.preview {
            ghost(d.rw, &d.paint, &p.shape(self.build.grid), if fit == Fit::Fits { LIGHT } else { DARK }, self.vals.opacity);
        }
        if let Some(a) = self.aim {
            let mut m = MeshInstance::new(MeshId::CUBE, a.point);
            m.scale = [0.08; 3];
            m.material = d.paint.material;
            m.color = d.paint.grey(MARK);
            d.rw.draw_mesh(m);
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let top = self.build.pieces.iter().map(|p| p.cell[1]).max().unwrap_or(0);
        vec![("pieces", self.build.pieces.len() as f32), ("placed", self.placed as f32), ("removed", self.removed as f32), ("fell_with", self.fell as f32), ("top_layer", top as f32), ("height", self.walker.pos[1])]
    }
}

/// The see-through preview of a piece: its twelve edges as thin bars and
/// slats across its largest face, `opacity` of it filled (the renderer draws
/// solid surfaces only, so see-through is gaps). Grown a hair so it shows
/// over a piece in the same place.
pub fn ghost(rw: &mut RenderWorld, paint: &Paint, s: &Shape, grey: f32, opacity: f32) {
    let a = axes(s.rot);
    let h = s.half.map(|v| v + 0.01);
    let mut bar = |local: V3, size: V3| {
        let at = add(s.pos, add(mul(a[0], local[0]), add(mul(a[1], local[1]), mul(a[2], local[2]))));
        let mut m = MeshInstance::new(MeshId::CUBE, at);
        m.rotation = s.rot;
        m.scale = size;
        m.material = paint.material;
        m.color = paint.grey(grey);
        rw.draw_mesh(m);
    };
    for k in 0..3 {
        let (b, c) = ((k + 1) % 3, (k + 2) % 3);
        for (sb, sc) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let mut local = [0.0; 3];
            local[b] = sb * h[b];
            local[c] = sc * h[c];
            let mut size = [FRAME; 3];
            size[k] = 2.0 * h[k] + FRAME;
            bar(local, size);
        }
    }
    // Slats along its longest side, spread across the next longest.
    let mut order = [0, 1, 2];
    order.sort_by(|x, y| h[*y].total_cmp(&h[*x]));
    let (long, wide, thin) = (order[0], order[1], order[2]);
    let n = ((2.0 * h[wide] / 0.25).round() as usize).max(2);
    let pitch = 2.0 * h[wide] / n as f32;
    let fill = pitch * opacity.clamp(0.0, 1.0);
    if fill > 1e-3 {
        for i in 0..n {
            let mut local = [0.0; 3];
            local[wide] = -h[wide] + pitch * (i as f32 + 0.5);
            let mut size = [0.0; 3];
            size[long] = 2.0 * h[long];
            size[wide] = fill;
            size[thin] = 2.0 * h[thin];
            bar(local, size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn deck() -> (Zone, Build) {
        let mut z = Zone::new(Scene::Shared);
        let mut b = Build::new(&z, 1.0);
        if let Some(low) = z.bodies.bodies.iter_mut().find(|b| !b.is_fixed() && b.half == LOW_BOX) {
            low.pos = [0.4, 2.0 + FLOOR_T + 0.3, -0.5];
        }
        z.mark_start();
        for (k, c) in DECK {
            let p = Piece::new(k, c, 0);
            assert_eq!(b.fits(&z, &p, START, 6), Fit::Fits, "{p:?}");
            assert!(b.place(&mut z, p, 6));
        }
        (z, b)
    }

    fn low_box(z: &Zone) -> usize {
        z.bodies.bodies.iter().position(|b| !b.is_fixed() && b.half == LOW_BOX).unwrap()
    }

    #[test]
    fn a_new_piece_gives_the_pieces_it_touches_a_shorter_way_to_the_ground() {
        // The deck's far floor is four pieces from the ground (pillar, pillar,
        // floor, floor, floor). Two pillars put under it make it two.
        let (mut z, mut b) = deck();
        let far = b.at(Piece::new(Kind::Floor, [1, 2, -1], 0).slot()).unwrap();
        assert_eq!(b.held[far], 4);
        for c in [[1, 0, -1], [1, 1, -1]] {
            assert!(b.place(&mut z, Piece::new(Kind::Pillar, c, 0), 6));
        }
        assert_eq!(b.held[far], 2, "held up by the new pillars now");
        // So a floor past it is three from the ground, and goes in with a
        // support depth of 3.
        let next = Piece::new(Kind::Floor, [2, 2, -1], 0);
        assert_eq!(b.support(&next), Some(3));
        assert!(b.place(&mut z, next, 3));
        assert_eq!(b.pieces.len(), DECK.len() + 3, "nothing that stood was taken away");
    }

    #[test]
    fn four_kinds_sit_on_the_grid_where_their_cell_says_and_turn_in_quarter_turns() {
        let g = 1.0;
        let f = Piece::new(Kind::Floor, [2, 0, -3], 0).shape(g);
        assert_eq!((f.pos, f.half), ([2.5, 0.05, -2.5], [0.5, 0.05, 0.5]));
        let p = Piece::new(Kind::Pillar, [0, 1, 0], 0).shape(g);
        assert_eq!((p.pos, p.half), ([0.5, 1.5, 0.5], [0.15, 0.5, 0.15]));
        // A wall stands on the edge its turn faces: +z, +x, -z, -x.
        let walls: Vec<V3> = (0..4).map(|t| Piece::new(Kind::Wall, [0, 0, 0], t).shape(g).pos).collect();
        assert_eq!(walls, vec![[0.5, 0.5, 1.0], [1.0, 0.5, 0.5], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5]]);
        // Two turns of a wall are the same slot as the opposite wall of the next cell.
        assert_eq!(Piece::new(Kind::Wall, [0, 0, 0], 0).slot(), Piece::new(Kind::Wall, [0, 0, 1], 2).slot());
        assert_eq!(Piece::new(Kind::Wall, [0, 0, 0], 1).slot(), Piece::new(Kind::Wall, [1, 0, 0], 3).slot());
        assert_ne!(Piece::new(Kind::Wall, [0, 0, 0], 0).slot(), Piece::new(Kind::Wall, [0, 0, 0], 1).slot());
        // A ramp's top runs from a floor's top at its foot to the next level's at its head, whichever way it turns.
        for t in 0..4 {
            for k in [0, 1] {
                let r = Piece::new(Kind::Ramp, [0, k, 0], t);
                let s = r.shape(g);
                let (dx, dz) = dir(t);
                let a = axes(s.rot);
                let top = add(s.pos, mul(a[1], s.half[1]));
                // Along the slope from the top's middle to its ends.
                let head = add(top, mul(a[2], s.half[2]));
                let foot = sub(top, mul(a[2], s.half[2]));
                let lip = k as f32 + 1.0 + FLOOR_T;
                assert!((head[1] - lip).abs() < 1e-5 && (head[0] - (0.5 + 0.5 * dx as f32)).abs() < 1e-5 && (head[2] - (0.5 + 0.5 * dz as f32)).abs() < 1e-5, "turn {t} layer {k}: head {head:?}");
                let low = if k == 0 { 0.0 } else { k as f32 + FLOOR_T };
                assert!((foot[1] - low).abs() < 1e-5, "turn {t} layer {k}: foot {foot:?}");
                assert!((a[1][1] - core::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5, "45 degrees: {:?}", a[1]);
            }
        }
        assert_eq!((quadrant(0.0), quadrant(core::f32::consts::FRAC_PI_2), quadrant(-3.0), quadrant(-core::f32::consts::FRAC_PI_2)), (0, 1, 2, 3));
    }

    #[test]
    fn a_piece_goes_only_where_it_is_held_up_and_never_in_a_block_a_box_or_the_biped() {
        let z = Zone::new(Scene::Shared);
        let mut b = Build::new(&z, 1.0);
        let far = [20.0, 0.0, -20.0];
        // On the ground: held. A floor a level up with nothing under it: not.
        assert_eq!(b.fits(&z, &Piece::new(Kind::Floor, [10, 1, -10], 0), far, 6), Fit::Unheld);
        let mut zz = z.clone();
        for p in [Piece::new(Kind::Pillar, [10, 0, -10], 0), Piece::new(Kind::Floor, [10, 1, -10], 0)] {
            assert_eq!(b.fits(&zz, &p, far, 6), Fit::Fits, "{p:?}");
            b.place(&mut zz, p, 6);
        }
        // Floors on past it, edge to edge, while the depth lasts: the pillar is 0, its floor 1.
        let mut out = 0;
        for i in 11..20 {
            let p = Piece::new(Kind::Floor, [i, 1, -10], 0);
            if b.fits(&zz, &p, far, 4) == Fit::Fits {
                b.place(&mut zz, p, 4);
                out += 1;
            }
        }
        assert_eq!(out, 3, "three more floors, the last 4 from the ground: {:?}", b.held);
        // A floor that only meets another at its corner is not held.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [11, 1, -9], 0), far, 6), Fit::Fits);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [9, 1, -9], 0), far, 6), Fit::Unheld);
        // Taken.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [10, 1, -10], 0), far, 6), Fit::Taken);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Ramp, [10, 0, -10], 1), far, 6), Fit::Taken);
        // In the zone's blocks and boxes: the steps (x 7.5 to 10.5), the low wide box, the tall box.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Wall, [8, 0, 4], 0), far, 6), Fit::Blocked);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Pillar, [0, 0, 0], 0), far, 6), Fit::Blocked);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [0, 0, 5], 0), far, 6), Fit::Blocked);
        // Against a block, touching it (the platform's side at x -8): fine.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [-8, 0, 15], 0), far, 6), Fit::Fits);
        // In the biped, or under its feet.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Pillar, [20, 0, -20], 0), [20.4, 0.0, -19.6], 6), Fit::Biped);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [20, 0, -20], 0), [20.5, 0.0, -19.5], 6), Fit::Biped);
        // Outside the zone, or too high.
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [30, 0, 0], 0), far, 6), Fit::Outside);
        assert_eq!(b.fits(&zz, &Piece::new(Kind::Floor, [0, MAX_LAYERS, 0], 0), far, 6), Fit::Outside);
    }

    #[test]
    fn walls_ramps_and_pillars_hold_and_are_held_as_they_touch() {
        let mut z = Zone::new(Scene::Shared);
        let mut b = Build::new(&z, 1.0);
        let far = [20.0, 0.0, -20.0];
        let put = |b: &mut Build, z: &mut Zone, p: Piece| {
            assert_eq!(b.fits(z, &p, far, 8), Fit::Fits, "{p:?}");
            b.place(z, p, 8);
        };
        // Two walls in a line, a floor on top of them, a wall on that floor.
        put(&mut b, &mut z, Piece::new(Kind::Wall, [-10, 0, -10], 0));
        put(&mut b, &mut z, Piece::new(Kind::Wall, [-9, 0, -10], 0));
        put(&mut b, &mut z, Piece::new(Kind::Floor, [-10, 1, -10], 0));
        put(&mut b, &mut z, Piece::new(Kind::Wall, [-10, 1, -10], 3));
        // A stair of two ramps from the ground, a floor at its head.
        put(&mut b, &mut z, Piece::new(Kind::Ramp, [-14, 0, -10], 1));
        put(&mut b, &mut z, Piece::new(Kind::Ramp, [-13, 1, -10], 1));
        put(&mut b, &mut z, Piece::new(Kind::Floor, [-12, 2, -10], 0));
        assert_eq!(b.held, vec![0, 0, 1, 2, 0, 1, 2]);
        // A ramp a level up that starts on nothing is not held.
        assert_eq!(b.fits(&z, &Piece::new(Kind::Ramp, [-14, 1, -12], 1), far, 8), Fit::Unheld);
    }

    #[test]
    fn removing_a_piece_takes_what_it_alone_held_and_the_box_on_it_falls_and_tips() {
        let (mut z, mut b) = deck();
        let low = low_box(&z);
        for _ in 0..120 {
            z.step(DT);
        }
        assert!(z.bodies.bodies[low].asleep && z.knocked() == 0 && z.moved() == 0, "the box rests on the deck: {:?}", z.bodies.bodies[low]);
        // A floor at the deck's foot is held by the ground, not by the deck.
        b.place(&mut z, Piece::new(Kind::Floor, [-2, 0, -1], 0), 6);
        let middle = b.at(Piece::new(Kind::Floor, [0, 2, -1], 0).slot()).unwrap();
        let gone = b.remove(&mut z, middle, 6);
        assert_eq!(gone, vec![Piece::new(Kind::Floor, [0, 2, -1], 0), Piece::new(Kind::Floor, [1, 2, -1], 0)], "the floor past it went with it");
        assert_eq!(b.pieces.len(), 4);
        assert_eq!(z.bodies.bodies.len(), b.base + 4, "the zone has only the pieces left");
        for _ in 0..240 {
            z.step(DT);
        }
        let bx = z.bodies.bodies[low];
        assert!(bx.pos[1] < 1.2, "it fell: {bx:?}");
        assert_eq!(z.knocked(), 1, "and tipped over on the way: up {:?}", bx.up());
    }

    #[test]
    fn the_aim_snaps_to_the_cell_and_to_the_edges_of_pieces_already_placed() {
        let (z, b) = deck();
        let down = unit([0.0, -1.0, 0.3]);
        let fwd = [0.0, 1.0];
        // Onto the ground: the cell there.
        let a = aim(&z, b.base, [5.3, 2.0, -5.0], down, 6.0);
        assert_eq!(a.hit, Hit::Ground);
        assert_eq!(target(&b, &a, Kind::Floor, 0, fwd).cell, [5, 0, -5]);
        // Onto the deck's first floor from above: a floor goes past its nearest edge (-x here).
        let a = aim(&z, b.base, [-0.8, 3.0, -0.6], [0.0, -1.0, 0.0], 6.0);
        assert!(matches!(a.hit, Hit::Piece(2)), "{a:?}");
        assert_eq!(target(&b, &a, Kind::Floor, 0, fwd).cell, [-2, 2, -1]);
        // A wall goes on it.
        assert_eq!(target(&b, &a, Kind::Wall, 3, fwd), Piece::new(Kind::Wall, [-1, 2, -1], 3));
        // At the pillar's side from -z: the cell beside it (the pillar fills the middle of its own).
        let a = aim(&z, b.base, [-0.5, 0.5, -3.0], [0.0, 0.0, 1.0], 6.0);
        assert!(matches!(a.hit, Hit::Piece(0)) && a.normal == [0.0, 0.0, -1.0], "{a:?}");
        assert_eq!(target(&b, &a, Kind::Pillar, 0, fwd).cell, [-1, 0, -2]);
        // A ramp's upper half: the next stair, past its head and a level up; its lower half: before its foot.
        let mut b2 = b.clone();
        let mut z2 = z.clone();
        b2.place(&mut z2, Piece::new(Kind::Ramp, [5, 0, 5], 1), 6);
        let ramp = b2.pieces.len() - 1;
        let a = aim(&z2, b2.base, [5.75, 3.0, 5.5], [0.0, -1.0, 0.0], 6.0);
        assert!(matches!(a.hit, Hit::Piece(r) if r == ramp), "{a:?}");
        assert_eq!(target(&b2, &a, Kind::Ramp, 1, fwd), Piece::new(Kind::Ramp, [6, 1, 5], 1));
        let a = aim(&z2, b2.base, [5.25, 3.0, 5.5], [0.0, -1.0, 0.0], 6.0);
        assert_eq!(target(&b2, &a, Kind::Floor, 1, fwd).cell, [4, 0, 5]);
        // Nothing within reach: the air at its end.
        let a = aim(&z, b.base, [0.0, 5.0, -20.0], [0.0, 0.0, -1.0], 4.0);
        assert!(a.hit == Hit::Air && (a.point[2] + 24.0).abs() < 1e-5, "{a:?}");
    }

    #[test]
    fn the_biped_walks_up_a_stair_of_ramps_onto_a_floor_on_pillars_and_back_down() {
        let mut z = Zone::new(Scene::Shared);
        let mut b = Build::new(&z, 1.0);
        let far = [20.0, 0.0, 20.0];
        for p in [
            Piece::new(Kind::Floor, [-14, 0, -10], 0),
            Piece::new(Kind::Ramp, [-13, 0, -10], 1),
            Piece::new(Kind::Ramp, [-12, 1, -10], 1),
            Piece::new(Kind::Pillar, [-11, 0, -10], 0),
            Piece::new(Kind::Pillar, [-11, 1, -10], 0),
            Piece::new(Kind::Floor, [-11, 2, -10], 0),
        ] {
            assert_eq!(b.fits(&z, &p, far, 6), Fit::Fits, "{p:?}");
            b.place(&mut z, p, 6);
        }
        let t = Foot::default();
        let mut w = Walker::at([-15.5, 0.0, -9.5], 0.0);
        let (mut top, mut air) = (0.0f32, 0);
        for _ in 0..80 {
            w.step(&mut z, &FootInput { dir: [1.0, 0.0], ..Default::default() }, &t, DT);
            top = top.max(w.pos[1]);
            air += u32::from(!w.grounded);
        }
        assert!(w.grounded && (w.pos[1] - (2.0 + FLOOR_T)).abs() < 0.02 && w.pos[0] > -11.0, "on the floor on the pillars: {w:?}");
        assert!(air < 4, "up the floor's edge and both ramps on its feet: {air} steps in the air");
        for _ in 0..30 {
            w.step(&mut z, &FootInput::default(), &t, DT);
        }
        assert!(w.grounded && (w.pos[1] - (2.0 + FLOOR_T)).abs() < 0.02, "it stands there: {w:?}");
        for _ in 0..90 {
            w.step(&mut z, &FootInput { dir: [-1.0, 0.0], ..Default::default() }, &t, DT);
        }
        assert!(w.grounded && w.pos[1] < 0.01 && w.pos[0] < -15.0, "and back down to the ground: {w:?}");
    }

    #[test]
    fn the_preview_is_a_frame_with_slats_as_full_as_its_opacity() {
        let paint = Paint::new(&evani_core::plugin::LookData::default());
        let s = Piece::new(Kind::Floor, [0, 0, 0], 0).shape(1.0);
        let mut rw = RenderWorld::default();
        ghost(&mut rw, &paint, &s, LIGHT, 0.0);
        assert_eq!(rw.meshes.len(), 12, "its edges only");
        let mut rw = RenderWorld::default();
        ghost(&mut rw, &paint, &s, DARK, 0.5);
        assert_eq!(rw.meshes.len(), 16, "and four slats");
        let filled: f32 = rw.meshes[12..].iter().map(|m| m.scale[2]).sum();
        assert!((filled - 0.51).abs() < 0.01, "half of its width: {filled}");
        assert!(rw.meshes.iter().all(|m| m.color == paint.grey(DARK)));
    }
}
