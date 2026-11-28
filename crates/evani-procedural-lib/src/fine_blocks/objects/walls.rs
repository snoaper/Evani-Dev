//! Curtain walls: the pieces every wall in the courtyard is made of
//! (a wall body in cut stone, crenellations, arches, stairs, ivy, banners),
//! and the two wall objects of the north wall besides the tower and gate:
//! the arcade (open arches with the sea behind) and the keep door.
//!
//! Frame: metres, y up, ground y = 0, the wall's courtyard face toward +Z,
//! origin at the wall's left end on its courtyard face.

use super::market_stall::lantern;
use super::{no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Wall height to the wall walk, thickness, merlon size and spacing.
    pub const H: f32 = 5.5;
    pub const T: f32 = 1.8;
    pub const MERLON_W: f32 = 0.75;
    pub const MERLON_H: f32 = 0.8;
    pub const MERLON_STEP: f32 = 1.4;
    /// Stone block size on wall faces.
    pub const BLOCK_W: f32 = 0.5;
    pub const BLOCK_H: f32 = 0.3;
    /// Stairs: rise and run per step, flight depth.
    pub const RISE: f32 = 0.25;
    pub const RUN: f32 = 0.3;
    pub const FLIGHT: f32 = 1.2;
}

/// Wall stone paint with moss low down.
pub fn wall_paint(p: V3, n: V3) -> (Mat, i8) {
    let (m, b) = blocks(STONE, bp::BLOCK_W, bp::BLOCK_H)(p, n);
    if n[1] < 0.5 && p[1] < 0.35 && rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, 31) > 0.7 {
        return (MOSS, 0);
    }
    (m, b)
}

/// A straight wall body from x0 to x1, its face at z = 0, back at -T.
pub fn body(m: &mut Model, x0: f32, x1: f32, h: f32) {
    m.fill(&Cube::span([x0, 0.0, -bp::T], [x1, h, 0.0]), &wall_paint);
}

/// Crenellations along a wall top from x0 to x1 at height h, front parapet
/// at the face and a lower back parapet.
pub fn merlons(m: &mut Model, x0: f32, x1: f32, h: f32) {
    // A string course under the parapet.
    m.fill(&Cube::span([x0, h - 0.15, 0.0], [x1, h, 0.1]), &|_, n| (STONE, if n[1] > 0.5 { 1 } else { 0 }));
    let mut x = x0;
    while x + bp::MERLON_W <= x1 + 0.01 {
        m.fill(&Cube::span([x, h, -0.4], [x + bp::MERLON_W, h + bp::MERLON_H, 0.1]), &|p, n| {
            let (mm, b) = blocks(STONE, 0.6, 0.3)(p, n);
            (mm, b + if n[1] > 0.5 { 1 } else { 0 })
        });
        x += bp::MERLON_STEP;
    }
    // Low parapet between the merlons.
    m.fill(&Cube::span([x0, h, -0.4], [x1, h + 0.15, 0.1]), &wall_paint);
}

/// A round-headed opening cut through the wall (its sides span x0..x1,
/// springing at height `spring`), with a ring of lighter voussoirs.
pub fn arch(m: &mut Model, x0: f32, x1: f32, spring: f32, depth: (f32, f32)) {
    let r = (x1 - x0) / 2.0;
    let cx = (x0 + x1) / 2.0;
    m.cut(&Cube::span([x0, 0.0, depth.0], [x1, spring, depth.1]));
    m.cut(&Cyl::along_z([cx, spring, (depth.0 + depth.1) / 2.0], r, depth.1 - depth.0));
    let f = Frame::rot_x([cx, spring, -0.0], std::f32::consts::FRAC_PI_2);
    m.fill(&Clip { s: Ring { f, rr: r + 0.15, r: 0.15 }, lo: [cx - r - 0.4, spring, -0.1], hi: [cx + r + 0.4, spring + r + 0.5, 0.1] }, &|p, _| {
        let a = (p[1] - spring).atan2(p[0] - cx);
        (STONE, if ((a / 0.3).fract()).abs() < 0.15 { -1 } else { 1 })
    });
    // Jambs: lighter quoins up the sides.
    for x in [x0 - 0.15, x1] {
        m.fill(&Cube::span([x, 0.0, -0.05], [x + 0.15, spring, 0.1]), &|p, _| (STONE, if ((p[1] / 0.3).fract()) < 0.17 { -1 } else { 1 }));
    }
}

/// A flight of stone steps in front of a wall face, rising toward +x from
/// x0 (ground) by `steps` steps, with a solid stone side.
pub fn stairs(m: &mut Model, x0: f32, steps: usize, dir: f32) {
    for k in 0..steps {
        let y = (k + 1) as f32 * bp::RISE;
        let xa = x0 + dir * k as f32 * bp::RUN;
        let xb = xa + dir * bp::RUN;
        let (lo, hi) = if dir > 0.0 { (xa, xb) } else { (xb, xa) };
        m.fill(&Cube::span([lo, 0.0, 0.0], [hi, y, bp::FLIGHT]), &|p, n| {
            if n[1] > 0.5 {
                // Tread: a worn light edge at the nose.
                (STONE, if p[2] > bp::FLIGHT - 0.1 { 1 } else { 0 })
            } else {
                blocks(STONE, 0.6, bp::RISE)(p, n)
            }
        });
    }
}

