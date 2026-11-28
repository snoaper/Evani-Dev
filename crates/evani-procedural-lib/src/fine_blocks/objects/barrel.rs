//! Harbour ale barrel (TMS hero prop, breakable).
//!
//! Frame: metres, y up, ground y = 0, front +Z, origin at the footprint centre.
//! Reference sheet: work/barrel-build/ref/sheet.png.

use super::{bite, crack, grid, snap_top, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Height, belly radius, end radius (scale from the sheet's 0.85 m height).
    pub const H: f32 = 0.85;
    pub const R_BELLY: f32 = 0.3;
    pub const R_END: f32 = 0.25;
    /// Stave width as an angle (radians): about 4 px at the belly.
    pub const STAVE: f32 = 0.38;
    /// The head sits this far below the chime rim.
    pub const CHIME: f32 = 0.05;
    /// Hoops: (bottom, top) heights, and how far they stand proud.
    pub const HOOP_LOW: (f32, f32) = (0.1, 0.2);
    pub const HOOP_HIGH: (f32, f32) = (0.65, 0.75);
    pub const HOOP_BELLY: (f32, f32) = (0.4, 0.5);
    pub const PROUD: f32 = 0.05;
    pub const RADIUS: f32 = 0.45;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "staves", 1),
    ("A02", "top head", 2),
    ("A03", "bottom head", 2),
    ("B01", "end hoops", 3),
    ("B02", "belly hoop", 3),
    ("C01", "bung plug", 4),
];

/// The barrel's profile: radius at height y (a smooth belly).
pub fn r_at(y: f32) -> f32 {
    let t = (y / bp::H - 0.5) * 2.0;
    bp::R_END + (bp::R_BELLY - bp::R_END) * (1.0 - t * t)
}

fn profile(extra: f32, y0: f32, y1: f32) -> Vec<(f32, f32)> {
    let mut v = Vec::new();
    let steps = 12;
    for i in 0..=steps {
        let y = y0 + (y1 - y0) * i as f32 / steps as f32;
        v.push((y, r_at(y) + extra));
    }
    v
}

fn stave_paint(p: V3, _n: V3) -> (Mat, i8) {
    let ang = p[2].atan2(p[0]) + std::f32::consts::PI;
    let k = (ang / bp::STAVE).floor();
    let f = ang / bp::STAVE - k;
    if f < 0.13 {
        return (TIMBER, -2);
    }
    let b = match hash(k as i32, 7, 1) % 4 {
        0 => -1,
        1 => 1,
        _ => 0,
    };
    (TIMBER, b)
}

fn a01_staves(m: &mut Model) {
    m.part("A01");
    m.fill(&Lathe::up([0.0, 0.0, 0.0], &profile(0.0, 0.0, bp::H)), &stave_paint);
    // Hollow the ends down to the heads, leaving the chime rims.
    m.cut(&Cyl::up([0.0, bp::H - bp::CHIME, 0.0], bp::R_END - 0.05, bp::CHIME + 0.1));
}

fn a02_top(m: &mut Model) {
    m.part("A02");
    m.fill(&Cyl::up([0.0, bp::H - bp::CHIME - 0.05, 0.0], bp::R_END - 0.05, 0.05), &planks(TIMBER, 0.15, 0));
}

fn a03_bottom(m: &mut Model) {
    m.part("A03");
    m.fill(&Cyl::up([0.0, 0.0, 0.0], bp::R_END - 0.05, 0.05), &planks(DARKWOOD, 0.15, 0));
}

fn hoop(m: &mut Model, (y0, y1): (f32, f32)) {
    let prof = vec![(y0, r_at(y0) + bp::PROUD), (y1, r_at(y1) + bp::PROUD)];
    m.fill(&Lathe::up([0.0, 0.0, 0.0], &prof), &|p, _| (IRON, if (p[1] - y1).abs() < VOX { 1 } else { 0 }));
    m.cut(&Cyl::up([0.0, y0 - 0.01, 0.0], r_at(y0.min(y1)) - 0.1, y1 - y0 + 0.02));
}

fn b01_end_hoops(m: &mut Model) {
    m.part("B01");
    hoop(m, bp::HOOP_LOW);
    hoop(m, bp::HOOP_HIGH);
}

