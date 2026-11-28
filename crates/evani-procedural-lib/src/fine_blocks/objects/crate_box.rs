//! Courtyard supply crate (TMS hero prop, breakable).
//!
//! Frame: metres, y up, ground y = 0, front +Z, origin at the footprint centre.
//! Reference sheet: work/crate-build/ref/sheet.png (views agree: 0.9 x 0.8 x 0.8 m).

use super::{bite, crack, grid, snap_top, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

/// Blueprint: numbers only, every part samples these. Every thickness is a
/// whole number of voxels (0.05 m = one art pixel), so no part falls between them.
pub mod bp {
    /// Width (x), depth (z), height (y), metres. Scale from the sheet's 0.9 m width.
    pub const W: f32 = 0.9;
    pub const D: f32 = 0.8;
    pub const H: f32 = 0.8;
    /// Corner post section.
    pub const POST: f32 = 0.1;
    /// Plank height (4 px with a 1 px gap) and board thickness.
    pub const PLANK: f32 = 0.2;
    pub const BOARD: f32 = 0.05;
    /// Cross-brace width and how far it stands proud of the boards.
    pub const BRACE: f32 = 0.1;
    pub const BRACE_T: f32 = 0.05;
    /// Lid batten width and its inset from the sides.
    pub const BATTEN: f32 = 0.1;
    pub const BATTEN_INSET: f32 = 0.2;
    /// Iron corner cap edge and how far it stands proud.
    pub const CAP: f32 = 0.15;
    pub const PROUD: f32 = 0.05;
    /// Bounding radius.
    pub const RADIUS: f32 = 0.65;
    // Creases: every joint is square (a crate); the caps are slightly rounded.
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "corner posts", 1),
    ("B01", "side planks", 2),
    ("B02", "cross braces", 3),
    ("C01", "lid planks", 4),
    ("C02", "lid battens", 4),
    ("D01", "iron corner caps", 5),
];

fn a01_posts(m: &mut Model) {
    m.part("A01");
    let (hw, hd, p) = (bp::W / 2.0, bp::D / 2.0, bp::POST);
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            let x0 = if sx > 0.0 { hw - p } else { -hw };
            let z0 = if sz > 0.0 { hd - p } else { -hd };
            m.fill(&Cube::span([x0, 0.0, z0], [x0 + p, bp::H, z0 + p]), &planks(TIMBER, 0.5, 1));
        }
    }
}

fn b01_planks(m: &mut Model) {
    m.part("B01");
    let (hw, hd, p, b) = (bp::W / 2.0, bp::D / 2.0, bp::POST, bp::BOARD);
    let paint = planks(TIMBER, bp::PLANK, 1);
    m.fill(&Cube::span([-hw + p, 0.0, hd - b], [hw - p, bp::H - b, hd]), &paint);
    m.fill(&Cube::span([-hw + p, 0.0, -hd], [hw - p, bp::H - b, -hd + b]), &paint);
    m.fill(&Cube::span([hw - b, 0.0, -hd + p], [hw, bp::H - b, hd - p]), &paint);
    m.fill(&Cube::span([-hw, 0.0, -hd + p], [-hw + b, bp::H - b, hd - p]), &paint);
    // The floor boards (seen once the crate is smashed open).
    m.fill(&Cube::span([-hw + b, 0.0, -hd + b], [hw - b, b, hd - b]), &|p, n| {
        let (mm, bb) = planks(DARKWOOD, bp::PLANK, 0)(p, n);
        (mm, bb)
    });
}

/// One diagonal brace, as a run of voxel-thick rods between two corners.
fn brace(m: &mut Model, a: V3, b: V3) {
    m.fill(&Rod { a, b, r: bp::BRACE / 2.0 }, &|p, n| {
        let (mm, bias) = speckle(TIMBER, 0.25)(p, n);
        (mm, bias + 1)
    });
}

