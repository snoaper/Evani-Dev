//! Falling blocks: pieces of four grey cubes fall into an upright well; move
//! them, turn them and drop them, and a full row clears. The start of a
//! block puzzle.
//!
//! * The well ([`Well`]) is a grid of 1 m cells, [`WIDTH`] wide and
//!   [`HEIGHT`] high unless the parameters say otherwise, standing upright on
//!   the shared zone near its far edge with its open face to the zone's
//!   middle: a plinth, two side walls and a back panel (fixed grey boxes of
//!   the zone) and the grey cubes locked in it.
//! * The falling piece is the player. Pieces are the seven shapes of four
//!   cubes ([`Kind`]), dealt from a bag of all seven shuffled by a seeded
//!   [`Pcg32`] ([`Bag`]): each bag holds each shape once.
//! * A D or the left stick moves the piece one cell, and on by itself while
//!   held past the move delay; W or Turn turns it a quarter clockwise; S or
//!   Down drops it faster; Space or Drop drops it at once. It moves and turns
//!   only into empty cells, and a turn a wall or a cube blocks is tried one
//!   cell to each side, toward the well's middle first (a wall kick).
//! * It falls one cell every fall interval. Once it cannot fall it locks
//!   after the lock delay (a dropped one too, unless `drop_lock` says at
//!   once). The delay starts again only when it falls on (slid off a ledge):
//!   moving and turning don't, so a piece can't be kept up for good.
//! * Every full row clears: its cubes are thrown out of the well's open face
//!   as free grey boxes of the zone that tumble onto the ground; after the
//!   clear time the rows above come down and the next piece comes in.
//! * A piece that locks sticking out over the top, or a new one with no room,
//!   empties the well (every cube thrown out): a starter has no fail state.
//! * The camera stands fixed in front of the well, a little above its
//!   middle, as far back as the whole well needs to be in view on the
//!   screen's shape.
//! * Not in it: scoring, levels, a next-piece preview, holding a piece or
//!   versus play.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, I32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::rng::Pcg32;
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{cos, radians, sin};
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::camera::{FOV_Y, MIN_EYE, action};
use crate::telemetry::Player;
use crate::zone::{BODY, LINE, PIECE, Paint, Zone};
use crate::{Draw, Mechanic, Step};

/// The well's cells across and up, unless the parameters say otherwise.
pub const WIDTH: i32 = 10;
pub const HEIGHT: i32 = 20;
/// The narrowest and the lowest well (the long piece fits across, and a new
/// piece has rows to fall), and the widest and the highest.
pub const MIN_WIDTH: i32 = 4;
pub const MAX_WIDTH: i32 = 24;
pub const MIN_HEIGHT: i32 = 6;
pub const MAX_HEIGHT: i32 = 40;
/// The plane the well stands in (z): near the zone's far edge, clear of the
/// shared zone's boxes, its open face toward +z.
pub const WELL_Z: f32 = -24.0;
/// The plinth's height (m): the well's lowest row sits on it, so its cubes
/// drop off it when thrown.
pub const BASE: f32 = 1.0;
/// A cube's half size (m): the cells are 1 m.
pub const HALF: f32 = 0.5;
/// The bag's seed: the same pieces in the same order every time the zone is
/// put back (a game seeds its own).
pub const SEED: u64 = 7;
/// The thrown cubes' own stream of the seeded generator: how each one is
/// thrown does not change which pieces come.
const THROW_STREAM: u64 = 0xb10c;
/// Thrown cubes are tagged from this on (the zone's own boxes are below 100).
pub const THROWN_TAG: u32 = 2000;
/// The least speed a thrown cube leaves the well with, out of its open face
/// and up (m/s), whatever the throw parameter says.
pub const MIN_OUT_SPEED: f32 = 3.0;
pub const MIN_UP_SPEED: f32 = 1.5;
/// The back panel stands this far behind the cells (m), so a cube thrown
/// from them starts clear of it.
const PANEL_GAP: f32 = 0.01;
const PANEL: f32 = 0.2;
/// A timer a hair short of its mark counts as there: the fixed step's
/// seconds add up in floats (48 steps of 1/60 s may come to a hair under
/// 0.8 s), and a fall, a lock or a slide is not put off a step for it.
const EPS: f32 = 1e-4;

/// The seven shapes of four cubes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

/// Every shape, in the order a fresh bag holds them before it is shuffled.
pub const KINDS: [Kind; 7] = [Kind::I, Kind::O, Kind::T, Kind::S, Kind::Z, Kind::J, Kind::L];

impl Kind {
    /// The side of the square box the shape turns in (cells).
    pub fn size(self) -> i32 {
        match self {
            Kind::I => 4,
            Kind::O => 2,
            _ => 3,
        }
    }

    /// Its cubes as it comes in, (column, row) in its box, row 0 at the
    /// bottom: flat side down, as the well's floor is.
    pub fn cells(self) -> [(i32, i32); 4] {
        match self {
            Kind::I => [(0, 2), (1, 2), (2, 2), (3, 2)],
            Kind::O => [(0, 0), (1, 0), (0, 1), (1, 1)],
            Kind::T => [(0, 1), (1, 1), (2, 1), (1, 2)],
            Kind::S => [(0, 1), (1, 1), (1, 2), (2, 2)],
            Kind::Z => [(1, 1), (2, 1), (0, 2), (1, 2)],
            Kind::J => [(0, 1), (1, 1), (2, 1), (0, 2)],
            Kind::L => [(0, 1), (1, 1), (2, 1), (2, 2)],
        }
    }

    /// Its number in [`KINDS`].
    pub fn index(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap_or(0)
    }
}

/// The bag pieces are dealt from: all seven shapes shuffled by the seeded
/// generator, dealt one by one, then a fresh bag. Each bag holds each shape
/// once.
#[derive(Debug, Clone)]
pub struct Bag {
    rng: Pcg32,
    left: Vec<Kind>,
}

