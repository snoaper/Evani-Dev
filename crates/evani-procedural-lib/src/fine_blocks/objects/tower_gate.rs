//! Corner tower and gatehouse (TMS hero object): a round stone tower with a
//! slate cone roof and flag, joined to a crenellated curtain wall holding an
//! arched gate with two iron-banded doors, and a flight of stone stairs up
//! to the wall walk. Banner, lantern and ivy dress it.
//!
//! Frame: metres, y up, ground y = 0, the courtyard face toward +Z (the
//! camera), origin at the foot of the tower's centre line on the wall face.
//! Reference sheet: work/tower-gate-build/ref/sheet.png.

use super::walls::{self, arch, banner, body, ivy, merlons, stairs, wall_lantern};
use super::{no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Tower drum: radius, height; the crenellated crown and the cone roof.
    pub const R: f32 = 2.6;
    pub const DRUM_H: f32 = 9.0;
    pub const CROWN_R: f32 = 2.95;
    pub const CROWN_H: f32 = 1.0;
    pub const ROOF_R: f32 = 2.75;
    pub const ROOF_H: f32 = 3.8;
    /// Tower centre sits this far behind the wall face.
    pub const TOWER_Z: f32 = -0.6;
    /// The curtain wall runs from the tower to WALL_END (x).
    pub const WALL_END: f32 = 15.0;
    /// Gate: centre x, half-width, spring height of the arch.
    pub const GATE_X: f32 = 5.2;
    pub const GATE_HW: f32 = 1.5;
    pub const GATE_SPRING: f32 = 2.8;
    /// Stairs start (ground) and their number of steps (to the wall walk).
    pub const STAIR_X: f32 = 7.8;
    pub const STEPS: usize = 22;
    pub const RADIUS: f32 = 8.0;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "tower drum", 1),
    ("A02", "tower crenellations", 2),
    ("A03", "slate cone roof and flag", 3),
    ("B01", "curtain wall and merlons", 1),
    ("B02", "gate arch", 2),
    ("B03", "wooden gate doors", 3),
    ("B04", "stone stairs", 3),
    ("C01", "banner, lantern and ivy", 4),
];

fn tc() -> V3 {
    [0.0, 0.0, bp::TOWER_Z]
}

fn a01_drum(m: &mut Model) {
    m.part("A01");
    let c = tc();
    m.fill(&Cyl::up(c, bp::R, bp::DRUM_H), &|p, n| {
        // Blocks laid round the drum: the column follows the angle.
        let ang = (p[2] - c[2]).atan2(p[0] - c[0]);
        let u = ang * bp::R;
        let q = [u, p[1], 0.0];
        let (mm, b) = blocks(STONE, 0.55, 0.32)(q, [0.0, 0.0, 1.0]);
        if n[1] < 0.5 && p[1] < 0.3 && rnd((u / VOX) as i32, (p[1] / VOX) as i32, 2) > 0.7 {
            return (MOSS, 0);
        }
        (mm, b)
    });
    // Two lit arrow-slit windows facing the courtyard.
    for (y, h) in [(2.6, 1.0), (4.9, 1.0), (7.1, 0.9)] {
        let x = -0.3;
        let z = c[2] + bp::R;
        m.cut(&Cube::span([x - 0.25, y, z - 0.35], [x + 0.25, y + h, z + 0.2]));
        m.cut(&Cyl::along_z([x, y + h, z - 0.1], 0.25, 0.6));
        m.fill(&Cube::span([x - 0.25, y, z - 0.4], [x + 0.25, y + h + 0.25, z - 0.3]), &|p, _| (LANTERN, if p[1] > y + h * 0.5 { 1 } else { 0 }));
        // A stone sill.
        m.fill(&Cube::span([x - 0.35, y - 0.1, z - 0.3], [x + 0.35, y, z + 0.1]), &|_, _| (STONE, 1));
    }
}

fn a02_crown(m: &mut Model) {
    m.part("A02");
    let c = tc();
    // Corbelled crown, then merlons round the rim.
    m.fill(&Lathe::up([c[0], bp::DRUM_H - 0.5, c[2]], &[(0.0, bp::R), (0.5, bp::CROWN_R), (bp::CROWN_H, bp::CROWN_R)]), &|p, n| {
        let (mm, b) = speckle(STONE, 0.3)(p, n);
        (mm, b + if p[1] > bp::DRUM_H + 0.3 { 1 } else { 0 })
    });
    let top = bp::DRUM_H + bp::CROWN_H - 0.5;
    let n = 18;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let f = Frame::rot_y([c[0] + a.cos() * (bp::CROWN_R - 0.2), top + 0.3, c[2] + a.sin() * (bp::CROWN_R - 0.2)], -a);
        m.fill(&Cube { f, h: [0.2, 0.3, 0.26], r: 0.0 }, &|_, n| (STONE, if n[1] > 0.5 { 1 } else { 0 }));
    }
}

fn a03_roof(m: &mut Model) {
    m.part("A03");
    let c = tc();
    let y0 = bp::DRUM_H + bp::CROWN_H - 0.6;
    m.fill(&Lathe::up([c[0], y0, c[2]], &[(0.0, bp::ROOF_R), (0.3, bp::ROOF_R - 0.15), (bp::ROOF_H, 0.06)]), &slates(SLATE, 0.3));
    // Flagpole and a red pennant.
    let top = y0 + bp::ROOF_H;
    m.fill(&Rod { a: [c[0], top - 0.1, c[2]], b: [c[0], top + 0.9, c[2]], r: 0.04 }, &plain(IRON));
    m.fill(&Blob::ball([c[0], top + 0.92, c[2]], 0.07), &|_, _| (GOLD, 1));
    m.fill(&Cube::span([c[0] + 0.05, top + 0.45, c[2] - 0.03], [c[0] + 0.8, top + 0.8, c[2] + 0.03]), &|p, _| (RED, if p[1] > top + 0.65 { 1 } else { 0 }));
    m.cut(&Cube { f: Frame::rot_z([c[0] + 0.85, top + 0.62, c[2]], std::f32::consts::FRAC_PI_4), h: [0.12, 0.12, 0.1], r: 0.0 });
}