fn b02_braces(m: &mut Model) {
    m.part("B02");
    let (hw, hd, p, t) = (bp::W / 2.0, bp::D / 2.0, bp::POST, bp::BRACE_T);
    let (y0, y1) = (p, bp::H - p);
    // Front and back: an X, standing one voxel proud of the boards.
    for z in [hd + t / 2.0, -hd - t / 2.0] {
        let (x0, x1) = (-hw + p, hw - p);
        brace(m, [x0, y0, z], [x1, y1, z]);
        brace(m, [x0, y1, z], [x1, y0, z]);
    }
    // Sides: an X across the depth.
    for x in [hw + t / 2.0, -hw - t / 2.0] {
        let (z0, z1) = (-hd + p, hd - p);
        brace(m, [x, y0, z0], [x, y1, z1]);
        brace(m, [x, y1, z0], [x, y0, z1]);
    }
    // Keep the rods one voxel thick: trim what bulges into or past the board.
    m.cut(&Cube::span([-hw - 0.2, 0.0, hd + t], [hw + 0.2, bp::H + 0.2, hd + 0.3]));
    m.cut(&Cube::span([-hw - 0.2, 0.0, -hd - 0.3], [hw + 0.2, bp::H + 0.2, -hd - t]));
    m.cut(&Cube::span([hw + t, 0.0, -hd - 0.2], [hw + 0.3, bp::H + 0.2, hd + 0.2]));
    m.cut(&Cube::span([-hw - 0.3, 0.0, -hd - 0.2], [-hw - t, bp::H + 0.2, hd + 0.2]));
}

fn c01_lid(m: &mut Model) {
    m.part("C01");
    let (hw, hd) = (bp::W / 2.0, bp::D / 2.0);
    m.fill(&Cube::span([-hw, bp::H - bp::BOARD, -hd], [hw, bp::H, hd]), &planks(TIMBER, bp::PLANK, 2));
}

fn c02_battens(m: &mut Model) {
    m.part("C02");
    let hd = bp::D / 2.0;
    for x in [-bp::W / 2.0 + bp::BATTEN_INSET, bp::W / 2.0 - bp::BATTEN_INSET] {
        m.fill(&Cube::span([x - bp::BATTEN / 2.0, bp::H, -hd + 0.05], [x + bp::BATTEN / 2.0, bp::H + bp::BOARD, hd - 0.05]), &|p, _| {
            // Two nail heads per batten.
            let nail = (p[2].abs() - (hd - 0.125)).abs() < VOX * 0.6;
            (if nail { IRON } else { TIMBER }, 1)
        });
    }
}

fn d01_caps(m: &mut Model) {
    m.part("D01");
    let (c, pr) = (bp::CAP, bp::PROUD);
    let (hw, hd) = (bp::W / 2.0 + pr, bp::D / 2.0 + pr);
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            for y in [0.0, bp::H - c + pr] {
                let lo = [if sx > 0.0 { hw - c } else { -hw }, y, if sz > 0.0 { hd - c } else { -hd }];
                m.fill(&Cube::span(lo, [lo[0] + c, y + c, lo[2] + c]), &|p, n| {
                    // A bright rivet at the middle of each face.
                    let r = [p[0] - lo[0] - c / 2.0, p[1] - y - c / 2.0, p[2] - lo[2] - c / 2.0];
                    let fd = if n[2].abs() > 0.6 { r[0].abs().max(r[1].abs()) } else if n[0].abs() > 0.6 { r[2].abs().max(r[1].abs()) } else { r[0].abs().max(r[2].abs()) };
                    (IRON, if fd < VOX * 0.6 { 2 } else { 0 })
                });
            }
        }
    }
}