impl Bag {
    pub fn new(seed: u64) -> Self {
        Self { rng: Pcg32::seeded(seed), left: Vec::with_capacity(7) }
    }

    /// The next piece's shape.
    pub fn deal(&mut self) -> Kind {
        if self.left.is_empty() {
            self.left.extend(KINDS);
            self.rng.shuffle(&mut self.left);
            // Dealt from the end: the first dealt is the last shuffled.
            self.left.reverse();
        }
        self.left.pop().unwrap_or(Kind::I)
    }
}

/// The falling piece: its shape, how many quarter turns clockwise it has
/// made, and its box's lower left cell in the well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub turn: u8,
    pub col: i32,
    pub row: i32,
}

impl Piece {
    /// Its four cubes' cells in the well (column, row).
    pub fn cells(&self) -> [(i32, i32); 4] {
        let n = self.kind.size();
        self.kind.cells().map(|(mut x, mut y)| {
            // A quarter turn clockwise, seen from the front (+x right, +y up).
            for _ in 0..self.turn % 4 {
                (x, y) = (y, n - 1 - x);
            }
            (self.col + x, self.row + y)
        })
    }

    /// The same piece moved by (`dc`, `dr`) cells.
    pub fn moved(self, dc: i32, dr: i32) -> Self {
        Self { col: self.col + dc, row: self.row + dr, ..self }
    }

    /// The same piece turned a quarter clockwise.
    pub fn turned(self) -> Self {
        Self { turn: (self.turn + 1) % 4, ..self }
    }
}

/// The well's grid: which cells hold a locked cube. Row 0 is the bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Well {
    pub width: i32,
    pub height: i32,
    cells: Vec<bool>,
}

impl Well {
    /// An empty well.
    pub fn new(width: i32, height: i32) -> Self {
        let (width, height) = (width.clamp(MIN_WIDTH, MAX_WIDTH), height.clamp(MIN_HEIGHT, MAX_HEIGHT));
        Self { width, height, cells: vec![false; (width * height) as usize] }
    }

    fn index(&self, c: i32, r: i32) -> Option<usize> {
        ((0..self.width).contains(&c) && (0..self.height).contains(&r)).then_some((r * self.width + c) as usize)
    }

    /// Whether a piece can't be in the cell: a wall, the floor, or a locked
    /// cube. Above the top is open (a piece turns there as it comes in).
    pub fn solid(&self, c: i32, r: i32) -> bool {
        if !(0..self.width).contains(&c) || r < 0 {
            return true;
        }
        self.index(c, r).is_some_and(|i| self.cells[i])
    }

    /// Whether the piece is wholly in empty cells.
    pub fn fits(&self, p: &Piece) -> bool {
        p.cells().iter().all(|&(c, r)| !self.solid(c, r))
    }

    /// Lock a cube into the cell (or take it out).
    pub fn set(&mut self, c: i32, r: i32, on: bool) {
        if let Some(i) = self.index(c, r) {
            self.cells[i] = on;
        }
    }

    /// The rows with every cell full, from the bottom.
    pub fn full_rows(&self) -> Vec<i32> {
        (0..self.height).filter(|r| (0..self.width).all(|c| self.solid(c, *r))).collect()
    }

    /// Take the rows out: every row above comes down by as many as were taken
    /// out under it, and the top fills with empty rows.
    pub fn remove_rows(&mut self, rows: &[i32]) {
        let w = self.width as usize;
        let mut kept: Vec<bool> = Vec::with_capacity(self.cells.len());
        for (r, row) in self.cells.chunks(w).enumerate() {
            if !rows.contains(&(r as i32)) {
                kept.extend_from_slice(row);
            }
        }
        kept.resize(self.cells.len(), false);
        self.cells = kept;
    }

    /// Every locked cube's cell, from the bottom row up.
    pub fn filled(&self) -> Vec<(i32, i32)> {
        (0..self.height).flat_map(|r| (0..self.width).map(move |c| (c, r))).filter(|&(c, r)| self.solid(c, r)).collect()
    }

    /// FNV-1a over the grid, cut to 24 bits so a JSON number (an `f32` in the
    /// run's report) holds it exactly: two runs that end with the same well
    /// give the same number.
    pub fn hash(&self) -> u32 {
        let mut h: u32 = 0x811c_9dc5;
        for b in self.width.to_le_bytes().into_iter().chain(self.height.to_le_bytes()).chain(self.cells.iter().map(|c| u8::from(*c))) {
            h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
        (h ^ (h >> 24)) & 0x00ff_ffff
    }

    /// The middle of the cell in the world.
    pub fn centre(&self, c: i32, r: i32) -> V3 {
        [c as f32 + 0.5 - self.width as f32 * 0.5, BASE + r as f32 + 0.5, WELL_Z]
    }

    /// The top of the well's walls (m).
    pub fn top(&self) -> f32 {
        BASE + self.height as f32
    }
}

/// Where a new piece comes in: its box's top row at the well's top, in the
/// middle (a box that can't be wholly in the middle a cell to the left).
pub fn spawn(well: &Well, kind: Kind) -> Piece {
    let top = kind.cells().iter().map(|c| c.1).max().unwrap_or(0);
    Piece { kind, turn: 0, col: (well.width - kind.size()) / 2, row: well.height - 1 - top }
}

/// Turn the piece a quarter clockwise into empty cells: in place, else one
/// cell toward the well's middle, else one cell away from it (a wall kick).
/// The turned piece and the kick it took; none when every try is blocked.
pub fn turn(well: &Well, p: &Piece) -> Option<(Piece, i32)> {
    let t = p.turned();
    // Left of the middle: the mean of its four columns under (width - 1) / 2.
    let left_half = p.cells().iter().map(|c| c.0).sum::<i32>() * 2 < (well.width - 1) * 4;
    let toward = if left_half { 1 } else { -1 };
    [0, toward, -toward].into_iter().map(|k| (t.moved(k, 0), k)).find(|(q, _)| well.fits(q))
}

/// The piece moved down as far as it fits (a drop at once).
pub fn dropped(well: &Well, p: &Piece) -> Piece {
    let mut q = *p;
    while well.fits(&q.moved(0, -1)) {
        q = q.moved(0, -1);
    }
    q
}

/// One step's controls: the stick or A D (-1 left, 1 right), whether Turn
/// and Drop went down this step, and whether Down is held.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    pub x: f32,
    pub turn: bool,
    pub soft: bool,
    pub drop: bool,
}

