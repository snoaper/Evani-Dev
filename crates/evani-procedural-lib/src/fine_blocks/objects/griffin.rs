//! Griffin statue on its stepped plinth (TMS hero object; the plaza's landmark).
//!
//! Frame: metres, y up, ground y = 0, front +Z (the griffin faces the
//! camera), origin at the centre of the bottom step.
//! Reference sheet: work/griffin-statue-build/ref/sheet.png.

use super::planter::clump;
use super::{grid, no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Plinth tiers: (half-width, bottom, top). Scale from the sheet's 2.4 m base.
    pub const STEP: (f32, f32, f32) = (1.3, 0.0, 0.35);
    pub const MIDDLE: (f32, f32, f32) = (1.0, 0.35, 1.3);
    pub const TOP: (f32, f32, f32) = (0.7, 1.3, 2.3);
    /// Corner flower beds on the bottom step: half-size and height.
    pub const BED: f32 = 0.22;
    pub const BED_H: f32 = 0.2;
    /// The griffin sits on the top tier: seat height.
    pub const SEAT: f32 = 2.3;
    /// Banners hang on the middle tier's front and both sides (the tall plinth of image 4).
    pub const BANNER_W: f32 = 0.7;
    pub const BANNER_TOP: f32 = 1.26;
    pub const BANNER_BOTTOM: f32 = 0.4;
    pub const RADIUS: f32 = 1.8;
    /// The statue is built at the sheet's size and drawn this much larger in
    /// the game, so it reads as the plaza's landmark (base 3.6 m, 4.7 m tall).
    pub const LANDMARK: f32 = 1.5;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "bottom step", 1),
    ("A02", "middle tier", 1),
    ("A03", "top pedestal", 1),
    ("B01", "griffin body and legs", 2),
    ("B02", "griffin head", 3),
    ("B03", "wings", 3),
    ("C01", "front banner", 4),
    ("C02", "corner flower beds", 4),
];

fn tier(m: &mut Model, (h, y0, y1): (f32, f32, f32)) {
    m.fill(&Cube::span([-h, y0, -h], [h, y1, h]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.45, 0.3)(p, n);
        // Moss creeping along the bottom courses.
        if n[1] < 0.5 && p[1] - y0 < 0.1 && rnd((p[0] / VOX) as i32, (p[2] / VOX) as i32, 4) > 0.75 {
            return (MOSS, 0);
        }
        (mm, b)
    });
    // A light coping band on each tier's top edge.
    m.fill(&Cube::span([-h - 0.05, y1 - 0.05, -h - 0.05], [h + 0.05, y1, h + 0.05]), &|_, n| (STONE, if n[1] > 0.5 { 1 } else { 0 }));
}

fn a01_step(m: &mut Model) {
    m.part("A01");
    tier(m, bp::STEP);
}
fn a02_middle(m: &mut Model) {
    m.part("A02");
    tier(m, bp::MIDDLE);
}
fn a03_top(m: &mut Model) {
    m.part("A03");
    tier(m, bp::TOP);
}

/// Stone with feather or fur rows: lines across the surface every `row` metres.
fn carved(row: f32) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |p, n| {
        let r = (p[1] + p[2] * 0.4) / row;
        let f = r - r.floor();
        let b = if f < 0.18 { -1 } else if n[1] > 0.5 { 1 } else { 0 };
        (LIMESTONE, b)
    }
}

fn b01_body(m: &mut Model) {
    m.part("B01");
    let s = bp::SEAT;
    let fur = carved(0.15);
    // Lion haunches and hind legs, folded.
    m.fill(&Blob::at([0.0, s + 0.35, -0.15], [0.42, 0.36, 0.45]), &fur);
    for x in [-0.36, 0.36] {
        m.fill(&Blob::at([x, s + 0.22, -0.05], [0.16, 0.24, 0.36]), &fur);
        m.fill(&Blob::at([x * 0.9, s + 0.06, 0.25], [0.12, 0.07, 0.18]), &fur);
    }
    // Upright chest and front legs with talons.
    m.fill(&Blob::at([0.0, s + 0.82, 0.12], [0.32, 0.45, 0.3]), &carved(0.1));
    for x in [-0.17, 0.17] {
        m.fill(&Rod { a: [x, s + 0.6, 0.22], b: [x * 1.1, s + 0.08, 0.42], r: 0.08 }, &fur);
        for t in [-0.05, 0.0, 0.05] {
            m.fill(&Rod { a: [x * 1.1 + t, s + 0.05, 0.45], b: [x * 1.1 + t * 1.6, s + 0.03, 0.58], r: 0.03 }, &|_, _| (LIMESTONE, -1));
        }
    }
    // The tail curling round the base to the front right.
    let pts = [[0.3, s + 0.12, -0.55], [0.55, s + 0.08, -0.25], [0.55, s + 0.06, 0.15], [0.45, s + 0.12, 0.4], [0.38, s + 0.2, 0.5]];
    for w in pts.windows(2) {
        m.fill(&Rod { a: w[0], b: w[1], r: 0.06 }, &fur);
    }
    m.fill(&Blob::ball([0.36, s + 0.26, 0.52], 0.08), &carved(0.05));
}