pub fn build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(bp::W / 2.0 + 0.4, bp::H + 0.1, bp::D / 2.0 + 0.4);
    m.only = only;
    a01_posts(&mut m);
    b01_planks(&mut m);
    b02_braces(&mut m);
    c01_lid(&mut m);
    c02_battens(&mut m);
    d01_caps(&mut m);
    match state {
        State::Intact => {}
        State::Damaged => {
            // A bite out of the top front-left corner (cap gone), a split
            // front brace, cracks on the right side.
            bite(&mut m, [-bp::W / 2.0 + 0.08, bp::H - 0.05, bp::D / 2.0 - 0.05], 0.2, 11);
            m.cut(&Cube::span([0.05, 0.25, bp::D / 2.0 - 0.02], [0.16, 0.42, bp::D / 2.0 + 0.05]));
            crack(&mut m, [0.2, 0.6, bp::D / 2.0], 0.4, 3);
            crack(&mut m, [bp::W / 2.0, 0.55, 0.1], 0.35, 4);
        }
        State::Broken => {
            snap_top(&mut m, 0.26, 0.12, 21);
            bite(&mut m, [0.2, 0.2, bp::D / 2.0], 0.22, 5);
            // Loose planks lying on the ground beside the wreck.
            m.part("X01");
            let f = Frame::rot_y([-0.05, bp::BOARD / 2.0, 0.6], 0.35);
            m.fill(&Cube { f, h: [0.38, bp::BOARD / 2.0, 0.08], r: 0.0 }, &planks(TIMBER, 1.0, 0));
            let f2 = Frame::rot_y([0.6, bp::BOARD / 2.0, 0.2], -1.1);
            m.fill(&Cube { f: f2, h: [0.3, bp::BOARD / 2.0, 0.08], r: 0.0 }, &planks(TIMBER, 1.0, 0));
        }
    }
    m
}

/// Debris: plank shards, a corner post stub, an iron cap.
pub fn debris() -> Vec<(&'static str, Model)> {
    let mut out = Vec::new();
    let mut a = Model::new([-0.3, 0.0, -0.15], [0.3, 0.2, 0.15]);
    a.part("plank");
    a.fill(&Cube { f: Frame::rot_y([0.0, 0.025, 0.0], 0.4), h: [0.24, 0.026, 0.06], r: 0.0 }, &planks(TIMBER, 1.0, 0));
    out.push(("plank", a));
    let mut b = Model::new([-0.2, 0.0, -0.2], [0.2, 0.3, 0.2]);
    b.part("splinters");
    for k in 0..3 {
        let ang = k as f32 * 2.1;
        b.fill(&Cube { f: Frame::rot_y([0.07 * ang.cos(), 0.025 + 0.05 * k as f32, 0.07 * ang.sin()], ang), h: [0.12, 0.026, 0.035], r: 0.0 }, &speckle(TIMBER, 0.4));
    }
    out.push(("splinters", b));
    let mut c = Model::new([-0.15, 0.0, -0.15], [0.15, 0.2, 0.15]);
    c.part("cap");
    c.fill(&Cube::span([-0.055, 0.0, -0.055], [0.055, 0.08, 0.055]).round(0.01), &plain(IRON));
    out.push(("iron-cap", c));
    let mut d = Model::new([-0.2, 0.0, -0.35], [0.2, 0.2, 0.35]);
    d.part("post");
    d.fill(&Cube { f: Frame::rot_y([0.0, 0.05, 0.0], 0.9), h: [0.05, 0.05, 0.25], r: 0.0 }, &planks(TIMBER, 0.5, 2));
    out.push(("post", d));
    out
}

pub fn def() -> Def {
    Def {
        id: "crate",
        name: "Courtyard supply crate",
        tms: true,
        breakable: true,
        footprint: [bp::W, bp::D],
        hp: 30,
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
        let m = build(State::Intact, None);
        let (lo, hi) = m.filled_bounds().unwrap();
        // Caps and braces stand one voxel proud each side; battens one voxel above the lid.
        assert!((hi[0] - lo[0] - (bp::W + 2.0 * bp::PROUD)).abs() <= 0.051, "{}", hi[0] - lo[0]);
        assert!((hi[1] - (bp::H + bp::BOARD)).abs() <= 0.051, "{}", hi[1]);
        assert!(lo[1].abs() < 1e-3);
    }

    #[test]
    fn states_lose_material_in_order() {
        let a = build(State::Intact, None).count();
        let b = build(State::Damaged, None).count();
        let c = build(State::Broken, None).count();
        assert!(a > b && b > c, "{a} {b} {c}");
    }
}