/// The starter's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub move_x: ActionId,
    pub turn: ActionId,
    pub soft_drop: ActionId,
    pub drop: ActionId,
}

/// The values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Values {
    /// Seconds per cell the piece falls by itself.
    pub fall_interval: f32,
    /// Cells per second it falls while Down is held.
    pub soft_drop_speed: f32,
    /// Seconds a piece that can't fall waits before it locks.
    pub lock_delay: f32,
    pub width: i32,
    pub height: i32,
    /// The push each cube of a cleared row is thrown out with (N s).
    pub throw: f32,
    /// Seconds the rows above wait before they come down.
    pub clear_time: f32,
    /// Seconds A or D is held before the piece slides on by itself, and
    /// seconds per cell then.
    pub move_delay: f32,
    pub move_repeat: f32,
    /// A dropped piece locks at once.
    pub drop_lock: bool,
    /// A thrown cube's weight (kg).
    pub mass: f32,
    /// Thrown cubes kept on the zone before the oldest is taken for the next.
    pub kept: usize,
    /// The camera: how far above the well's middle it stands (m), the room
    /// around the well in the picture (m) and the field of view (degrees).
    pub cam_height: f32,
    pub cam_margin: f32,
    pub fov: f32,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            fall_interval: 0.8,
            soft_drop_speed: 20.0,
            lock_delay: 0.5,
            width: WIDTH,
            height: HEIGHT,
            throw: 70.0,
            clear_time: 0.3,
            move_delay: 0.17,
            move_repeat: 0.05,
            drop_lock: false,
            mass: 12.0,
            kept: 60,
            cam_height: 3.0,
            cam_margin: 3.0,
            fov: FOV_Y,
        }
    }
}

/// The parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    fall_interval: F32Param,
    soft_drop_speed: F32Param,
    lock_delay: F32Param,
    well_width: I32Param,
    well_height: I32Param,
    clear_throw_impulse: F32Param,
    clear_time: F32Param,
    move_delay: F32Param,
    move_repeat: F32Param,
    drop_lock: F32Param,
    cube_mass: F32Param,
    kept_cubes: I32Param,
    cam_height: F32Param,
    cam_margin: F32Param,
    fov: F32Param,
}

impl Tune {
    /// The values as the parameters have them now.
    pub fn values(&self, r: &ParamRegistry) -> Values {
        Values {
            fall_interval: r.f32(self.fall_interval).max(0.01),
            soft_drop_speed: r.f32(self.soft_drop_speed).max(0.0),
            lock_delay: r.f32(self.lock_delay).max(0.0),
            width: r.i32(self.well_width).clamp(MIN_WIDTH, MAX_WIDTH),
            height: r.i32(self.well_height).clamp(MIN_HEIGHT, MAX_HEIGHT),
            throw: r.f32(self.clear_throw_impulse).max(0.0),
            clear_time: r.f32(self.clear_time).max(0.0),
            move_delay: r.f32(self.move_delay).max(0.0),
            move_repeat: r.f32(self.move_repeat).max(0.005),
            drop_lock: r.f32(self.drop_lock) > 0.5,
            mass: r.f32(self.cube_mass).max(0.1),
            kept: r.i32(self.kept_cubes).max(1) as usize,
            cam_height: r.f32(self.cam_height),
            cam_margin: r.f32(self.cam_margin).max(0.0),
            fov: r.f32(self.fov).clamp(10.0, 120.0),
        }
    }
}