fn b02_head(m: &mut Model) {
    m.part("B02");
    let s = bp::SEAT;
    let c = [0.0, s + 1.42, 0.22];
    // Neck ruff, the head, the hooked beak, ear tufts.
    m.fill(&Blob::at([0.0, s + 1.18, 0.18], [0.24, 0.22, 0.22]), &carved(0.07));
    m.fill(&Blob::at(c, [0.19, 0.2, 0.22]), &carved(0.08));
    m.fill(&Blob::at([0.0, c[1] - 0.06, c[2] + 0.22], [0.08, 0.08, 0.13]), &|_, _| (LIMESTONE, 1));
    m.fill(&Rod { a: [0.0, c[1] - 0.04, c[2] + 0.32], b: [0.0, c[1] - 0.14, c[2] + 0.34], r: 0.04 }, &|_, _| (LIMESTONE, 0));
    for x in [-0.11, 0.11] {
        m.fill(&Rod { a: [x, c[1] + 0.12, c[2] - 0.05], b: [x * 1.4, c[1] + 0.32, c[2] - 0.16], r: 0.04 }, &carved(0.05));
        // Deep-set eyes.
        m.fill(&Cube::span([x - 0.03, c[1] + 0.02, c[2] + 0.12], [x + 0.03, c[1] + 0.06, c[2] + 0.2]), &|_, _| (STONE, -2));
    }
}

fn b03_wings(m: &mut Model) {
    m.part("B03");
    let s = bp::SEAT;
    for sx in [-1.0f32, 1.0] {
        let f = Frame::rot_z([sx * 0.4, s + 1.1, -0.2], -sx * 0.22);
        // Feathered wing: rows of feathers running down and back.
        let paint = move |p: V3, n: V3| {
            let row = (p[1] - p[2] * 0.6) / 0.14;
            let col = p[2] / 0.12;
            let edge = row - row.floor() < 0.2 || (col - col.floor() < 0.12 && p[1] < s + 1.2);
            (LIMESTONE, if edge { -1 } else if n[1] > 0.4 || n[0] * sx > 0.6 { 1 } else { 0 })
        };
        m.fill(&Blob { f, r: [0.13, 0.62, 0.42] }, &paint);
        // Primary feathers fanning down at the back.
        for k in 0..3 {
            let z = -0.35 - k as f32 * 0.1;
            m.fill(&Rod { a: [sx * 0.45, s + 0.9, z], b: [sx * 0.5, s + 0.35 + k as f32 * 0.08, z - 0.15], r: 0.05 }, &paint);
        }
    }
}

fn c01_banner(m: &mut Model) {
    m.part("C01");
    // Front (+z), left (-x) and right (+x) faces of the middle tier. `f` maps
    // (along the face, height, out from the face) to model space.
    let faces: [fn(f32, f32, f32) -> V3; 3] = [|u, y, o| [u, y, o], |u, y, o| [-o, y, u], |u, y, o| [o, y, -u]];
    for f in faces {
        banner_on(m, f);
    }
}

