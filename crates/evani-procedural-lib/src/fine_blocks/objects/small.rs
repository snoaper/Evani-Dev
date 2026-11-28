//! The smaller courtyard pieces. Breakable: grain sack, wooden flower box,
//! weapon rack. Dressing: lamp post, fire brazier (three flame frames),
//! stone bollard. Not TMS builds (quick props), but built part by part the
//! same way, each with its own parts plan.
//!
//! Frame: metres, y up, ground y = 0, front +Z, origin at the footprint centre.

use super::planter::clump;
use super::{bite, crack, grid, snap_top, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

// ---------- grain sack ----------

pub const SACK_PLAN: &[PlanRow] = &[("A01", "burlap body", 1), ("A02", "tied neck", 2), ("A03", "stencilled crest", 3)];

fn sack_build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(0.6, 0.8, 0.6);
    m.only = only;
    let burlap = |p: V3, _n: V3| {
        // Woven texture: a fine check, and a seam down the side.
        let w = ((p[0] / VOX) as i32 + (p[1] / VOX) as i32) & 1;
        (BURLAP, if w == 0 { 0 } else if p[2] < -0.2 { -1 } else { 0 })
    };
    if state != State::Broken {
        m.part("A01");
        m.fill(&Lathe::up([0.0, 0.0, 0.0], &[(0.0, 0.22), (0.08, 0.3), (0.35, 0.29), (0.5, 0.2), (0.58, 0.1)]), &burlap);
        m.part("A02");
        m.fill(&Lathe::up([0.0, 0.55, 0.0], &[(0.0, 0.1), (0.05, 0.07), (0.15, 0.1), (0.2, 0.05)]), &burlap);
        m.fill(&Ring { f: Frame::at([0.0, 0.6, 0.0]), rr: 0.08, r: 0.03 }, &plain(ROPE));
        m.part("A03");
        // A crossed-swords stencil on the front.
        // A stencilled patch, flush with the sack's front.
        m.fill(&Clip { s: Lathe::up([0.0, 0.0, 0.0], &[(0.12, 0.31), (0.42, 0.3)]), lo: [-0.13, 0.12, 0.2], hi: [0.13, 0.42, 0.4] }, &|p, _| {
            let u = p[0] / 0.12;
            let v = (p[1] - 0.15) / 0.25;
            let s = (u - (v * 1.6 - 0.8)).abs() < 0.22 || (u + (v * 1.6 - 0.8)).abs() < 0.22;
            (if s { RED } else { BURLAP }, 0)
        });
    }
    match state {
        State::Intact => {}
        State::Damaged => {
            bite(&mut m, [0.2, 0.25, 0.2], 0.14, 91);
            // Grain spilling from the tear.
            m.part("X01");
            m.fill(&Blob::at([0.3, 0.0, 0.3], [0.18, 0.06, 0.14]), &speckle(GOLD, 0.6));
        }
        State::Broken => {
            // An empty, slumped sack and a heap of grain.
            m.part("A01");
            m.fill(&Blob::at([-0.05, 0.0, -0.05], [0.33, 0.09, 0.28]), &burlap);
            m.part("X01");
            m.fill(&Blob::at([0.2, 0.0, 0.25], [0.28, 0.1, 0.2]), &speckle(GOLD, 0.6));
        }
    }
    m
}

fn sack_debris() -> Vec<(&'static str, Model)> {
    let mut a = Model::new([-0.3, 0.0, -0.3], [0.3, 0.2, 0.3]);
    a.part("grain");
    a.fill(&Blob::at([0.0, 0.0, 0.0], [0.16, 0.06, 0.12]), &speckle(GOLD, 0.6));
    let mut b = Model::new([-0.3, 0.0, -0.3], [0.3, 0.2, 0.3]);
    b.part("scrap");
    b.fill(&Cube { f: Frame::rot_y([0.0, 0.025, 0.0], 0.7), h: [0.14, 0.026, 0.09], r: 0.0 }, &plain(BURLAP));
    vec![("grain", a), ("burlap-scrap", b)]
}

pub fn sack() -> Def {
    Def { id: "sack", name: "Grain sack", tms: false, breakable: true, footprint: [0.6, 0.6], hp: 15, plan: SACK_PLAN, build: sack_build, debris: sack_debris }
}

// ---------- wooden flower box ----------

pub const BOX_PLAN: &[PlanRow] = &[("A01", "box boards", 1), ("A02", "legs", 1), ("B01", "soil", 2), ("B02", "flowers", 3)];

