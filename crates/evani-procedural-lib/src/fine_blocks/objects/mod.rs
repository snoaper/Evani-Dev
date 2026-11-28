//! Every object of the castle courtyard, built part by part in code.
//!
//! Frame for every object file: metres, y up, the ground at y = 0, the
//! object's front facing +Z (toward the game camera), x to the right, the
//! origin at the centre of its footprint on the ground (its foot point).
//!
//! Hero objects (TMS: one file each, a blueprint module, a lettered parts
//! plan, one function per part): crate, barrel, planter, cart,
//! market_stall, griffin, tower_gate, boat. Smaller pieces (sack, flower
//! box, weapon rack, lantern, brazier, banner, pier parts, walls) live in
//! `small.rs` and `walls.rs`.

pub mod barrel;
pub mod boat;
pub mod cart;
pub mod crate_box;
pub mod griffin;
pub mod harbour;
pub mod market_stall;
pub mod planter;
pub mod small;
pub mod tower_gate;
pub mod walls;
pub mod yard;

use crate::vox::{rnd, Blob, Model, Shape, V3, VOX};

/// A breakable prop's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Intact,
    Damaged,
    Broken,
}

impl State {
    pub const ALL: [State; 3] = [State::Intact, State::Damaged, State::Broken];
    pub fn name(self) -> &'static str {
        match self {
            State::Intact => "intact",
            State::Damaged => "damaged",
            State::Broken => "broken",
        }
    }
}

/// One row of a parts plan: code, plain name, build stage.
pub type PlanRow = (&'static str, &'static str, u8);

/// A built object: how to make it in each state, its parts plan and the
/// gameplay numbers the game's rules read.
pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    /// Built with Evani.TMS (a hero object with a reference sheet).
    pub tms: bool,
    /// The game can smash it.
    pub breakable: bool,
    /// Footprint on the ground (metres, x by z) for collision.
    pub footprint: [f32; 2],
    /// Hit points (breakable props only).
    pub hp: u32,
    pub plan: &'static [PlanRow],
    /// Build the object in a state, optionally only one part (plan code).
    pub build: fn(State, Option<&'static str>) -> Model,
    /// The loose pieces it throws when broken.
    pub debris: fn() -> Vec<(&'static str, Model)>,
}

pub fn no_debris() -> Vec<(&'static str, Model)> {
    Vec::new()
}

/// Every object, hero objects first.
pub fn all() -> Vec<Def> {
    vec![
        crate_box::def(),
        barrel::def(),
        planter::def(),
        cart::def(),
        market_stall::def(),
        griffin::def(),
        tower_gate::def(),
        boat::def(),
        small::sack(),
        small::flower_box(),
        small::weapon_rack(),
        walls::arcade_def(),
        walls::keep_def(),
        harbour::quay_def(),
        harbour::pier_def(),
        yard::raised_bed_def(),
        yard::pile_def(),
        yard::crane_def(),
        yard::fence_def(),
        yard::parapet_def(),
    ]
}

pub fn by_id(id: &str) -> Option<Def> {
    all().into_iter().find(|d| d.id == id)
}

// ---------- damage helpers, shared by every breakable prop ----------

/// A cut shaped by noise: everything above a jagged height `h` (+- `amp`).
pub struct Jag {
    pub h: f32,
    pub amp: f32,
    pub seed: i32,
    pub lo: V3,
    pub hi: V3,
}

impl Jag {
    fn height(&self, x: f32, z: f32) -> f32 {
        let cx = (x / (VOX * 2.0)).floor() as i32;
        let cz = (z / (VOX * 2.0)).floor() as i32;
        let a = rnd(cx, cz, self.seed);
        let b = rnd(cx / 2, cz / 2, self.seed + 1);
        self.h + (a * 0.4 + b * 0.6 - 0.5) * 2.0 * self.amp
    }
}

impl Shape for Jag {
    fn sdf(&self, p: V3) -> f32 {
        self.height(p[0], p[2]) - p[1]
    }
    fn bounds(&self) -> (V3, V3) {
        ([self.lo[0], self.h - self.amp, self.lo[2]], self.hi)
    }
}

/// Knock a ragged bite out of a model at `c` (radius about `r`).
pub fn bite(m: &mut Model, c: V3, r: f32, seed: i32) {
    for k in 0..5 {
        let o = [
            c[0] + (rnd(seed, k, 1) - 0.5) * r,
            c[1] + (rnd(seed, k, 2) - 0.5) * r,
            c[2] + (rnd(seed, k, 3) - 0.5) * r,
        ];
        m.cut(&Blob::ball(o, r * (0.45 + rnd(seed, k, 4) * 0.35)));
    }
}

/// Break off everything above a jagged line at height `h`.
pub fn snap_top(m: &mut Model, h: f32, amp: f32, seed: i32) {
    let lo = m.lo;
    let hi = m.hi();
    m.cut(&Jag { h, amp, seed, lo, hi });
}

/// Dark crack lines across a surface near `c`: a zig-zag of thin rods.
pub fn crack(m: &mut Model, c: V3, len: f32, seed: i32) {
    let mut p = c;
    for k in 0..4 {
        let q = [p[0] + (rnd(seed, k, 7) - 0.5) * len * 0.6, p[1] - len * 0.25, p[2] + (rnd(seed, k, 8) - 0.5) * 0.05];
        let rod = crate::vox::Rod { a: p, b: q, r: VOX * 0.7 };
        m.repaint(&rod, &|_, _| (crate::pal::IRON, -3));
        p = q;
    }
}

/// The model grid for an object of half-width `hw`, height `h`, half-depth `hd`,
/// with a margin for parts that stick out.
pub fn grid(hw: f32, h: f32, hd: f32) -> Model {
    Model::new([-hw - 0.1, 0.0, -hd - 0.1], [hw + 0.1, h + 0.1, hd + 0.1])
}