fn banner_on(m: &mut Model, f: fn(f32, f32, f32) -> V3) {
    let z0 = bp::MIDDLE.0 + 0.05;
    let hwid = bp::BANNER_W / 2.0;
    let (yt, yb) = (bp::BANNER_TOP, bp::BANNER_BOTTOM);
    let span = |a: V3, b: V3| Cube::span([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
    // Gold hanging rod with knobs.
    m.fill(&Rod { a: f(-hwid - 0.08, yt, z0 + 0.03), b: f(hwid + 0.08, yt, z0 + 0.03), r: 0.035 }, &|_, _| (GOLD, 1));
    // The cloth, with a notched tail; local u along the face from the model point.
    let inv = move |p: V3| -> f32 {
        let a = f(1.0, 0.0, 0.0);
        p[0] * a[0] + p[2] * a[2]
    };
    m.fill(&span(f(-hwid, yb, z0), f(hwid, yt, z0 + 0.05)), &move |p, _| {
        let u = inv(p) / hwid;
        let v = (p[1] - yb) / (yt - yb);
        // Cream crossed swords: two diagonals, with hilts.
        let d1 = (u - (v * 2.0 - 1.15)).abs();
        let d2 = (u + (v * 2.0 - 1.15)).abs();
        let sword = (d1 < 0.16 || d2 < 0.16) && v > 0.22 && v < 0.85;
        let border = u.abs() > 0.82;
        if sword {
            (CREAM, 1)
        } else if border {
            (GOLD, 0)
        } else {
            (RED, if v > 0.92 { 1 } else { 0 })
        }
    });
    let c = f(0.0, yb - 0.02, z0 + 0.025);
    // A V notch: a box turned 45 degrees about the face's outward axis.
    let out = f(0.0, 0.0, 1.0);
    let q = std::f32::consts::FRAC_PI_4;
    let fr = if out[2].abs() > 0.5 { Frame::rot_z(c, q) } else { Frame::rot_x(c, q) };
    m.cut(&Cube { f: fr, h: [0.12, 0.12, 0.12], r: 0.0 });
}

fn c02_beds(m: &mut Model) {
    m.part("C02");
    let c = bp::STEP.0 - bp::BED - 0.05;
    for (k, (sx, sz)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().enumerate() {
        let (x, z) = (sx * c, sz * c);
        let y = bp::STEP.2;
        m.fill(&Cube::span([x - bp::BED, y, z - bp::BED], [x + bp::BED, y + bp::BED_H, z + bp::BED]), &blocks(STONE, 0.22, 0.2));
        m.cut(&Cube::span([x - bp::BED + 0.05, y + 0.1, z - bp::BED + 0.05], [x + bp::BED - 0.05, y + 0.5, z + bp::BED - 0.05]));
        m.fill(&Cube::span([x - bp::BED + 0.05, y + 0.05, z - bp::BED + 0.05], [x + bp::BED - 0.05, y + bp::BED_H - 0.03, z + bp::BED - 0.05]), &speckle(SOIL, 0.4));
        clump(m, [x, y + bp::BED_H + 0.04, z], 0.18, if k % 2 == 0 { CREAM } else { PINK }, k as i32 * 13);
    }
}

pub fn build(_state: State, only: Option<&'static str>) -> Model {
    let k = bp::LANDMARK;
    let mut m = grid((bp::STEP.0 + 0.2) * k, (bp::SEAT + 2.0) * k, (bp::STEP.0 + 0.2) * k);
    m.scale = k;
    m.only = only;
    a01_step(&mut m);
    a02_middle(&mut m);
    a03_top(&mut m);
    b01_body(&mut m);
    b02_head(&mut m);
    b03_wings(&mut m);
    c01_banner(&mut m);
    c02_beds(&mut m);
    m
}

pub fn def() -> Def {
    Def {
        id: "griffin-statue",
        name: "Griffin statue on plinth",
        tms: true,
        breakable: false,
        footprint: [bp::STEP.0 * 2.0 * bp::LANDMARK, bp::STEP.0 * 2.0 * bp::LANDMARK],
        hp: 0,
        plan: PLAN,
        build,
        debris: no_debris,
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
    fn plinth_and_statue_heights_match_the_blueprint() {
        let k = bp::LANDMARK;
        let (lo, hi) = build(State::Intact, Some("A01")).filled_bounds().unwrap();
        assert!(((hi[0] - lo[0]) / k - (bp::STEP.0 * 2.0 + 0.1)).abs() <= 0.06);
        let (_, hi) = build(State::Intact, None).filled_bounds().unwrap();
        assert!(hi[1] / k > bp::SEAT + 1.5 && hi[1] / k < bp::SEAT + 2.0, "{}", hi[1]);
    }
}