fn box_build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(0.6, 0.9, 0.5);
    m.only = only;
    let (hl, hd, y0, y1) = (0.45, 0.2, 0.15, 0.45);
    m.part("A02");
    for x in [-hl, hl - 0.1] {
        for z in [-hd, hd - 0.1] {
            m.fill(&Cube::span([x, 0.0, z], [x + 0.1, y0, z + 0.1]), &plain(DARKWOOD));
        }
    }
    m.part("A01");
    m.fill(&Cube::span([-hl, y0, -hd], [hl, y1, hd]), &|p, n| {
        let (mm, b) = planks(TIMBER, 0.1, 1)(p, n);
        // Painted green trim band at the top.
        if p[1] > y1 - 0.06 {
            return (IVY, 1);
        }
        (mm, b)
    });
    m.cut(&Cube::span([-hl + 0.05, y0 + 0.05, -hd + 0.05], [hl - 0.05, y1 + 0.1, hd - 0.05]));
    m.part("B01");
    m.fill(&Cube::span([-hl + 0.05, y0 + 0.05, -hd + 0.05], [hl - 0.05, y1 - 0.05, hd - 0.05]), &speckle(SOIL, 0.5));
    m.part("B02");
    for (k, x) in [-0.28, 0.0, 0.28].iter().enumerate() {
        clump(&mut m, [*x, y1 + 0.02, 0.0], 0.14, if k == 1 { GOLD } else { PINK }, 30 + k as i32);
    }
    match state {
        State::Intact => {}
        State::Damaged => {
            bite(&mut m, [hl, y1, hd], 0.14, 92);
            m.cut(&Blob::at([-0.28, y1 + 0.1, 0.0], [0.16, 0.15, 0.16]));
            crack(&mut m, [0.0, y1 - 0.05, hd], 0.25, 22);
        }
        State::Broken => {
            snap_top(&mut m, 0.2, 0.08, 93);
            m.part("X01");
            m.fill(&Blob::at([0.05, 0.0, 0.35], [0.35, 0.07, 0.15]), &speckle(SOIL, 0.5));
            clump(&mut m, [-0.2, 0.06, 0.4], 0.09, PINK, 4);
            m.fill(&Cube { f: Frame::rot_y([0.45, 0.025, 0.3], -0.8), h: [0.3, 0.026, 0.05], r: 0.0 }, &plain(TIMBER));
        }
    }
    m
}

fn box_debris() -> Vec<(&'static str, Model)> {
    let mut a = Model::new([-0.3, 0.0, -0.2], [0.3, 0.2, 0.2]);
    a.part("board");
    a.fill(&Cube { f: Frame::rot_y([0.0, 0.025, 0.0], 0.3), h: [0.22, 0.026, 0.05], r: 0.0 }, &|_, _| (IVY, 0));
    let mut b = Model::new([-0.2, 0.0, -0.2], [0.2, 0.3, 0.2]);
    b.part("flowers");
    clump(&mut b, [0.0, 0.07, 0.0], 0.09, GOLD, 6);
    vec![("board", a), ("flowers", b)]
}

pub fn flower_box() -> Def {
    Def { id: "flower-box", name: "Wooden flower box", tms: false, breakable: true, footprint: [0.9, 0.4], hp: 15, plan: BOX_PLAN, build: box_build, debris: box_debris }
}

// ---------- weapon rack ----------

pub const RACK_PLAN: &[PlanRow] = &[("A01", "rack frame", 1), ("B01", "spears", 2), ("B02", "swords", 2), ("B03", "shield", 3)];

fn spear(m: &mut Model, x: f32, z: f32, lean: f32, h: f32) {
    m.fill(&Rod { a: [x, 0.05, z], b: [x + lean, h - 0.25, z - 0.05], r: 0.03 }, &plain(TIMBER));
    m.fill(&Rod { a: [x + lean, h - 0.27, z - 0.05], b: [x + lean * 1.06, h, z - 0.06], r: 0.045 }, &|p, _| (IRON, if p[0] < x + lean { 2 } else { 1 }));
}

fn sword(m: &mut Model, x: f32, z: f32) {
    m.fill(&Cube::span([x - 0.03, 0.1, z - 0.025], [x + 0.03, 0.85, z + 0.025]), &|p, _| (IRON, if p[0] < x { 2 } else { 1 }));
    m.fill(&Cube::span([x - 0.12, 0.85, z - 0.03], [x + 0.12, 0.9, z + 0.03]), &plain(GOLD));
    m.fill(&Cube::span([x - 0.03, 0.9, z - 0.03], [x + 0.03, 1.05, z + 0.03]), &plain(DARKWOOD));
    m.fill(&Blob::ball([x, 1.08, z], 0.04), &plain(GOLD));
}