/// Ivy climbing a wall face: a cluster of leafy blobs from (x, y) up.
pub fn ivy(m: &mut Model, x: f32, y: f32, z: f32, height: f32, seed: i32) {
    let mut k = 0;
    let mut yy = y;
    while yy < y + height {
        let dx = (rnd(seed, k, 1) - 0.5) * 0.6;
        let r = 0.18 + rnd(seed, k, 2) * 0.14;
        m.fill(&Blob::at([x + dx, yy, z + 0.03], [r, r * 0.9, 0.08]), &move |p, _| {
            let v = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, seed);
            (IVY, if v < 0.25 { -1 } else if v > 0.82 { 1 } else { 0 })
        });
        yy += 0.22;
        k += 1;
    }
    // A few trailing strands below.
    for s in 0..3 {
        let sx = x + (rnd(seed, s, 5) - 0.5) * 0.5;
        m.fill(&Rod { a: [sx, y, z + 0.04], b: [sx + 0.05, (y - 0.4 - rnd(seed, s, 6) * 0.5).max(0.05), z + 0.04], r: 0.04 }, &plain(IVY));
    }
}

/// A red banner with the crossed-swords crest hanging on a wall face.
pub fn banner(m: &mut Model, cx: f32, top: f32, z: f32, w: f32, h: f32) {
    let hw = w / 2.0;
    m.fill(&Rod { a: [cx - hw - 0.08, top, z + 0.05], b: [cx + hw + 0.08, top, z + 0.05], r: 0.04 }, &|_, _| (GOLD, 1));
    let bottom = top - h;
    m.fill(&Cube::span([cx - hw, bottom, z], [cx + hw, top, z + 0.05]), &move |p, _| {
        let u = (p[0] - cx) / hw;
        let v = (p[1] - bottom) / h;
        let d1 = (u - (v * 1.6 - 0.95)).abs();
        let d2 = (u + (v * 1.6 - 0.95)).abs();
        let sword = (d1 < 0.14 || d2 < 0.14) && v > 0.28 && v < 0.85;
        let hilt = (v - 0.36).abs() < 0.04 && u.abs() < 0.45;
        if sword || hilt {
            (CREAM, 1)
        } else if u.abs() > 0.84 || v > 0.95 {
            (GOLD, 0)
        } else {
            (RED, 0)
        }
    });
    // Swallow-tail notch.
    m.cut(&Cube { f: Frame::rot_z([cx, bottom - 0.02, z + 0.025], std::f32::consts::FRAC_PI_4), h: [w * 0.22, w * 0.22, 0.05], r: 0.0 });
}

/// A wall lantern on an iron bracket.
pub fn wall_lantern(m: &mut Model, x: f32, y: f32, z: f32) {
    m.fill(&Cube::span([x - 0.03, y + 0.1, z], [x + 0.03, y + 0.15, z + 0.3]), &plain(IRON));
    lantern(m, [x, y - 0.1, z + 0.25]);
}

/// A plain curtain wall of length `l` with crenellations and ivy.
pub fn plain_wall(l: f32) -> Model {
    let mut m = Model::new([-0.1, 0.0, -bp::T - 0.6], [l + 0.1, bp::H + bp::MERLON_H + 0.2, 0.6]);
    m.part("A01");
    body(&mut m, 0.0, l, bp::H);
    merlons(&mut m, 0.0, l, bp::H);
    ivy(&mut m, l * 0.5, 1.0, 0.0, 2.4, 51);
    wall_lantern(&mut m, l * 0.25, 2.6, 0.0);
    m
}

// ---------- the arcade ----------

pub const ARCADE_PLAN: &[PlanRow] = &[("A01", "wall body", 1), ("A02", "crenellations", 2), ("B01", "arches", 2), ("C01", "banners and ivy", 3)];

/// Length of the arcade wall, metres.
pub const ARCADE_L: f32 = 16.8;

pub fn arcade(_s: State, only: Option<&'static str>) -> Model {
    let l = ARCADE_L;
    let mut m = Model::new([-0.1, 0.0, -bp::T - 0.6], [l + 0.1, bp::H + bp::MERLON_H + 0.2, 1.0]);
    m.only = only;
    m.part("A01");
    body(&mut m, 0.0, l, bp::H);
    m.part("A02");
    merlons(&mut m, 0.0, l, bp::H);
    m.part("B01");
    // Five open arches, piers between them.
    let n = 5;
    let pier = 1.0;
    let span = (l - pier * (n + 1) as f32) / n as f32;
    let cuts = |m: &mut Model| {
        for k in 0..n {
            let x0 = pier + k as f32 * (span + pier);
            arch(m, x0, x0 + span, 2.7, (-bp::T - 0.1, 0.1));
        }
    };
    cuts(&mut m);
    m.part("C01");
    for k in [1, 3] {
        let cx = pier * 0.5 + k as f32 * (span + pier) + span + pier * 0.5;
        banner(&mut m, cx, bp::H - 0.25, 0.1, 0.8, 2.0);
    }
    ivy(&mut m, 0.6, 1.2, 0.0, 2.2, 7);
    ivy(&mut m, l - 0.5, 0.8, 0.0, 2.8, 8);
    ivy(&mut m, l * 0.5, 2.6, 0.0, 1.2, 9);
    m
}

