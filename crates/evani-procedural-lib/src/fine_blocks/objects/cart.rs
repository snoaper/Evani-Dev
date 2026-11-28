//! Covered market cart (TMS hero prop, breakable).
//!
//! Frame: metres, y up, ground y = 0, front +Z (toward the camera), origin at
//! the footprint centre. The cart's long axis runs along x (its shafts point
//! to +x), so the game camera sees it side-on like the reference picture.
//! Reference sheet: work/cart-build/ref/sheet.png.

use super::{bite, crack, grid, snap_top, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;
use std::f32::consts::FRAC_PI_2;

pub mod bp {
    /// Bed length (x) and width (z), bed top height (scale from the sheet's 1.2 m width).
    pub const BED_L: f32 = 1.5;
    pub const BED_W: f32 = 1.0;
    pub const BED_Y: f32 = 0.6;
    pub const BOARD_H: f32 = 0.2;
    /// Wheels: radius, rim thickness (z), axle x position, spokes.
    pub const WHEEL_R: f32 = 0.45;
    pub const WHEEL_T: f32 = 0.1;
    pub const AXLE_X: f32 = -0.05;
    pub const SPOKES: usize = 8;
    /// Shafts reach this far past the bed front, ending this high.
    pub const SHAFT_L: f32 = 0.8;
    pub const SHAFT_END_Y: f32 = 0.35;
    /// Cover: a half-round of this radius on the side boards.
    pub const COVER_R: f32 = 0.55;
    pub const HOOPS: [f32; 4] = [-0.6, -0.2, 0.2, 0.6];
    pub const RADIUS: f32 = 1.3;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "plank bed", 1),
    ("A02", "side boards", 2),
    ("A03", "pull shafts", 2),
    ("B01", "wheels and axle", 3),
    ("C01", "cover hoops", 4),
    ("C02", "canvas cover", 5),
    ("C03", "front leg", 3),
    ("C04", "rope tie", 6),
];

fn top() -> f32 {
    bp::BED_Y + bp::BOARD_H
}

fn a01_bed(m: &mut Model) {
    m.part("A01");
    let (hl, hw) = (bp::BED_L / 2.0, bp::BED_W / 2.0);
    m.fill(&Cube::span([-hl, bp::BED_Y - 0.1, -hw], [hl, bp::BED_Y, hw]), &planks(TIMBER, 0.2, 0));
    // Two runners under the bed.
    for z in [-hw + 0.1, hw - 0.15] {
        m.fill(&Cube::span([-hl, bp::BED_Y - 0.2, z], [hl, bp::BED_Y - 0.1, z + 0.05]), &plain(DARKWOOD));
    }
}

fn a02_boards(m: &mut Model) {
    m.part("A02");
    let (hl, hw) = (bp::BED_L / 2.0, bp::BED_W / 2.0);
    let p = planks(TIMBER, 0.1, 1);
    m.fill(&Cube::span([-hl, bp::BED_Y, hw - 0.05], [hl, top(), hw]), &p);
    m.fill(&Cube::span([-hl, bp::BED_Y, -hw], [hl, top(), -hw + 0.05]), &p);
    m.fill(&Cube::span([-hl, bp::BED_Y, -hw], [-hl + 0.05, top(), hw]), &p);
    m.fill(&Cube::span([hl - 0.05, bp::BED_Y, -hw], [hl, top(), hw]), &p);
    // Corner stakes.
    for x in [-hl, hl - 0.1] {
        for z in [-hw, hw - 0.1] {
            m.fill(&Cube::span([x, bp::BED_Y - 0.1, z], [x + 0.1, top() + 0.1, z + 0.1]), &plain(DARKWOOD));
        }
    }
}

fn a03_shafts(m: &mut Model) {
    m.part("A03");
    let hl = bp::BED_L / 2.0;
    for z in [-0.3, 0.3] {
        m.fill(&Rod { a: [-hl + 0.2, bp::BED_Y - 0.15, z], b: [hl + bp::SHAFT_L, bp::SHAFT_END_Y, z], r: 0.05 }, &speckle(DARKWOOD, 0.3));
    }
    // A crossbar between the shaft ends.
    m.fill(&Rod { a: [hl + bp::SHAFT_L - 0.1, bp::SHAFT_END_Y + 0.03, -0.3], b: [hl + bp::SHAFT_L - 0.1, bp::SHAFT_END_Y + 0.03, 0.3], r: 0.04 }, &plain(DARKWOOD));
}