fn b01_wall(m: &mut Model) {
    m.part("B01");
    body(m, bp::R * 0.6, bp::WALL_END, walls::bp::H);
    merlons(m, bp::R + 0.1, bp::WALL_END, walls::bp::H);
}

fn b02_gate_arch(m: &mut Model) {
    m.part("B02");
    // A taller gate block stands proud of the wall round the arch.
    let (x0, x1) = (bp::GATE_X - bp::GATE_HW - 0.6, bp::GATE_X + bp::GATE_HW + 0.6);
    m.fill(&Cube::span([x0, 0.0, -walls::bp::T], [x1, walls::bp::H + 0.6, 0.3]), &walls::wall_paint);
    merlons(m, x0, x1, walls::bp::H + 0.6);
}

fn gate_cut(m: &mut Model) {
    arch(m, bp::GATE_X - bp::GATE_HW, bp::GATE_X + bp::GATE_HW, bp::GATE_SPRING, (-0.35, 0.4));
}

fn b03_doors(m: &mut Model) {
    m.part("B03");
    let (x0, x1) = (bp::GATE_X - bp::GATE_HW, bp::GATE_X + bp::GATE_HW);
    let z = -0.35;
    let door = Clip {
        s: Cube::span([x0, 0.0, z - 0.1], [x1, bp::GATE_SPRING + bp::GATE_HW, z]),
        lo: [x0, 0.0, z - 0.1],
        hi: [x1, bp::GATE_SPRING + bp::GATE_HW, z],
    };
    let c = [bp::GATE_X, bp::GATE_SPRING];
    m.fill(&door, &move |p, n| {
        // Inside the arch's outline only.
        let dy = p[1] - c[1];
        if dy > 0.0 && ((p[0] - c[0]).powi(2) + dy * dy).sqrt() > bp::GATE_HW {
            return (EMPTY, 0);
        }
        // Iron bands, a centre seam, ring handles.
        let band = [0.5, 1.5, 2.5, 3.4].iter().any(|y| (p[1] - y).abs() < 0.07);
        let seam = (p[0] - c[0]).abs() < 0.04;
        let ring = ((p[0] - c[0]).abs() - 0.25).abs() < 0.06 && (p[1] - 1.3).abs() < 0.08;
        if band || ring {
            (IRON, if ring { 1 } else { 0 })
        } else if seam {
            (DARKWOOD, -2)
        } else {
            planks(DARKWOOD, 0.24, 0)(p, n)
        }
    });
    // A step of threshold stone.
    m.fill(&Cube::span([x0 - 0.2, 0.0, -0.4], [x1 + 0.2, 0.1, 0.5]), &|_, _| (STONE, 1));
}

fn b04_stairs(m: &mut Model) {
    m.part("B04");
    stairs(m, bp::STAIR_X, bp::STEPS, 1.0);
}

fn c01_dress(m: &mut Model) {
    m.part("C01");
    let face = bp::TOWER_Z + bp::R;
    banner(m, 0.7, 5.6, face - 0.2, 1.0, 2.4);
    wall_lantern(m, bp::GATE_X + bp::GATE_HW + 0.9, 2.9, 0.3);
    wall_lantern(m, bp::GATE_X - bp::GATE_HW - 0.9, 2.9, 0.3);
    ivy(m, -1.8, 0.8, face - 0.9, 4.4, 41);
    ivy(m, bp::GATE_X - bp::GATE_HW - 0.9, 1.6, 0.3, 2.2, 42);
    ivy(m, bp::WALL_END - 0.6, 1.0, 0.0, 2.6, 43);
}

pub fn build(_s: State, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-bp::CROWN_R - 0.3, 0.0, bp::TOWER_Z - bp::CROWN_R - 0.3], [bp::WALL_END + 0.2, bp::DRUM_H + bp::CROWN_H + bp::ROOF_H + 1.2, walls::bp::FLIGHT + 0.4]);
    m.only = only;
    b01_wall(&mut m);
    b02_gate_arch(&mut m);
    gate_cut(&mut m);
    a01_drum(&mut m);
    a02_crown(&mut m);
    a03_roof(&mut m);
    b03_doors(&mut m);
    b04_stairs(&mut m);
    c01_dress(&mut m);
    m
}

pub fn def() -> Def {
    Def {
        id: "tower-gate",
        name: "Corner tower and gatehouse",
        tms: true,
        breakable: false,
        footprint: [bp::WALL_END + bp::R, walls::bp::T + walls::bp::FLIGHT],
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
    fn tower_height_matches_the_blueprint() {
        let (_, hi) = build(State::Intact, Some("A03")).filled_bounds().unwrap();
        let want = bp::DRUM_H + bp::CROWN_H - 0.6 + bp::ROOF_H + 0.99;
        assert!((hi[1] - want).abs() < 0.1, "{} vs {want}", hi[1]);
    }

    #[test]
    fn the_stairs_reach_the_wall_walk() {
        let (_, hi) = build(State::Intact, Some("B04")).filled_bounds().unwrap();
        assert!((hi[1] - walls::bp::H).abs() < 0.06, "{}", hi[1]);
    }
}