pub fn arcade_def() -> Def {
    Def { id: "wall-arcade", name: "Arcade curtain wall", tms: false, breakable: false, footprint: [ARCADE_L, bp::T], hp: 0, plan: ARCADE_PLAN, build: arcade, debris: no_debris }
}

// ---------- the keep door ----------

pub const KEEP_PLAN: &[PlanRow] = &[
    ("A01", "keep front", 1),
    ("A02", "crenellations", 2),
    ("B01", "lit doorway", 2),
    ("B02", "twin stairs", 3),
    ("C01", "banners, lanterns, ivy", 4),
];

pub const KEEP_L: f32 = 12.0;
pub const KEEP_H: f32 = 7.2;

pub fn keep(_s: State, only: Option<&'static str>) -> Model {
    let l = KEEP_L;
    let mut m = Model::new([-0.1, 0.0, -bp::T - 0.6], [l + 0.1, KEEP_H + bp::MERLON_H + 0.2, bp::FLIGHT + 0.3]);
    m.only = only;
    m.part("A01");
    body(&mut m, 0.0, l, KEEP_H);
    // A raised landing in front of the door, reached by stairs on both sides.
    let (d0, d1) = (l / 2.0 - 1.6, l / 2.0 + 1.6);
    m.fill(&Cube::span([d0 - 0.4, 0.0, 0.0], [d1 + 0.4, 1.0, bp::FLIGHT]), &|p, n| {
        if n[1] > 0.5 {
            (COBBLE, if ((p[0] / 0.3).floor() as i32 + (p[2] / 0.3).floor() as i32) & 1 == 0 { 0 } else { 1 })
        } else {
            blocks(STONE, 0.6, 0.25)(p, n)
        }
    });
    m.part("A02");
    merlons(&mut m, 0.0, l, KEEP_H);
    m.part("B01");
    // The doorway: an arch with warm light inside and an open door leaf.
    let (x0, x1) = (l / 2.0 - 0.9, l / 2.0 + 0.9);
    arch(&mut m, x0, x1, 2.6, (-0.6, 0.1));
    m.fill(&Cube::span([x0, 1.0, -0.6], [x1, 3.6, -0.5]), &|p, _| (LANTERN, if p[1] < 1.8 { 1 } else { 0 }));
    m.fill(&Cube::span([x0 + 0.05, 1.0, -0.5], [x0 + 0.15, 3.3, 0.2]), &planks(DARKWOOD, 0.2, 2));
    m.part("B02");
    stairs(&mut m, d0 - 0.4 - 4.0 * bp::RUN, 4, 1.0);
    stairs(&mut m, d1 + 0.4 + 4.0 * bp::RUN, 4, -1.0);
    m.part("C01");
    banner(&mut m, l / 2.0 - 3.2, KEEP_H - 0.3, 0.1, 1.0, 2.6);
    banner(&mut m, l / 2.0 + 3.2, KEEP_H - 0.3, 0.1, 1.0, 2.6);
    wall_lantern(&mut m, x0 - 0.6, 2.6, 0.1);
    wall_lantern(&mut m, x1 + 0.6, 2.6, 0.1);
    ivy(&mut m, 0.7, 1.5, 0.0, 3.0, 21);
    ivy(&mut m, l - 1.2, 2.4, 0.0, 2.4, 22);
    m
}

pub fn keep_def() -> Def {
    Def { id: "keep-door", name: "Keep door and twin stairs", tms: false, breakable: false, footprint: [KEEP_L, bp::T + bp::FLIGHT], hp: 0, plan: KEEP_PLAN, build: keep, debris: no_debris }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_have_no_stray_specks() {
        for d in [arcade_def(), keep_def()] {
            let m = (d.build)(State::Intact, None);
            assert!(m.count() > 1000);
            assert!(m.floating_specks() < 20, "{}: {}", d.id, m.floating_specks());
        }
    }

    #[test]
    fn arches_open_right_through_the_arcade() {
        let m = arcade(State::Intact, Some("A01"));
        // Rebuilt whole, the arch gaps are empty at mid-height through the wall.
        let whole = arcade(State::Intact, None);
        let _ = m;
        let span = (ARCADE_L - 6.0) / 5.0;
        let x = 1.0 + span / 2.0;
        let i = ((x - whole.lo[0]) / VOX) as i32;
        let j = (1.0 / VOX) as i32;
        let k = ((-0.6 - whole.lo[2]) / VOX) as i32;
        assert!(!whole.filled(i, j, k));
    }
}