/// Register the parameters under `p` (`<prefix>.fallingblocks`), from `d`.
pub fn tune(kit: &mut PluginContext, p: &str, d: Values) -> Result<Tune, PluginError> {
    let q = |n: &str| format!("{p}.{n}");
    Ok(Tune {
        fall_interval: kit.param_f32(ParamDef::f32(&q("fall_interval"), d.fall_interval).range(0.02, 3.0).unit("s").describe("How long the piece takes to fall one cell by itself"))?,
        soft_drop_speed: kit.param_f32(ParamDef::f32(&q("soft_drop_speed"), d.soft_drop_speed).range(1.0, 60.0).unit("cells/s").describe("How fast the piece falls while S (or Down) is held; never slower than it falls by itself"))?,
        lock_delay: kit.param_f32(ParamDef::f32(&q("lock_delay"), d.lock_delay).range(0.0, 3.0).unit("s").describe("How long a piece that can't fall any more waits before it locks; it starts again when the piece falls on"))?,
        well_width: kit.param_i32(ParamDef::i32(&q("well_width"), d.width).range(MIN_WIDTH as f32, MAX_WIDTH as f32).step(1.0).unit("cells").describe("How many cells across the well is (a change builds it again, empty)"))?,
        well_height: kit.param_i32(ParamDef::i32(&q("well_height"), d.height).range(MIN_HEIGHT as f32, MAX_HEIGHT as f32).step(1.0).unit("cells").describe("How many cells high the well is (a change builds it again, empty)"))?,
        clear_throw_impulse: kit.param_f32(ParamDef::f32(&q("clear_throw_impulse"), d.throw).range(0.0, 400.0).unit("N s").describe("How hard each cube of a cleared row is thrown out of the well's open face, up and out to its side (0: the least push that still gets it off the plinth and out of the well)"))?,
        clear_time: kit.param_f32(ParamDef::f32(&q("clear_time"), d.clear_time).range(0.0, 2.0).unit("s").describe("How long the rows above a cleared row wait before they come down, and the next piece with them, while its cubes leave"))?,
        move_delay: kit.param_f32(ParamDef::f32(&q("move_delay"), d.move_delay).range(0.0, 1.0).unit("s").describe("How long A or D (or the stick) is held before the piece slides on by itself"))?,
        move_repeat: kit.param_f32(ParamDef::f32(&q("move_repeat"), d.move_repeat).range(0.01, 0.5).unit("s").describe("How long the piece takes per cell while it slides on by itself"))?,
        drop_lock: kit.param_f32(ParamDef::f32(&q("drop_lock"), if d.drop_lock { 1.0 } else { 0.0 }).range(0.0, 1.0).step(1.0).describe("1: a piece dropped at once locks at once; 0: it waits the lock delay like any piece that can't fall, and can still be slid"))?,
        cube_mass: kit.param_f32(ParamDef::f32(&q("cube_mass"), d.mass).range(1.0, 100.0).unit("kg").describe("How heavy a cube thrown out of a cleared row is"))?,
        kept_cubes: kit.param_i32(ParamDef::i32(&q("kept_cubes"), d.kept as i32).range(10.0, 400.0).step(1.0).unit("cubes").describe("How many thrown cubes stay on the zone; past that the oldest is taken back for the next one thrown"))?,
        cam_height: kit.param_f32(ParamDef::f32(&q("cam_height"), d.cam_height).range(-5.0, 20.0).unit("m").describe("How far above the well's middle the camera stands, looking at it"))?,
        cam_margin: kit.param_f32(ParamDef::f32(&q("cam_margin"), d.cam_margin).range(0.0, 10.0).unit("m").describe("The room around the well in the picture: the camera stands back far enough for the whole well and this much more"))?,
        fov: kit.param_f32(ParamDef::f32(&q("fov_y"), d.fov).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    })
}

/// The touch layout: a stick that moves the piece, Turn, Down and Drop
/// buttons, the pause button; all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::horizontal("move", "move_x").at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .button(Button::tap("drop", "drop", "Drop").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("turn", "turn", "Turn").at(Anchor::BottomRight, 20.0, 6.0))
        .button(Button::hold("soft_drop", "soft_drop", "Down").at(Anchor::BottomRight, 4.0, 26.0))
        .pause("pause")
}

/// One piece's moves in the automatic run: quarter turns, then cells to the
/// side (- left, + right), then Drop and `tuck` cells to the side while it
/// waits the lock delay (slid under an overhang); or, with `drop` false, Down
/// held instead of Drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub turns: u8,
    pub shift: i8,
    pub drop: bool,
    pub tuck: i8,
}

const fn hard(turns: u8, shift: i8) -> Move {
    Move { turns, shift, drop: true, tuck: 0 }
}

const fn tucked(turns: u8, shift: i8, tuck: i8) -> Move {
    Move { turns, shift, drop: true, tuck }
}

const fn soft(turns: u8, shift: i8) -> Move {
    Move { turns, shift, drop: false, tuck: 0 }
}

/// The automatic run's moves, one per piece in the order the bag deals them
/// with [`SEED`] (S J I T Z O L, then S O I Z J L T), on the 10 by 20 well.
/// Columns count from 0 at the left wall.
///
/// 1. S flat at the left wall: 0 and 1 on the floor, 1 and 2 a row up (an
///    overhang over column 2).
/// 2. J flat at the right wall, 7 to 9, its nub up at 7.
/// 3. I flat, dropped at 3 to 6 and slid one cell left under the S's
///    overhang while it waits the lock delay: 2 to 5.
/// 4. T turned three times (nub left) into column 6: the bottom row is full
///    and clears, its ten cubes thrown out; the rows above come down.
/// 5. Z upright into column 4.
/// 6. O at 8 and 9.
/// 7. L turned twice into column 0.
/// 8. S upright onto column 7.
/// 9. O on the first O, by Down held (a soft drop). Every column but 3 is
///    now full in the two bottom rows.
/// 10. I upright into column 3: both rows clear at once, twenty cubes
///     thrown out. The eleventh piece falls by itself while the cubes come
///     to rest.
pub const PLAN: &[Move] = &[hard(0, -3), hard(0, 4), tucked(0, 0, -1), hard(3, 2), hard(1, 0), hard(0, 4), hard(2, -3), hard(1, 2), soft(0, 4), hard(1, -2)];

/// Steps a new piece is seen at the top before its moves start.
pub const WAIT: u32 = 12;
/// How many steps the automatic run lasts: the moves (about ten seconds),
/// then six more while the thrown cubes come to rest and the next piece
/// falls.
pub const RUN_STEPS: u32 = 960;

/// What the script presses `age` steps after a piece with moves `m` came in.
/// Each press is a step down and a step up: the turns first, then the cells
/// to the side, a beat, then Drop and the tuck (or Down held from the beat
/// on).
pub fn scripted(m: Move, age: u32) -> Controls {
    let Some(k) = age.checked_sub(WAIT) else {
        return Controls::default();
    };
    let (press, n) = (k % 2 == 0, k / 2);
    let tap = |dir: i8| Controls { x: if press { f32::from(dir.signum()) } else { 0.0 }, ..Controls::default() };
    let (turns, side, tuck) = (u32::from(m.turns), u32::from(m.shift.unsigned_abs()), u32::from(m.tuck.unsigned_abs()));
    let moved = turns + side;
    if n < turns {
        Controls { turn: press, ..Controls::default() }
    } else if n < moved {
        tap(m.shift)
    } else if !m.drop {
        Controls { soft: n > moved, ..Controls::default() }
    } else if n == moved + 1 {
        Controls { drop: press, ..Controls::default() }
    } else if n >= moved + 2 && n < moved + 2 + tuck {
        tap(m.tuck)
    } else {
        Controls::default()
    }
}

