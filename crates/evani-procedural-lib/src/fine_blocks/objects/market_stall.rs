//! Striped market stall (TMS hero object; scenery, not breakable).
//!
//! Frame: metres, y up, ground y = 0, front +Z (the counter faces the
//! camera), origin at the footprint centre.
//! Reference sheet: work/market-stall-build/ref/sheet.png.

use super::planter::clump;
use super::{grid, no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Width (x), depth (z), back post height (scale from the sheet's 2.4 m width).
    pub const W: f32 = 2.4;
    pub const D: f32 = 1.4;
    pub const POST: f32 = 0.15;
    pub const BACK_H: f32 = 2.5;
    pub const FRONT_H: f32 = 2.1;
    /// Counter top height, depth from the front.
    pub const COUNTER_Y: f32 = 0.9;
    pub const COUNTER_D: f32 = 0.6;
    /// Awning stripes and valance.
    pub const STRIPE: f32 = 0.3;
    pub const OVERHANG: f32 = 0.3;
    pub const VALANCE: f32 = 0.2;
    pub const SHELF_Y: f32 = 1.35;
    pub const RADIUS: f32 = 1.6;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "timber posts", 1),
    ("A02", "counter top", 2),
    ("A03", "counter skirt", 2),
    ("B01", "awning frame", 3),
    ("B02", "striped awning", 4),
    ("C01", "back shelf", 3),
    ("C02", "goods and potions", 5),
    ("C03", "post lantern", 5),
];

fn hw() -> f32 {
    bp::W / 2.0
}
fn hd() -> f32 {
    bp::D / 2.0
}

/// The awning's height above a depth z (sloping down to the front).
fn awning_y(z: f32) -> f32 {
    let t = (z + hd()) / bp::D;
    bp::BACK_H - (bp::BACK_H - bp::FRONT_H) * t
}

fn a01_posts(m: &mut Model) {
    m.part("A01");
    let p = bp::POST;
    for (x, z, h) in [(-hw(), hd() - p, bp::FRONT_H), (hw() - p, hd() - p, bp::FRONT_H), (-hw(), -hd(), bp::BACK_H), (hw() - p, -hd(), bp::BACK_H)] {
        m.fill(&Cube::span([x, 0.0, z], [x + p, h, z + p]), &planks(TIMBER, 0.6, 1));
    }
}

fn a02_counter(m: &mut Model) {
    m.part("A02");
    m.fill(&Cube::span([-hw() - 0.05, bp::COUNTER_Y, hd() - bp::COUNTER_D], [hw() + 0.05, bp::COUNTER_Y + 0.1, hd() + 0.05]), &|p, n| {
        let (mm, b) = planks(TIMBER, 0.2, 2)(p, n);
        (mm, b + 1)
    });
}

fn a03_skirt(m: &mut Model) {
    m.part("A03");
    m.fill(&Cube::span([-hw() + 0.1, 0.0, hd() - 0.1], [hw() - 0.1, bp::COUNTER_Y, hd() - 0.05]), &planks(DARKWOOD, 0.3, 0));
    // A rail along the skirt's top.
    m.fill(&Cube::span([-hw() + 0.1, bp::COUNTER_Y - 0.1, hd() - 0.05], [hw() - 0.1, bp::COUNTER_Y - 0.05, hd()]), &plain(TIMBER));
}

fn b01_frame(m: &mut Model) {
    m.part("B01");
    let (zb, zf) = (-hd(), hd() + bp::OVERHANG);
    for x in [-hw() + 0.05, hw() - 0.05] {
        m.fill(&Rod { a: [x, awning_y(zb) - 0.08, zb], b: [x, awning_y(zf) - 0.08, zf], r: 0.05 }, &plain(DARKWOOD));
    }
    m.fill(&Rod { a: [-hw(), bp::FRONT_H - 0.05, hd() - 0.07], b: [hw(), bp::FRONT_H - 0.05, hd() - 0.07], r: 0.05 }, &plain(DARKWOOD));
}

fn b02_awning(m: &mut Model) {
    m.part("B02");
    let (zb, zf) = (-hd() - 0.05, hd() + bp::OVERHANG);
    let len = ((zf - zb).powi(2) + (awning_y(zb) - awning_y(zf)).powi(2)).sqrt();
    let ang = ((awning_y(zb) - awning_y(zf)) / (zf - zb)).atan();
    let c = [0.0, (awning_y(zb) + awning_y(zf)) / 2.0, (zb + zf) / 2.0];
    let stripe = |p: V3, _n: V3| {
        let k = ((p[0] + hw()) / bp::STRIPE).floor() as i32;
        (if k & 1 == 0 { RED } else { CREAM }, 0)
    };
    m.fill(&Cube { f: Frame::rot_x(c, ang), h: [hw() + 0.1, 0.05, len / 2.0], r: 0.0 }, &stripe);
    // Scalloped valance hanging from the front edge.
    let yv = awning_y(zf);
    m.fill(&Cube::span([-hw() - 0.1, yv - bp::VALANCE, zf - 0.05], [hw() + 0.1, yv + 0.05, zf]), &stripe);
    let mut x = -hw() - 0.1 + bp::STRIPE / 2.0;
    while x < hw() + 0.1 {
        m.cut(&Blob::at([x, yv - bp::VALANCE - 0.04, zf - 0.025], [0.11, 0.1, 0.1]));
        x += bp::STRIPE;
    }
}

