//! Stone flower planter (TMS hero prop, breakable).
//!
//! Frame: metres, y up, ground y = 0, front +Z, origin at the footprint centre.
//! Reference sheet: work/planter-build/ref/sheet.png.

use super::{bite, crack, grid, snap_top, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Length (x), depth (z), height to the capstone top (scale from the sheet's 1.4 m length).
    pub const L: f32 = 1.4;
    pub const D: f32 = 0.6;
    pub const H: f32 = 0.5;
    /// Course heights: base 0..0.2, upper 0.2..0.4, capstone 0.4..0.5 overhanging 0.05.
    pub const BASE_TOP: f32 = 0.2;
    pub const UPPER_TOP: f32 = 0.4;
    pub const OVERHANG: f32 = 0.05;
    /// Block length in each course.
    pub const BLOCK: f32 = 0.35;
    /// Soil sits this far below the capstone top; flowers rise this far above it.
    pub const SOIL_DROP: f32 = 0.05;
    pub const BLOOM: f32 = 0.3;
    pub const RADIUS: f32 = 0.85;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "base course blocks", 1),
    ("A02", "upper course blocks", 2),
    ("A03", "capstone rim", 3),
    ("B01", "soil bed", 4),
    ("B02", "flower clumps", 5),
    ("B03", "trailing ivy", 5),
];

fn a01_base(m: &mut Model) {
    m.part("A01");
    let (hl, hd) = (bp::L / 2.0, bp::D / 2.0);
    m.fill(&Cube::span([-hl, 0.0, -hd], [hl, bp::BASE_TOP, hd]), &blocks(STONE, bp::BLOCK, bp::BASE_TOP));
}

fn a02_upper(m: &mut Model) {
    m.part("A02");
    let (hl, hd) = (bp::L / 2.0 - 0.05, bp::D / 2.0 - 0.05);
    m.fill(&Cube::span([-hl, bp::BASE_TOP, -hd], [hl, bp::UPPER_TOP, hd]), &blocks(STONE, bp::BLOCK, bp::BASE_TOP));
    // The bed inside the walls.
    m.cut(&Cube::span([-hl + 0.1, bp::BASE_TOP + 0.05, -hd + 0.1], [hl - 0.1, bp::H + 0.1, hd - 0.1]));
}

fn a03_cap(m: &mut Model) {
    m.part("A03");
    let (hl, hd, o) = (bp::L / 2.0, bp::D / 2.0, bp::OVERHANG);
    m.fill(&Cube::span([-hl - o, bp::UPPER_TOP, -hd - o], [hl + o, bp::H, hd + o]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.5, 0.1)(p, n);
        (mm, b + 1)
    });
    m.cut(&Cube::span([-hl + 0.1, bp::UPPER_TOP - 0.01, -hd + 0.1], [hl - 0.1, bp::H + 0.1, hd - 0.1]));
}

fn b01_soil(m: &mut Model) {
    m.part("B01");
    let (hl, hd) = (bp::L / 2.0 - 0.1, bp::D / 2.0 - 0.1);
    m.fill(&Cube::span([-hl, bp::BASE_TOP, -hd], [hl, bp::H - bp::SOIL_DROP, hd]), &speckle(SOIL, 0.5));
}

/// A clump of leaves with flowers dotted on top.
pub fn clump(m: &mut Model, c: V3, r: f32, flower: Mat, seed: i32) {
    m.fill(&Blob::at(c, [r, r * 0.8, r]), &move |p, n| {
        let k = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, (p[2] / VOX) as i32 + seed);
        if n[1] > 0.3 && k > 0.62 {
            (flower, if k > 0.85 { 1 } else { 0 })
        } else {
            (IVY, if k < 0.25 { -1 } else { 0 })
        }
    });
}

fn b02_flowers(m: &mut Model) {
    m.part("B02");
    let y = bp::H - bp::SOIL_DROP + 0.05;
    let spots = [(-0.45, 0.0, CREAM), (-0.15, 0.05, PINK), (0.15, -0.05, CREAM), (0.45, 0.02, PINK)];
    for (i, (x, z, f)) in spots.iter().enumerate() {
        clump(m, [*x, y + 0.05, *z], 0.17, *f, i as i32 * 17);
    }
}