/// The starter's state.
pub struct FallingBlocks {
    actions: Actions,
    tune: Tune,
    /// The values as last read.
    pub v: Values,
    pub well: Well,
    /// The falling piece; none while a cleared row's cubes leave.
    pub piece: Option<Piece>,
    bag: Bag,
    throw_rng: Pcg32,
    /// The plinth, the left and right walls and the back panel: fixed boxes
    /// of the zone.
    frame: [usize; 4],
    /// The thrown cubes (boxes of the zone), oldest first, and the next one
    /// to take back once [`Values::kept`] are out.
    thrown: Vec<usize>,
    reuse: usize,
    /// A cleared row's cubes are leaving: the rows to take out and the time
    /// left (s) before the rows above come down and the next piece comes in.
    clearing: Option<(Vec<i32>, f32)>,
    /// The fall: the share of a cell fallen so far, and how long the piece
    /// has been unable to fall (s).
    fall: f32,
    resting: f32,
    /// A D held: which way, how long (s), and when it moves on next (s).
    held: i8,
    held_for: f32,
    next_move: f32,
    /// Where the player (the piece) is: the middle of its four cubes.
    pos: V3,
    /// Steps since the piece came in (the automatic run's moves count them).
    age: u32,
    /// What happened: pieces dealt, rows cleared, cubes thrown, wall kicks
    /// taken, times the well emptied.
    pub dealt: u32,
    pub rows_cleared: u32,
    pub cubes_thrown: u32,
    pub kicks: u32,
    pub emptied: u32,
}

/// Register the starter under `prefix` (parameters `<prefix>.fallingblocks.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<FallingBlocks, PluginError> {
    let actions = Actions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Move the piece left and right; held, it slides on.")?,
        turn: action(kit, ActionDef::button("turn", &["key:KeyW", "key:ArrowUp", "pad:button:2"]), "Turn the piece a quarter clockwise.")?,
        soft_drop: action(kit, ActionDef::button("soft_drop", &["key:KeyS", "key:ArrowDown", "pad:button:1"]), "Drop the piece faster while held.")?,
        drop: action(kit, ActionDef::button("drop", &["key:Space", "pad:button:0"]), "Drop the piece at once.")?,
    };
    kit.touch_controls(touch_layout())?;
    let v = Values::default();
    let tune = tune(kit, &format!("{prefix}.fallingblocks"), v)?;
    let well = Well::new(v.width, v.height);
    Ok(FallingBlocks {
        actions,
        tune,
        v,
        well,
        piece: None,
        bag: Bag::new(SEED),
        throw_rng: Pcg32::new(SEED, THROW_STREAM),
        frame: [0; 4],
        thrown: Vec::new(),
        reuse: 0,
        clearing: None,
        fall: 0.0,
        resting: 0.0,
        held: 0,
        held_for: 0.0,
        next_move: 0.0,
        pos: [0.0, 0.0, WELL_Z],
        age: 0,
        dealt: 0,
        rows_cleared: 0,
        cubes_thrown: 0,
        kicks: 0,
        emptied: 0,
    })
}

/// The frame's boxes for `well`: the plinth, the left and right walls, the
/// back panel.
fn frame(well: &Well) -> [Body; 4] {
    let (hw, top) = (well.width as f32 * 0.5, well.top());
    let walls = |x: f32| Body::fixed([x, BASE + well.height as f32 * 0.5, WELL_Z], [0.5, well.height as f32 * 0.5, HALF]);
    [
        Body::fixed([0.0, BASE * 0.5, WELL_Z], [hw + 1.0, BASE * 0.5, HALF]),
        walls(-hw - 0.5),
        walls(hw + 0.5),
        Body::fixed([0.0, top * 0.5, WELL_Z - HALF - PANEL_GAP - PANEL * 0.5], [hw + 1.0, top * 0.5, PANEL * 0.5]),
    ]
}

impl FallingBlocks {
    /// The piece's place in the world: the middle of its four cubes.
    fn place(&self, p: &Piece) -> V3 {
        let mut at = [0.0; 3];
        for (c, r) in p.cells() {
            let m = self.well.centre(c, r);
            at.iter_mut().zip(m).for_each(|(a, m)| *a += m * 0.25);
        }
        at
    }

    /// The next piece comes in at the top. With no room for it the well
    /// empties first.
    fn deal(&mut self, zone: &mut Zone) {
        let kind = self.bag.deal();
        let p = spawn(&self.well, kind);
        if !self.well.fits(&p) {
            self.empty(zone, &[]);
            self.emptied += 1;
        }
        self.dealt += 1;
        self.age = 0;
        self.fall = 0.0;
        self.resting = 0.0;
        self.pos = self.place(&p);
        self.piece = Some(p);
    }