/// One spoked wheel in the x-y plane at depth z.
pub fn wheel(m: &mut Model, c: V3) {
    let f = Frame::rot_x(c, FRAC_PI_2);
    m.fill(&Ring { f, rr: bp::WHEEL_R - 0.05, r: 0.05 }, &|p, _| {
        let ang = (p[1] - c[1]).atan2(p[0] - c[0]);
        (TIMBER, if (ang * 4.0).sin() > 0.7 { 1 } else { 0 })
    });
    // The iron tyre on the outside of the rim.
    m.fill(&Clip { s: Ring { f, rr: bp::WHEEL_R, r: 0.03 }, lo: [c[0] - 1.0, c[1] - 1.0, c[2] - 0.03], hi: [c[0] + 1.0, c[1] + 1.0, c[2] + 0.03] }, &plain(IRON));
    for k in 0..bp::SPOKES {
        let a = k as f32 / bp::SPOKES as f32 * std::f32::consts::TAU;
        let e = [c[0] + a.cos() * (bp::WHEEL_R - 0.08), c[1] + a.sin() * (bp::WHEEL_R - 0.08), c[2]];
        m.fill(&Rod { a: c, b: e, r: 0.03 }, &plain(TIMBER));
    }
    m.fill(&Cyl::along_z(c, 0.09, bp::WHEEL_T + 0.05), &|_, _| (DARKWOOD, 0));
}

fn b01_wheels(m: &mut Model) {
    m.part("B01");
    let z = bp::BED_W / 2.0 + bp::WHEEL_T;
    for s in [-1.0, 1.0] {
        wheel(m, [bp::AXLE_X, bp::WHEEL_R, s * z]);
    }
    m.fill(&Cyl::along_z([bp::AXLE_X, bp::WHEEL_R, 0.0], 0.05, 2.0 * z), &plain(IRON));
}

fn c01_hoops(m: &mut Model) {
    m.part("C01");
    for x in bp::HOOPS {
        let f = Frame::rot_z([x, top(), 0.0], FRAC_PI_2);
        m.fill(&Clip { s: Ring { f, rr: bp::COVER_R + 0.03, r: 0.035 }, lo: [x - 0.1, top(), -1.0], hi: [x + 0.1, 3.0, 1.0] }, &plain(DARKWOOD));
    }
}

fn c02_cover(m: &mut Model) {
    m.part("C02");
    let c = [0.0, top(), 0.0];
    let s = Clip { s: Cyl::along_x(c, bp::COVER_R, bp::BED_L - 0.1), lo: [-1.0, top(), -1.0], hi: [1.0, 3.0, 1.0] };
    m.fill(&s, &|p, _| {
        // Soft folds along the canvas between the hoops.
        let f = ((p[0] * 7.0).sin() * 0.5 + 0.5) > 0.82;
        (CREAM, if f { -1 } else { 0 })
    });
}

fn c03_leg(m: &mut Model) {
    m.part("C03");
    let hl = bp::BED_L / 2.0;
    m.fill(&Rod { a: [hl - 0.1, bp::BED_Y - 0.15, 0.0], b: [hl + 0.05, 0.03, 0.0], r: 0.04 }, &plain(DARKWOOD));
}

fn c04_rope(m: &mut Model) {
    m.part("C04");
    let (hl, hw) = (bp::BED_L / 2.0 - 0.05, bp::BED_W / 2.0 + 0.03);
    for z in [-hw, hw] {
        m.fill(&Rod { a: [-hl, top() + 0.03, z], b: [hl, top() + 0.03, z], r: 0.03 }, &plain(ROPE));
        // Lashings over the cover.
        for x in [-0.4, 0.4] {
            m.fill(&Rod { a: [x, top() + 0.03, z], b: [x + 0.08 * z.signum(), top() + 0.35, z * 0.75], r: 0.025 }, &plain(ROPE));
        }
    }
}