fn b03_ivy(m: &mut Model) {
    m.part("B03");
    // Trailing over the front left corner and down the face.
    let (hl, hd) = (bp::L / 2.0, bp::D / 2.0 + bp::OVERHANG);
    for (k, (x, y)) in [(-hl + 0.12, 0.42), (-hl + 0.2, 0.3), (-hl + 0.08, 0.2), (-hl + 0.3, 0.38)].iter().enumerate() {
        m.fill(&Blob::at([*x, *y, hd + 0.02], [0.09, 0.1, 0.05]), &move |p, _| {
            let v = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, k as i32);
            (IVY, if v < 0.3 { -1 } else if v > 0.8 { 1 } else { 0 })
        });
    }
}

pub fn build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(bp::L / 2.0 + 0.4, bp::H + bp::BLOOM + 0.1, bp::D / 2.0 + 0.4);
    m.only = only;
    a01_base(&mut m);
    a02_upper(&mut m);
    a03_cap(&mut m);
    b01_soil(&mut m);
    b02_flowers(&mut m);
    b03_ivy(&mut m);
    match state {
        State::Intact => {}
        State::Damaged => {
            // The front right corner of the cap knocked off, flowers torn.
            bite(&mut m, [bp::L / 2.0, bp::H - 0.05, bp::D / 2.0], 0.2, 51);
            m.cut(&Blob::at([0.15, bp::H + 0.1, 0.0], [0.2, 0.2, 0.25]));
            crack(&mut m, [-0.1, 0.38, bp::D / 2.0 + 0.02], 0.3, 12);
        }
        State::Broken => {
            snap_top(&mut m, 0.18, 0.1, 61);
            bite(&mut m, [0.3, 0.1, bp::D / 2.0], 0.2, 13);
            // Spilled soil and a loose block in front.
            m.part("X01");
            m.fill(&Blob::at([0.0, 0.0, bp::D / 2.0 + 0.2], [0.45, 0.1, 0.18]), &speckle(SOIL, 0.5));
            clump(&mut m, [-0.25, 0.08, bp::D / 2.0 + 0.25], 0.1, PINK, 3);
            m.fill(&Cube { f: Frame::rot_y([0.55, 0.1, 0.5], 0.4), h: [0.15, 0.1, 0.1], r: 0.0 }, &blocks(STONE, 0.35, 0.2));
        }
    }
    m
}

pub fn debris() -> Vec<(&'static str, Model)> {
    let mut out = Vec::new();
    let mut a = Model::new([-0.25, 0.0, -0.25], [0.25, 0.3, 0.25]);
    a.part("chunk");
    a.fill(&Cube { f: Frame::rot_y([0.0, 0.08, 0.0], 0.5), h: [0.12, 0.08, 0.09], r: 0.02 }, &speckle(STONE, 0.4));
    out.push(("stone-chunk", a));
    let mut b = Model::new([-0.25, 0.0, -0.25], [0.25, 0.2, 0.25]);
    b.part("soil");
    b.fill(&Blob::at([0.0, 0.0, 0.0], [0.18, 0.08, 0.14]), &speckle(SOIL, 0.6));
    out.push(("soil", b));
    let mut c = Model::new([-0.2, 0.0, -0.2], [0.2, 0.3, 0.2]);
    c.part("flowers");
    clump(&mut c, [0.0, 0.08, 0.0], 0.1, CREAM, 5);
    out.push(("flowers", c));
    out
}

pub fn def() -> Def {
    Def {
        id: "planter",
        name: "Stone flower planter",
        tms: true,
        breakable: true,
        footprint: [bp::L + 2.0 * bp::OVERHANG, bp::D + 2.0 * bp::OVERHANG],
        hp: 45,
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
        let m = build(State::Intact, Some("A03"));
        let (lo, hi) = m.filled_bounds().unwrap();
        assert!(((hi[0] - lo[0]) - (bp::L + 2.0 * bp::OVERHANG)).abs() <= 0.051);
        assert!((hi[1] - bp::H).abs() <= 0.051);
    }

    #[test]
    fn states_lose_material_in_order() {
        let a = build(State::Intact, None).count();
        let b = build(State::Damaged, None).count();
        let c = build(State::Broken, None).count();
        assert!(a > b && b > c, "{a} {b} {c}");
    }
}