fn rack_build(state: State, only: Option<&'static str>) -> Model {
    let mut m = grid(0.9, 1.9, 0.6);
    m.only = only;
    let hl = 0.65;
    m.part("A01");
    for x in [-hl, hl - 0.1] {
        m.fill(&Cube::span([x, 0.0, -0.25], [x + 0.1, 1.5, -0.15]), &planks(TIMBER, 0.5, 1));
        m.fill(&Cube::span([x, 0.0, -0.3], [x + 0.1, 0.1, 0.3]), &plain(DARKWOOD));
    }
    for (y, z) in [(0.2, 0.0), (1.2, -0.2)] {
        m.fill(&Cube::span([-hl, y, z - 0.05], [hl, y + 0.1, z + 0.05]), &|p, _| {
            // Notches for the shafts.
            (TIMBER, if ((p[0] + 1.0) / 0.26).fract() < 0.2 { -2 } else { 1 })
        });
    }
    m.part("B01");
    spear(&mut m, -0.45, 0.0, 0.05, 1.85);
    spear(&mut m, -0.2, 0.0, 0.0, 1.8);
    m.part("B02");
    sword(&mut m, 0.15, 0.0);
    sword(&mut m, 0.35, 0.0);
    m.part("B03");
    // A round shield leaning on the right post: red with a cream cross.
    let c = [0.52, 0.42, 0.18];
    m.fill(&Cyl { f: Frame::rot_x(c, 1.35), r: 0.3, y0: -0.03, y1: 0.03 }, &move |p, _| {
        let d = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
        if d > 0.25 {
            (GOLD, 0)
        } else if (p[0] - c[0]).abs() < 0.05 || (p[1] - c[1]).abs() < 0.05 {
            (CREAM, 1)
        } else {
            (RED, 0)
        }
    });
    m.fill(&Blob::ball([c[0], c[1], c[2] + 0.05], 0.06), &|_, _| (IRON, 2));
    match state {
        State::Intact => {}
        State::Damaged => {
            m.cut(&Cube::span([-0.55, 0.0, -0.2], [-0.32, 2.0, 0.2]));
            crack(&mut m, [-0.1, 1.27, 0.06], 0.2, 33);
            bite(&mut m, [hl - 0.05, 1.45, -0.2], 0.12, 94);
        }
        State::Broken => {
            snap_top(&mut m, 0.25, 0.1, 95);
            m.part("X01");
            // Fallen spear, sword and shield on the ground.
            m.fill(&Rod { a: [-0.8, 0.04, 0.4], b: [0.6, 0.04, 0.6], r: 0.035 }, &plain(TIMBER));
            m.fill(&Rod { a: [0.6, 0.04, 0.6], b: [0.85, 0.04, 0.64], r: 0.045 }, &plain(IRON));
            m.fill(&Cyl::up([0.5, 0.0, 0.1], 0.28, 0.05), &|p, _| (if (p[0] - 0.5).abs() < 0.05 { CREAM } else { RED }, 0));
        }
    }
    m
}

fn rack_debris() -> Vec<(&'static str, Model)> {
    let mut a = Model::new([-0.6, 0.0, -0.2], [0.6, 0.2, 0.2]);
    a.part("spear");
    a.fill(&Rod { a: [-0.5, 0.04, 0.0], b: [0.35, 0.04, 0.05], r: 0.03 }, &plain(TIMBER));
    a.fill(&Rod { a: [0.35, 0.04, 0.05], b: [0.52, 0.04, 0.06], r: 0.045 }, &plain(IRON));
    let mut b = Model::new([-0.4, 0.0, -0.4], [0.4, 0.2, 0.4]);
    b.part("shield");
    b.fill(&Cyl::up([0.0, 0.0, 0.0], 0.28, 0.05), &|p, _| (if p[0].abs() < 0.05 || p[2].abs() < 0.05 { CREAM } else { RED }, 0));
    let mut c = Model::new([-0.5, 0.0, -0.2], [0.5, 0.2, 0.2]);
    c.part("rail");
    c.fill(&Cube { f: Frame::rot_y([0.0, 0.05, 0.0], 0.2), h: [0.35, 0.05, 0.05], r: 0.0 }, &plain(TIMBER));
    vec![("spear", a), ("shield", b), ("rail", c)]
}