pub fn build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(bp::BED_L / 2.0 + bp::SHAFT_L + 0.3, top() + bp::COVER_R + 0.15, bp::BED_W / 2.0 + bp::WHEEL_T + 0.8);
    m.only = only;
    a01_bed(&mut m);
    a02_boards(&mut m);
    a03_shafts(&mut m);
    b01_wheels(&mut m);
    c01_hoops(&mut m);
    c02_cover(&mut m);
    c03_leg(&mut m);
    c04_rope(&mut m);
    match state {
        State::Intact => {}
        State::Damaged => {
            // The canvas ripped open, a side board split, a spoke gone.
            bite(&mut m, [0.25, top() + 0.45, 0.25], 0.28, 71);
            bite(&mut m, [-0.5, bp::BED_Y + 0.12, bp::BED_W / 2.0], 0.15, 72);
            crack(&mut m, [0.4, top() - 0.02, bp::BED_W / 2.0], 0.25, 14);
            m.cut(&Rod { a: [bp::AXLE_X + 0.1, bp::WHEEL_R + 0.1, 0.6], b: [bp::AXLE_X + 0.3, bp::WHEEL_R + 0.3, 0.6], r: 0.05 });
        }
        State::Broken => {
            // Cover and boards gone, the near wheel off and lying flat.
            snap_top(&mut m, bp::BED_Y + 0.05, 0.1, 81);
            m.cut(&Cube::span([-1.0, 0.0, bp::BED_W / 2.0 + 0.02], [1.0, 1.2, bp::BED_W / 2.0 + 0.3]));
            bite(&mut m, [0.4, bp::BED_Y, 0.2], 0.25, 82);
            m.part("X01");
            let c = [-0.55, 0.05, 1.05];
            m.fill(&Ring { f: Frame::at(c), rr: bp::WHEEL_R - 0.05, r: 0.05 }, &plain(TIMBER));
            for k in 0..bp::SPOKES {
                let a = k as f32 / bp::SPOKES as f32 * std::f32::consts::TAU;
                m.fill(&Rod { a: c, b: [c[0] + a.cos() * 0.37, c[1], c[2] + a.sin() * 0.37], r: 0.03 }, &plain(TIMBER));
            }
            m.fill(&Blob::at([0.6, 0.05, 0.9], [0.35, 0.06, 0.2]), &plain(CREAM));
        }
    }
    m
}

pub fn debris() -> Vec<(&'static str, Model)> {
    let mut out = Vec::new();
    let mut a = Model::new([-0.6, 0.0, -0.6], [0.6, 0.2, 0.6]);
    a.part("wheel");
    let c = [0.0, 0.05, 0.0];
    a.fill(&Ring { f: Frame::at(c), rr: 0.4, r: 0.05 }, &plain(TIMBER));
    for k in 0..bp::SPOKES {
        let ang = k as f32 / bp::SPOKES as f32 * std::f32::consts::TAU;
        a.fill(&Rod { a: c, b: [ang.cos() * 0.37, 0.05, ang.sin() * 0.37], r: 0.03 }, &plain(TIMBER));
    }
    out.push(("wheel", a));
    let mut b = Model::new([-0.5, 0.0, -0.4], [0.5, 0.2, 0.4]);
    b.part("canvas");
    b.fill(&Blob::at([0.0, 0.0, 0.0], [0.35, 0.07, 0.22]), &|p, _| (CREAM, if (p[0] * 12.0).sin() > 0.6 { -1 } else { 0 }));
    out.push(("canvas", b));
    let mut d = Model::new([-0.6, 0.0, -0.3], [0.6, 0.2, 0.3]);
    d.part("board");
    d.fill(&Cube { f: Frame::rot_y([0.0, 0.025, 0.0], -0.3), h: [0.45, 0.026, 0.1], r: 0.0 }, &planks(TIMBER, 1.0, 0));
    out.push(("board", d));
    out
}

pub fn def() -> Def {
    Def {
        id: "cart",
        name: "Covered market cart",
        tms: true,
        breakable: true,
        footprint: [bp::BED_L + bp::SHAFT_L, bp::BED_W + 2.0 * bp::WHEEL_T],
        hp: 70,
        plan: PLAN,
        build,
        debris,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_draws_something() {
        for (code, _, _) in PLAN {
            assert!(build(State::Intact, Some(code)).count() > 0, "{code}");
        }
    }

    #[test]
    fn key_lengths_equal_the_blueprint() {
        let (lo, hi) = build(State::Intact, Some("B01")).filled_bounds().unwrap();
        assert!((hi[1] - 2.0 * bp::WHEEL_R).abs() <= 0.06, "{}", hi[1]);
        assert!(lo[1] <= 0.03);
    }

    #[test]
    fn states_lose_material_in_order() {
        let a = build(State::Intact, None).count();
        let b = build(State::Damaged, None).count();
        let c = build(State::Broken, None).count();
        assert!(a > b && b > c, "{a} {b} {c}");
    }
}