    /// Throw the cube in cell (`c`, `r`) out of the well's open face: a free
    /// box of the zone, pushed out and up toward its own side of the well,
    /// above its middle so it tumbles forward.
    fn throw(&mut self, zone: &mut Zone, c: i32, r: i32) {
        let at = self.well.centre(c, r);
        let hw = self.well.width as f32 * 0.5;
        let side = (at[0] / hw).clamp(-1.0, 1.0);
        let mut j = |lo: f32, hi: f32| self.throw_rng.range_f32(lo, hi);
        let (out, up, aside, twist) = (j(0.55, 0.8), j(0.3, 0.45), j(-0.15, 0.15), j(-0.25, 0.25));
        let s = self.v.throw;
        // However low the throw is set (0 included), a cube leaves at least
        // this fast out of the face and up: off the plinth and out of the
        // well, never left standing in it (the default throw is above both).
        let m = self.v.mass;
        let push = [s * (0.45 * side + aside), (s * up).max(m * MIN_UP_SPEED), (s * out).max(m * MIN_OUT_SPEED)];
        let point = [at[0] + twist, at[1] + 0.3, at[2]];
        let b = Body::dynamic(at, [HALF; 3], self.v.mass).tagged(THROWN_TAG + self.cubes_thrown);
        let i = if self.thrown.len() < self.v.kept {
            let i = zone.spawn(b);
            self.thrown.push(i);
            i
        } else {
            let i = self.thrown[self.reuse % self.thrown.len()];
            self.reuse += 1;
            if let Some(old) = zone.bodies.bodies.get_mut(i) {
                *old = b;
            }
            i
        };
        zone.bodies.apply_impulse(i, point, push);
        self.cubes_thrown += 1;
    }

    /// Empty the well: every locked cube thrown out, and the cubes of `also`
    /// (a piece that locked over the top).
    fn empty(&mut self, zone: &mut Zone, also: &[(i32, i32)]) {
        for (c, r) in self.well.filled().into_iter().chain(also.iter().copied()) {
            self.throw(zone, c, r);
        }
        self.well = Well::new(self.well.width, self.well.height);
    }

    /// Lock the piece into the well. Its full rows are thrown out and wait
    /// the clear time; with none the next piece comes in at once.
    fn lock(&mut self, zone: &mut Zone, p: Piece) {
        self.piece = None;
        let cells = p.cells();
        if cells.iter().any(|c| c.1 >= self.well.height) {
            self.empty(zone, &cells);
            self.emptied += 1;
            self.clearing = Some((Vec::new(), self.v.clear_time));
            return;
        }
        for (c, r) in cells {
            self.well.set(c, r, true);
        }
        let rows = self.well.full_rows();
        if rows.is_empty() {
            self.deal(zone);
            return;
        }
        for &r in &rows {
            for c in 0..self.well.width {
                self.throw(zone, c, r);
                self.well.set(c, r, false);
            }
        }
        self.rows_cleared += rows.len() as u32;
        self.clearing = Some((rows, self.v.clear_time));
    }

    /// Build the well again at the size the parameters give, empty: its
    /// cubes are thrown out, the frame is moved and the next piece comes in.
    fn rebuild(&mut self, zone: &mut Zone) {
        self.empty(zone, &[]);
        self.well = Well::new(self.v.width, self.v.height);
        for (i, b) in self.frame.iter().zip(frame(&self.well)) {
            if let Some(old) = zone.bodies.bodies.get_mut(*i) {
                *old = b;
            }
        }
        // A thrown cube the frame now reaches is woken and pushed out of it.
        for &i in &self.thrown {
            let at = zone.bodies.bodies.get(i).map_or([0.0; 3], |b| b.pos);
            zone.bodies.apply_impulse(i, at, [0.0; 3]);
        }
        self.clearing = None;
        self.deal(zone);
    }

    /// This step's controls: the automatic run's moves, or the keys, stick
    /// and buttons.
    fn controls(&self, s: &Step<'_>) -> Controls {
        if s.auto.is_some() {
            let m = self.dealt.checked_sub(1).and_then(|k| PLAN.get(k as usize));
            return m.map_or_else(Controls::default, |m| scripted(*m, self.age));
        }
        let i = s.world.res::<Input>();
        let a = self.actions;
        Controls { x: i.value(a.move_x).clamp(-1.0, 1.0), turn: i.just_pressed(a.turn), soft: i.down(a.soft_drop), drop: i.just_pressed(a.drop) }
    }

    /// Move the piece for A D: a cell when pressed, then on by itself once
    /// held past the move delay.
    fn slide(&mut self, p: &mut Piece, x: f32, dt: f32) {
        let dir: i8 = if x > 0.5 {
            1
        } else if x < -0.5 {
            -1
        } else {
            0
        };
        let mut steps = 0;
        if dir != self.held {
            (self.held, self.held_for, self.next_move) = (dir, 0.0, self.v.move_delay);
            steps = i32::from(dir != 0);
        } else if dir != 0 {
            self.held_for += dt;
            while self.held_for + EPS >= self.next_move && steps < self.well.width {
                self.next_move += self.v.move_repeat;
                steps += 1;
            }
        }
        for _ in 0..steps {
            let q = p.moved(i32::from(dir), 0);
            if !self.well.fits(&q) {
                break;
            }
            *p = q;
        }
    }

    /// Draw a box of the well (a cube, a line) in grey `grey`.
    fn part(rw: &mut RenderWorld, paint: &Paint, mesh: MeshId, at: V3, size: V3, grey: f32) {
        let mut m = MeshInstance::new(mesh, at);
        m.scale = size;
        m.material = paint.material;
        m.color = paint.grey(grey);
        rw.draw_mesh(m);
    }

    /// The camera: in front of the well (+z), `cam_height` above its middle,
    /// looking at it from as far back as the whole well and the margin need
    /// on a screen of `aspect` (width over height).
    pub fn camera(&self, aspect: f32) -> CameraPose {
        let v = &self.v;
        let top = self.well.top();
        let mid = top * 0.5;
        let half_w = self.well.width as f32 * 0.5 + 1.0 + v.cam_margin;
        let half_h = top * 0.5 + v.cam_margin;
        let a = radians(v.fov * 0.5);
        let t = (sin(a) / cos(a).max(1e-3)).max(0.05);
        let dist = (half_h / t).max(half_w / (t * aspect.max(0.2))) + HALF;
        CameraPose { eye: [0.0, (mid + v.cam_height).max(MIN_EYE), WELL_Z + dist], target: [0.0, mid, WELL_Z], up: [0.0, 1.0, 0.0], fov_y_deg: v.fov }
    }
}