fn c01_shelf(m: &mut Model) {
    m.part("C01");
    let z = -hd() + 0.15;
    m.fill(&Cube::span([-hw() + 0.15, bp::SHELF_Y, z], [hw() - 0.15, bp::SHELF_Y + 0.05, z + 0.3]), &planks(TIMBER, 0.3, 0));
    m.fill(&Cube::span([-hw() + 0.15, 0.0, -hd() + 0.05], [hw() - 0.15, bp::SHELF_Y + 0.6, -hd() + 0.15]), &planks(DARKWOOD, 0.25, 0));
}

/// A small potion bottle: a round body, a neck and a cork.
fn potion(m: &mut Model, c: V3, mat: Mat) {
    m.fill(&Blob::at([c[0], c[1] + 0.07, c[2]], [0.06, 0.07, 0.06]), &|p, _| (mat, if p[0] < c[0] - 0.02 && p[1] > c[1] + 0.09 { 2 } else { 0 }));
    m.fill(&Cyl::up([c[0], c[1] + 0.12, c[2]], 0.025, 0.06), &plain(mat));
    m.fill(&Cyl::up([c[0], c[1] + 0.17, c[2]], 0.025, 0.04), &plain(TIMBER));
}

/// A woven basket heaped with round goods.
fn basket(m: &mut Model, c: V3, good: Mat) {
    m.fill(&Lathe::up(c, &[(0.0, 0.14), (0.15, 0.2)]), &|p, _| (TIMBER, if ((p[1] - c[1]) / VOX) as i32 & 1 == 0 { 0 } else { 1 }));
    for (k, (dx, dz)) in [(-0.07, 0.0), (0.07, 0.03), (0.0, -0.07), (0.0, 0.07)].iter().enumerate() {
        m.fill(&Blob::ball([c[0] + dx, c[1] + 0.18, c[2] + dz], 0.065), &move |p, _| (good, if p[0] < c[0] + dx - 0.02 && k % 2 == 0 { 1 } else { 0 }));
    }
}

fn c02_goods(m: &mut Model) {
    m.part("C02");
    let y = bp::COUNTER_Y + 0.1;
    basket(m, [-0.75, y, hd() - 0.25], RED);
    basket(m, [-0.2, y, hd() - 0.3], GOLD);
    for (k, mat) in [TEAL, PURPLE, RED, TEAL].iter().enumerate() {
        potion(m, [0.25 + k as f32 * 0.17, y, hd() - 0.2], *mat);
    }
    // Bread loaves at the right end.
    for (dx, dz) in [(0.0, 0.0), (0.12, -0.12)] {
        m.fill(&Blob::at([0.95 + dx, y + 0.06, hd() - 0.3 + dz], [0.14, 0.07, 0.08]), &|p, _| (GOLD, if p[1] > y + 0.1 { 1 } else { -1 }));
    }
    // Potions and jars on the back shelf.
    for (k, mat) in [PURPLE, TEAL, RED, PURPLE, GOLD, TEAL].iter().enumerate() {
        potion(m, [-0.85 + k as f32 * 0.34, bp::SHELF_Y + 0.05, -hd() + 0.3], *mat);
    }
    clump(m, [-1.0, bp::SHELF_Y + 0.12, -hd() + 0.3], 0.1, PINK, 9);
}

/// A hanging iron lantern with a glowing glass box.
pub fn lantern(m: &mut Model, c: V3) {
    m.fill(&Cube::span([c[0] - 0.08, c[1] - 0.12, c[2] - 0.08], [c[0] + 0.08, c[1] + 0.1, c[2] + 0.08]), &|p, _| {
        let edge = (p[0] - c[0]).abs() > 0.05 && (p[2] - c[2]).abs() > 0.05;
        if edge {
            (IRON, 0)
        } else {
            (LANTERN, if p[1] > c[1] { 1 } else { 0 })
        }
    });
    m.fill(&Lathe::up([c[0], c[1] + 0.1, c[2]], &[(0.0, 0.11), (0.1, 0.03)]), &plain(IRON));
    m.fill(&Cube::span([c[0] - 0.1, c[1] - 0.17, c[2] - 0.1], [c[0] + 0.1, c[1] - 0.12, c[2] + 0.1]), &plain(IRON));
}

fn c03_lantern(m: &mut Model) {
    m.part("C03");
    let x = hw() + 0.05;
    m.fill(&Cube::span([hw() - 0.05, 1.85, hd() - 0.1], [x + 0.25, 1.9, hd() - 0.05]), &plain(IRON));
    lantern(m, [x + 0.15, 1.65, hd() - 0.08]);
}

pub fn build(_state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(hw() + 0.5, bp::BACK_H + 0.2, hd() + bp::OVERHANG + 0.2);
    m.only = only;
    a01_posts(&mut m);
    a02_counter(&mut m);
    a03_skirt(&mut m);
    b01_frame(&mut m);
    b02_awning(&mut m);
    c01_shelf(&mut m);
    c02_goods(&mut m);
    c03_lantern(&mut m);
    m
}

pub fn def() -> Def {
    Def {
        id: "market-stall",
        name: "Striped market stall",
        tms: true,
        breakable: false,
        footprint: [bp::W, bp::D],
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
    fn key_lengths_equal_the_blueprint() {
        let (lo, hi) = build(State::Intact, Some("A01")).filled_bounds().unwrap();
        assert!(((hi[0] - lo[0]) - bp::W).abs() <= 0.051);
        assert!((hi[1] - bp::BACK_H).abs() <= 0.051);
    }
}