fn b02_belly_hoop(m: &mut Model) {
    m.part("B02");
    hoop(m, bp::HOOP_BELLY);
}

fn c01_bung(m: &mut Model) {
    m.part("C01");
    m.fill(&Cyl::up([0.08, bp::H - bp::CHIME - 0.05, 0.06], 0.05, 0.05), &|_, _| (DARKWOOD, -1));
}

pub fn build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(bp::R_BELLY + 0.5, bp::H + 0.1, bp::R_BELLY + 0.5);
    m.only = only;
    a01_staves(&mut m);
    a02_top(&mut m);
    a03_bottom(&mut m);
    b01_end_hoops(&mut m);
    b02_belly_hoop(&mut m);
    c01_bung(&mut m);
    match state {
        State::Intact => {}
        State::Damaged => {
            // A stave stove in at the front left, the top hoop slipped, cracks.
            bite(&mut m, [-0.15, 0.55, 0.25], 0.18, 31);
            m.cut(&Cube::span([0.0, bp::HOOP_HIGH.0 - 0.01, 0.0], [0.5, bp::HOOP_HIGH.1 + 0.01, 0.5]));
            m.fill(&Lathe::up([0.0, 0.0, 0.0], &profile(0.0, 0.6, bp::HOOP_HIGH.1 + 0.02)), &stave_paint);
            crack(&mut m, [0.12, 0.62, 0.27], 0.3, 8);
            crack(&mut m, [0.25, 0.4, 0.05], 0.25, 9);
        }
        State::Broken => {
            snap_top(&mut m, 0.3, 0.14, 41);
            bite(&mut m, [0.1, 0.18, 0.28], 0.18, 6);
            m.part("X01");
            // Two loose staves and the top head on the ground.
            m.fill(&Rod { a: [-0.6, 0.03, 0.35], b: [-0.15, 0.03, 0.6], r: 0.03 }, &|p, n| stave_paint(p, n));
            m.fill(&Rod { a: [0.35, 0.03, 0.45], b: [0.65, 0.03, 0.05], r: 0.03 }, &|p, n| stave_paint(p, n));
            m.fill(&Cyl::up([0.45, 0.0, -0.3], 0.2, 0.05), &planks(TIMBER, 0.15, 0));
        }
    }
    m
}

pub fn debris() -> Vec<(&'static str, Model)> {
    let mut out = Vec::new();
    let mut a = Model::new([-0.4, 0.0, -0.2], [0.4, 0.2, 0.2]);
    a.part("stave");
    a.fill(&Rod { a: [-0.3, 0.04, -0.05], b: [0.3, 0.04, 0.05], r: 0.04 }, &|p, n| stave_paint(p, n));
    out.push(("stave", a));
    let mut b = Model::new([-0.4, 0.0, -0.4], [0.4, 0.2, 0.4]);
    b.part("hoop");
    b.fill(&Clip { s: Ring { f: Frame::at([0.0, 0.03, 0.0]), rr: 0.28, r: 0.03 }, lo: [-0.4, 0.0, -0.1], hi: [0.4, 0.2, 0.4] }, &plain(IRON));
    out.push(("hoop", b));
    let mut c = Model::new([-0.3, 0.0, -0.3], [0.3, 0.2, 0.3]);
    c.part("head");
    c.fill(&Cyl::up([0.0, 0.0, 0.0], 0.2, 0.05), &planks(TIMBER, 0.15, 0));
    out.push(("head", c));
    out
}

pub fn def() -> Def {
    Def {
        id: "barrel",
        name: "Harbour ale barrel",
        tms: true,
        breakable: true,
        footprint: [bp::R_BELLY * 2.0, bp::R_BELLY * 2.0],
        hp: 25,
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
        let (lo, hi) = build(State::Intact, None).filled_bounds().unwrap();
        assert!((hi[1] - bp::H).abs() <= 0.051, "{}", hi[1]);
        assert!(((hi[0] - lo[0]) - 2.0 * (bp::R_BELLY + bp::PROUD)).abs() <= 0.11, "{}", hi[0] - lo[0]);
    }

    #[test]
    fn states_lose_material_in_order() {
        let a = build(State::Intact, None).count();
        let b = build(State::Damaged, None).count();
        let c = build(State::Broken, None).count();
        assert!(a > b && b > c, "{a} {b} {c}");
    }
}