impl Mechanic for FallingBlocks {
    fn id(&self) -> &'static str {
        "fallingblocks"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.well = Well::new(self.v.width, self.v.height);
        self.frame = frame(&self.well).map(|b| zone.add(b));
        self.bag = Bag::new(SEED);
        self.throw_rng = Pcg32::new(SEED, THROW_STREAM);
        self.thrown.clear();
        self.reuse = 0;
        self.clearing = None;
        (self.held, self.held_for, self.next_move) = (0, 0.0, 0.0);
        (self.dealt, self.rows_cleared, self.cubes_thrown, self.kicks, self.emptied) = (0, 0, 0, 0, 0);
        self.deal(zone);
    }

    fn step(&mut self, s: &mut Step<'_>) {
        self.v = self.tune.values(&s.world.res::<ParamRegistry>());
        let dt = s.dt;
        if (self.v.width, self.v.height) != (self.well.width, self.well.height) {
            self.rebuild(s.zone);
            s.warp = true;
            return;
        }
        let c = self.controls(s);
        self.age = self.age.saturating_add(1);
        // A cleared row's cubes are leaving: when the time is up the rows
        // above come down and the next piece comes in.
        if let Some((rows, left)) = &mut self.clearing {
            *left -= dt;
            if *left > 0.0 {
                return;
            }
            let rows = core::mem::take(rows);
            self.clearing = None;
            self.well.remove_rows(&rows);
            self.deal(s.zone);
            s.warp = true;
            return;
        }
        let Some(mut p) = self.piece else {
            return;
        };
        if c.turn
            && let Some((q, kick)) = turn(&self.well, &p)
        {
            self.kicks += u32::from(kick != 0);
            p = q;
        }
        self.slide(&mut p, c.x, dt);
        let mut lock_now = false;
        if c.drop {
            p = dropped(&self.well, &p);
            self.fall = 0.0;
            lock_now = self.v.drop_lock;
        }
        // The fall: a cell every fall interval, faster while Down is held.
        let rate = if c.soft { self.v.soft_drop_speed.max(1.0 / self.v.fall_interval) } else { 1.0 / self.v.fall_interval };
        self.fall += rate * dt;
        while self.fall + EPS >= 1.0 {
            if !self.well.fits(&p.moved(0, -1)) {
                self.fall = 0.0;
                break;
            }
            p = p.moved(0, -1);
            self.fall = (self.fall - 1.0).max(0.0);
            self.resting = 0.0;
        }
        // Unable to fall: it locks after the lock delay.
        if self.well.fits(&p.moved(0, -1)) {
            self.resting = 0.0;
        } else {
            self.resting += dt;
            lock_now |= self.resting + EPS >= self.v.lock_delay;
        }
        self.pos = self.place(&p);
        self.piece = Some(p);
        if lock_now {
            let before = self.dealt;
            self.lock(s.zone, p);
            s.warp = self.dealt != before;
        }
    }

    fn player(&self) -> Player {
        Player { pos: self.pos, on_box: None }
    }

    fn script_steps(&self) -> u32 {
        RUN_STEPS
    }

    fn draw(&self, d: &mut Draw<'_>) {
        let [vw, vh] = d.rw.viewport_css;
        let aspect = if vw >= 1.0 && vh >= 1.0 { vw / vh } else { 1.6 };
        d.rw.camera = self.camera(aspect);
        let w = &self.well;
        let hw = w.width as f32 * 0.5;
        // The cells' edges on the back panel, so the grid reads.
        let face = WELL_Z - HALF + 0.004;
        for k in 1..w.width {
            Self::part(d.rw, &d.paint, MeshId::CUBE, [k as f32 - hw, BASE + w.height as f32 * 0.5, face], [0.03, w.height as f32, 0.004], LINE);
        }
        for k in 1..w.height {
            Self::part(d.rw, &d.paint, MeshId::CUBE, [0.0, BASE + k as f32, face], [hw * 2.0, 0.03, 0.004], LINE);
        }
        // The locked cubes in the grey of what the player built, a shade
        // under the free boxes they become when their row clears; the
        // falling piece in the player's own, lighter grey.
        for (c, r) in w.filled() {
            Self::part(d.rw, &d.paint, MeshId::BEVEL_CUBE, w.centre(c, r), [2.0 * HALF; 3], PIECE);
        }
        if let Some(p) = self.piece {
            for (c, r) in p.cells() {
                Self::part(d.rw, &d.paint, MeshId::BEVEL_CUBE, w.centre(c, r), [2.0 * HALF; 3], BODY);
            }
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        vec![
            ("pieces", self.dealt as f32),
            ("rows_cleared", self.rows_cleared as f32),
            ("cubes_thrown", self.cubes_thrown as f32),
            ("kicks", self.kicks as f32),
            ("emptied", self.emptied as f32),
            ("cells", self.well.filled().len() as f32),
            ("well", self.well.hash() as f32),
            ("piece", self.piece.map_or(-1.0, |p| p.kind.index() as f32)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(n: usize) -> Vec<Kind> {
        let mut bag = Bag::new(SEED);
        (0..n).map(|_| bag.deal()).collect()
    }

    #[test]
    fn the_seed_deals_the_pieces_the_automatic_runs_moves_were_made_for() {
        use Kind::*;
        assert_eq!(kinds(14), [S, J, I, T, Z, O, L, S, O, I, Z, J, L, T]);
    }

    #[test]
    fn the_script_presses_turns_then_taps_to_the_side_then_drop_then_the_tuck() {
        let m = tucked(1, -2, 1);
        let at = |k: u32| scripted(m, WAIT + k);
        assert_eq!(scripted(m, WAIT - 1), Controls::default(), "nothing while it is seen at the top");
        assert!(at(0).turn && !at(1).turn);
        assert_eq!((at(2).x, at(3).x, at(4).x, at(5).x), (-1.0, 0.0, -1.0, 0.0));
        assert!(!at(6).drop && at(8).drop && !at(9).drop);
        assert_eq!((at(10).x, at(11).x, at(12).x), (1.0, 0.0, 0.0));
        let s = soft(0, 1);
        assert!(!scripted(s, WAIT + 2).soft && scripted(s, WAIT + 4).soft && scripted(s, WAIT + 400).soft && !scripted(s, WAIT + 4).drop);
    }

    #[test]
    fn every_bag_holds_each_of_the_seven_shapes_once_and_the_seed_deals_the_same_every_time() {
        let dealt = kinds(70);
        for bag in dealt.chunks(7) {
            for k in KINDS {
                assert_eq!(bag.iter().filter(|x| **x == k).count(), 1, "{bag:?}");
            }
        }
        assert_eq!(dealt, kinds(70), "the same seed, the same pieces");
        let mut other = Bag::new(SEED + 1);
        assert_ne!(dealt, (0..70).map(|_| other.deal()).collect::<Vec<_>>(), "another seed, another order");
    }

    #[test]
    fn each_shape_is_four_cubes_that_come_back_after_four_turns() {
        for k in KINDS {
            let p = Piece { kind: k, turn: 0, col: 3, row: 5 };
            let mut q = p;
            for _ in 0..4 {
                q = q.turned();
                let cells = q.cells();
                for (i, a) in cells.iter().enumerate() {
                    assert!(cells[i + 1..].iter().all(|b| b != a), "{k:?}: four different cells {cells:?}");
                }
            }
            assert_eq!(q.cells(), p.cells(), "{k:?}");
        }
        // T turned clockwise once: its nub points right.
        let t = Piece { kind: Kind::T, turn: 1, col: 0, row: 0 };
        let mut c = t.cells();
        c.sort_unstable();
        assert_eq!(c, [(1, 0), (1, 1), (1, 2), (2, 1)]);
    }

    #[test]
    fn a_new_piece_comes_in_at_the_top_in_the_middle_inside_the_well() {
        let w = Well::new(WIDTH, HEIGHT);
        for k in KINDS {
            let p = spawn(&w, k);
            assert!(w.fits(&p), "{k:?}");
            assert_eq!(p.cells().iter().map(|c| c.1).max(), Some(HEIGHT - 1), "{k:?} at the top");
            let (lo, hi) = (p.cells().iter().map(|c| c.0).min().unwrap_or(0), p.cells().iter().map(|c| c.0).max().unwrap_or(0));
            assert!(lo >= 3 && hi <= 6, "{k:?} in the middle: {lo}..{hi}");
        }
    }

    #[test]
    fn it_moves_and_turns_only_into_empty_cells_and_a_blocked_turn_kicks_one_cell_either_way() {
        let mut w = Well::new(WIDTH, HEIGHT);
        // A T standing up against the left wall (its nub to the right),
        // turned: in place it would go into the wall, so it kicks one cell
        // right, toward the middle.
        let t = Piece { kind: Kind::T, turn: 1, col: -1, row: 5 };
        assert!(w.fits(&t) && !w.fits(&t.turned()));
        let (q, kick) = turn(&w, &t).unwrap();
        assert_eq!((kick, q.turn, q.col), (1, 2, 0));
        // Against the right wall (its nub to the left) it kicks one cell left.
        let t = Piece { kind: Kind::T, turn: 3, col: WIDTH - 2, row: 5 };
        assert!(w.fits(&t) && !w.fits(&t.turned()));
        assert_eq!(turn(&w, &t).map(|(q, k)| (k, q.turn, q.col)), Some((-1, 0, WIDTH - 3)));
        // A cube in the way is the same as a wall. An upright long piece in a
        // slot between two columns of cubes can't turn in place or a cell to
        // either side, so the turn is refused; nor can it move into them.
        let i = Piece { kind: Kind::I, turn: 1, col: 3, row: 4 };
        assert_eq!(i.cells().map(|c| c.0), [5; 4]);
        for r in 0..9 {
            w.set(4, r, true);
            w.set(6, r, true);
        }
        assert!(w.fits(&i) && turn(&w, &i).is_none());
        assert!(!w.fits(&i.moved(1, 0)) && !w.fits(&i.moved(-1, 0)));
        // A cube where the turned piece would go blocks the turn as the wall
        // does: the T kicks the other way.
        let mut w = Well::new(WIDTH, HEIGHT);
        let t = Piece { kind: Kind::T, turn: 1, col: 3, row: 5 };
        w.set(3, 6, true);
        let (q, kick) = turn(&w, &t).unwrap();
        assert!(kick != 0 && w.fits(&q), "{q:?}");
    }

    #[test]
    fn a_full_row_is_taken_out_and_the_rows_above_come_down() {
        let mut w = Well::new(4, 6);
        for c in 0..4 {
            w.set(c, 0, true);
            w.set(c, 2, true);
        }
        w.set(1, 1, true);
        w.set(3, 3, true);
        assert_eq!(w.full_rows(), vec![0, 2]);
        w.remove_rows(&[0, 2]);
        assert_eq!(w.filled(), vec![(1, 0), (3, 1)], "row 1 came down one, row 3 two");
        assert!(w.full_rows().is_empty());
        assert_eq!(dropped(&w, &Piece { kind: Kind::O, turn: 0, col: 0, row: 4 }).row, 1, "a drop stops on the highest cube under it");
    }
}