pub fn weapon_rack() -> Def {
    Def { id: "weapon-rack", name: "Weapon rack", tms: false, breakable: true, footprint: [1.4, 0.6], hp: 35, plan: RACK_PLAN, build: rack_build, debris: rack_debris }
}

// ---------- dressing (not breakable) ----------

/// A lamp post: a stone foot, a timber post, an arm and a hanging lantern.
pub fn lamp_post() -> Model {
    let mut m = grid(0.6, 2.6, 0.4);
    m.part("A01");
    m.fill(&Cube::span([-0.2, 0.0, -0.2], [0.2, 0.3, 0.2]), &blocks(STONE, 0.4, 0.15));
    m.fill(&Cube::span([-0.08, 0.3, -0.08], [0.08, 2.4, 0.08]), &planks(TIMBER, 0.6, 1));
    m.fill(&Cube::span([-0.08, 2.25, -0.04], [0.5, 2.33, 0.04]), &plain(DARKWOOD));
    m.fill(&Rod { a: [0.0, 1.95, 0.0], b: [0.3, 2.27, 0.0], r: 0.03 }, &plain(DARKWOOD));
    super::market_stall::lantern(&mut m, [0.4, 2.0, 0.0]);
    m
}

/// A fire brazier on a stone pedestal; `frame` 0..3 picks the flame shape.
pub fn brazier(frame: u32) -> Model {
    let mut m = grid(0.5, 1.9, 0.5);
    m.part("A01");
    m.fill(&Lathe::up([0.0, 0.0, 0.0], &[(0.0, 0.3), (0.15, 0.3), (0.2, 0.2), (0.75, 0.16), (0.8, 0.25), (0.85, 0.25)]), &blocks(STONE, 0.3, 0.2));
    m.fill(&Lathe::up([0.0, 0.85, 0.0], &[(0.0, 0.18), (0.25, 0.38), (0.3, 0.4)]), &|p, _| (IRON, if p[1] > 1.1 { 1 } else { 0 }));
    m.cut(&Cyl::up([0.0, 1.05, 0.0], 0.32, 0.4));
    m.fill(&Cyl::up([0.0, 1.0, 0.0], 0.33, 0.08), &speckle(DARKWOOD, 0.5));
    // Flames: tongues that sway frame by frame.
    let sway = [0.0, 0.06, -0.05][(frame % 3) as usize];
    for (k, (x, z, h)) in [(0.0, 0.0, 0.55), (-0.14, 0.05, 0.35), (0.14, -0.04, 0.4), (0.05, 0.14, 0.3)].iter().enumerate() {
        let tip = [x + sway * (1.0 + k as f32 * 0.3), 1.08 + h + if frame % 3 == k as u32 % 3 { 0.08 } else { 0.0 }, *z];
        m.fill(&Lathe::up([*x, 1.06, *z], &[(0.0, 0.12), (0.1, 0.11), (tip[1] - 1.06, 0.02)]), &move |p, _| {
            let t = (p[1] - 1.06) / (tip[1] - 1.06);
            (FIRE, if t > 0.6 { 2 } else if t > 0.25 { 1 } else { 0 })
        });
    }
    m
}

/// A short stone bollard (harbour and gate).
pub fn bollard() -> Model {
    let mut m = grid(0.3, 0.8, 0.3);
    m.part("A01");
    m.fill(&Lathe::up([0.0, 0.0, 0.0], &[(0.0, 0.2), (0.5, 0.17), (0.55, 0.22), (0.65, 0.18)]), &speckle(IRON, 0.3));
    m
}

/// A clump of ivy and flowers on the ground (edges of beds and walls).
pub fn shrub(seed: i32) -> Model {
    let mut m = grid(0.6, 0.6, 0.6);
    m.part("A01");
    clump(&mut m, [0.0, 0.12, 0.0], 0.28, if seed % 2 == 0 { CREAM } else { PINK }, seed);
    clump(&mut m, [0.22, 0.08, 0.1], 0.18, GOLD, seed + 1);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakable_states_lose_material_or_change() {
        for d in [sack(), flower_box(), weapon_rack()] {
            let a = (d.build)(State::Intact, None).count();
            let c = (d.build)(State::Broken, None).count();
            assert!(c < a, "{}: {a} {c}", d.id);
            for (code, _, _) in d.plan {
                assert!((d.build)(State::Intact, Some(code)).count() > 0, "{} {code}", d.id);
            }
            assert!(!(d.debris)().is_empty());
        }
    }

    #[test]
    fn brazier_frames_differ() {
        assert_ne!(brazier(0).cells, brazier(1).cells);
        assert_ne!(brazier(1).cells, brazier(2).cells);
    }
}
