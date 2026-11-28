//! Courtyard dressing that brings the scenes close to the owner's image 4:
//! raised stone flower beds, stacked crate and barrel piles, the dock crane
//! with its hanging cargo net, the rope-post quay fence and the low
//! foreground battlement. Static scenery (solid, not breakable): the
//! breakable crates, barrels and sacks stay single props.
//!
//! Frame: metres, y up, ground y = 0, front +Z, origin at the footprint centre.

use super::{barrel, crate_box, grid, small, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

/// Copy every filled voxel of `src` into `dst`, moved by `off` (metres).
pub fn stamp(dst: &mut Model, src: &Model, off: V3) {
    for k in 0..src.n[2] {
        for j in 0..src.n[1] {
            for i in 0..src.n[0] {
                let c = src.cells[src.idx(i, j, k)];
                if c.mat == EMPTY {
                    continue;
                }
                let w = add(mul(src.centre(i, j, k), src.scale), off);
                let d = [((w[0] - dst.lo[0]) / VOX).floor(), ((w[1] - dst.lo[1]) / VOX).floor(), ((w[2] - dst.lo[2]) / VOX).floor()];
                if d.iter().zip(dst.n.iter()).any(|(v, n)| *v < 0.0 || *v >= *n as f32) {
                    continue;
                }
                let id = dst.idx(d[0] as usize, d[1] as usize, d[2] as usize);
                dst.cells[id] = c;
            }
        }
    }
}

// ---------- raised stone flower bed ----------

pub const BED_PLAN: &[PlanRow] = &[("A01", "plinth course", 1), ("A02", "stone body", 1), ("A03", "coping", 2), ("B01", "soil and flowers", 3), ("B02", "spilling ivy", 4)];
pub const BED_L: f32 = 2.6;
pub const BED_D: f32 = 1.4;
pub const BED_H: f32 = 1.1;

/// A waist-high cut-stone bed packed with flowers, ivy spilling down its face.
pub fn raised_bed_sized(l: f32, seed: i32, only: Option<&'static str>) -> Model {
    let (hl, hd, h) = (l / 2.0, BED_D / 2.0, BED_H);
    let mut m = grid(hl + 0.2, h + 0.5, hd + 0.2);
    m.only = only;
    m.part("A01");
    m.fill(&Cube::span([-hl - 0.06, 0.0, -hd - 0.06], [hl + 0.06, 0.22, hd + 0.06]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.6, 0.22)(p, n);
        (if n[1] < 0.5 && rnd((p[0] / VOX) as i32, (p[2] / VOX) as i32, 5) > 0.8 { MOSS } else { mm }, b - 1)
    });
    m.part("A02");
    m.fill(&Cube::span([-hl, 0.22, -hd], [hl, h - 0.12, hd]), &blocks(STONE, 0.5, 0.33));
    m.part("A03");
    m.fill(&Cube::span([-hl - 0.06, h - 0.12, -hd - 0.06], [hl + 0.06, h, hd + 0.06]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.7, 0.12)(p, n);
        (mm, b + if n[1] > 0.5 { 1 } else { 0 })
    });
    m.cut(&Cube::span([-hl + 0.12, h - 0.2, -hd + 0.12], [hl - 0.12, h + 0.6, hd - 0.12]));
    m.part("B01");
    m.fill(&Cube::span([-hl + 0.12, h - 0.25, -hd + 0.12], [hl - 0.12, h - 0.05, hd - 0.12]), &speckle(SOIL, 0.5));
    let mut x = -hl + 0.3;
    let mut k = 0;
    while x < hl - 0.2 {
        for z in [-hd + 0.35, hd - 0.35] {
            let f = match (k + seed).rem_euclid(3) {
                0 => CREAM,
                1 => PINK,
                _ => GOLD,
            };
            let r = 0.2 + rnd(k, seed, 3) * 0.08;
            super::planter::clump(&mut m, [x + (rnd(k, seed, 1) - 0.5) * 0.15, h + 0.05, z], r, f, k * 7 + seed);
            k += 1;
        }
        x += 0.42;
    }
    m.part("B02");
    // Ivy tumbling over the front edge and down the face in uneven strands.
    let front = hd + 0.08;
    for s in 0..((l / 0.5) as i32) {
        if rnd(s, seed, 9) < 0.45 {
            continue;
        }
        let sx = -hl + 0.25 + s as f32 * 0.5 + (rnd(s, seed, 2) - 0.5) * 0.2;
        let drop = 0.35 + rnd(s, seed, 4) * 0.5;
        let mut y = h + 0.02;
        while y > h - drop {
            let ss = s;
            m.fill(&Blob::at([sx + (rnd(ss, (y * 20.0) as i32, seed) - 0.5) * 0.1, y, front], [0.1, 0.09, 0.06]), &move |p, _| {
                let v = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, ss + seed);
                (if v > 0.9 { PINK } else { IVY }, if v < 0.3 { -1 } else if v > 0.75 { 1 } else { 0 })
            });
            y -= 0.1;
        }
    }
    m
}

fn raised_bed_build(_s: State, only: Option<&'static str>) -> Model {
    raised_bed_sized(BED_L, 0, only)
}

pub fn raised_bed_def() -> Def {
    Def { id: "raised-bed", name: "Raised stone flower bed", tms: false, breakable: false, footprint: [BED_L + 0.12, BED_D + 0.12], hp: 0, plan: BED_PLAN, build: raised_bed_build, debris: super::no_debris }
}

// ---------- crate and barrel piles ----------

pub const PILE_PLAN: &[PlanRow] = &[("A01", "ground row", 1), ("A02", "stacked top", 2), ("B01", "sacks", 3)];

/// Two piles: 0 = two crates with one stacked on top, a barrel and a sack;
/// 1 = a barrel cluster round a crate with a barrel stood on it, and sacks.
pub fn pile(variant: u32, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-2.0, 0.0, -1.2], [2.0, 2.2, 1.3]);
    m.only = only;
    let crate_m = (crate_box::build)(State::Intact, None);
    let barrel_m = (barrel::build)(State::Intact, None);
    let sack_m = (small::sack().build)(State::Intact, None);
    let top = crate_box::bp::H + crate_box::bp::BOARD;
    let parts: Vec<(&'static str, &Model, V3)> = if variant == 0 {
        vec![
            ("A01", &crate_m, [-0.47, 0.0, 0.0]),
            ("A01", &crate_m, [0.47, 0.0, 0.05]),
            ("A01", &barrel_m, [1.35, 0.0, 0.15]),
            ("A02", &crate_m, [0.0, top, -0.05]),
            ("B01", &sack_m, [-1.3, 0.0, 0.35]),
        ]
    } else {
        vec![
            ("A01", &barrel_m, [-0.45, 0.0, -0.25]),
            ("A01", &barrel_m, [0.2, 0.0, -0.3]),
            ("A01", &barrel_m, [-0.15, 0.0, 0.35]),
            ("A01", &crate_m, [1.0, 0.0, -0.1]),
            ("A02", &barrel_m, [1.0, top, -0.15]),
            ("B01", &sack_m, [0.75, 0.0, 0.7]),
            ("B01", &sack_m, [-1.05, 0.0, 0.3]),
        ]
    };
    for (code, src, off) in parts {
        m.part(code);
        if m.only.is_none_or(|o| o == code) {
            stamp(&mut m, src, off);
        }
    }
    m
}

fn pile_build(_s: State, only: Option<&'static str>) -> Model {
    pile(0, only)
}

pub fn pile_def() -> Def {
    Def { id: "crate-pile", name: "Crate and barrel pile", tms: false, breakable: false, footprint: [3.4, 1.4], hp: 0, plan: PILE_PLAN, build: pile_build, debris: super::no_debris }
}

// ---------- dock crane with a hanging cargo net ----------

pub const CRANE_PLAN: &[PlanRow] = &[
    ("A01", "stone footing", 1),
    ("A02", "mast and brace", 1),
    ("A03", "jib arm", 2),
    ("B01", "winch drum", 3),
    ("B02", "ropes and pulley", 3),
    ("C01", "cargo net and load", 4),
];
pub const CRANE_MAST: f32 = 4.4;
pub const CRANE_REACH: f32 = 2.8;

pub fn crane(_s: State, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-1.1, 0.0, -1.0], [CRANE_REACH + 1.0, CRANE_MAST + 0.8, 1.0]);
    m.only = only;
    let wood = |p: V3, n: V3| planks(TIMBER, 0.12, if n[1].abs() > 0.5 { 0 } else { 1 })(p, n);
    m.part("A01");
    m.fill(&Cube::span([-0.7, 0.0, -0.7], [0.7, 0.4, 0.7]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.45, 0.2)(p, n);
        (mm, b + if n[1] > 0.5 { 1 } else { 0 })
    });
    m.part("A02");
    m.fill(&Cube::span([-0.15, 0.4, -0.15], [0.15, CRANE_MAST, 0.15]), &|p, n| {
        let (mm, b) = planks(TIMBER, 0.3, 1)(p, n);
        (mm, b + if ((p[1] / 0.9).fract()) < 0.06 { -1 } else { 0 })
    });
    // Iron bands on the mast and a cap.
    for y in [1.0, 2.4, 3.8] {
        m.fill(&Cube::span([-0.17, y, -0.17], [0.17, y + 0.06, 0.17]), &|_, _| (IRON, 0));
    }
    m.fill(&Cube::span([-0.2, CRANE_MAST, -0.2], [0.2, CRANE_MAST + 0.1, 0.2]), &|_, _| (DARKWOOD, 1));
    // A raking brace from the footing up to the jib.
    m.fill(&Rod { a: [0.55, 0.4, 0.0], b: [1.4, CRANE_MAST - 0.55, 0.0], r: 0.08 }, &wood);
    m.part("A03");
    let tip = [CRANE_REACH, CRANE_MAST + 0.35, 0.0];
    m.fill(&Rod { a: [-0.45, CRANE_MAST - 0.3, 0.0], b: tip, r: 0.11 }, &wood);
    // A counterweight box behind the mast.
    m.fill(&Cube::span([-0.85, CRANE_MAST - 0.65, -0.18], [-0.35, CRANE_MAST - 0.2, 0.18]), &planks(DARKWOOD, 0.15, 0));
    m.part("B01");
    m.fill(&Cyl::along_z([0.0, 1.0, 0.32], 0.2, 0.36), &|p, _| (ROPE, if ((p[0] * 30.0).sin()) > 0.6 { -1 } else { 0 }));
    m.fill(&Rod { a: [0.0, 1.0, 0.55], b: [0.25, 1.25, 0.6], r: 0.03 }, &|_, _| (IRON, 1));
    m.part("B02");
    m.fill(&Cyl::along_z([tip[0], tip[1] - 0.05, 0.0], 0.12, 0.12), &|_, _| (IRON, 1));
    let hook = [tip[0], 1.95, 0.0];
    m.fill(&Rod { a: [tip[0], tip[1] - 0.1, 0.0], b: hook, r: 0.03 }, &plain(ROPE));
    m.fill(&Rod { a: [0.0, 1.1, 0.32], b: [0.2, CRANE_MAST - 0.25, 0.1], r: 0.025 }, &plain(ROPE));
    m.fill(&Rod { a: [0.2, CRANE_MAST - 0.25, 0.1], b: tip, r: 0.025 }, &plain(ROPE));
    m.part("C01");
    // The net: a rope mesh bag round crates and a sack, gathered at the hook.
    let c = [tip[0], 1.25, 0.0];
    m.fill(&Cube::span([c[0] - 0.3, c[1] - 0.45, -0.25], [c[0] + 0.1, c[1] - 0.05, 0.15]), &planks(TIMBER, 0.15, 0));
    m.fill(&Blob::at([c[0] + 0.22, c[1] - 0.2, 0.05], [0.2, 0.25, 0.2]), &speckle(BURLAP, 0.4));
    m.fill(&Cyl::up([c[0] - 0.12, c[1] - 0.05, -0.05], 0.2, 0.42), &|p, _| (DARKWOOD, if (p[1] * 12.0).fract() < 0.2 { -1 } else { 0 }));
    m.fill(&Blob::at([c[0] - 0.05, c[1], 0.0], [0.48, 0.55, 0.42]), &|p, _| {
        let a = ((p[0] + p[1]) / 0.14).fract();
        let b = ((p[0] - p[1] + p[2]) / 0.14).fract();
        if a < 0.17 || b < 0.17 {
            (ROPE, if a < 0.08 { 0 } else { -1 })
        } else {
            (EMPTY, 0)
        }
    });
    m.fill(&Rod { a: [c[0] - 0.05, c[1] + 0.5, 0.0], b: hook, r: 0.05 }, &plain(ROPE));
    m
}

pub fn crane_def() -> Def {
    Def { id: "dock-crane", name: "Dock crane with cargo net", tms: false, breakable: false, footprint: [1.4, 1.4], hp: 0, plan: CRANE_PLAN, build: crane, debris: super::no_debris }
}

// ---------- rope-post quay fence ----------

pub const FENCE_PLAN: &[PlanRow] = &[("A01", "posts", 1), ("B01", "sagging ropes", 2), ("B02", "rope lashings", 3)];
pub const FENCE_STEP: f32 = 1.6;

/// Posts every `FENCE_STEP` along x from 0 to `len`, with two sagging ropes.
pub fn rope_fence_len(len: f32, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-0.3, 0.0, -0.3], [len + 0.3, 1.25, 0.3]);
    m.only = only;
    let n = (len / FENCE_STEP).round().max(1.0) as usize;
    let step = len / n as f32;
    let xs: Vec<f32> = (0..=n).map(|k| k as f32 * step).collect();
    m.part("A01");
    for (k, x) in xs.iter().enumerate() {
        let x = *x;
        m.fill(&Cyl::up([x, 0.0, 0.0], 0.12, 1.0), &move |p, _| (if p[1] < 0.15 { DARKWOOD } else { TIMBER }, if ((p[1] / 0.25 + k as f32 * 0.3).fract()) < 0.12 { -1 } else { 0 }));
        m.fill(&Lathe::up([x, 1.0, 0.0], &[(0.0, 0.13), (0.08, 0.1), (0.14, 0.0)]), &|_, _| (DARKWOOD, 1));
    }
    m.part("B01");
    for w in xs.windows(2) {
        for (y, sag) in [(0.85, 0.22), (0.5, 0.12)] {
            let a = [w[0] + 0.12, y, 0.08];
            let b = [w[1] - 0.12, y, 0.08];
            let mid = [(a[0] + b[0]) / 2.0, y - sag, 0.1];
            let q1 = [(a[0] + mid[0]) / 2.0, y - sag * 0.75, 0.09];
            let q2 = [(mid[0] + b[0]) / 2.0, y - sag * 0.75, 0.09];
            for (s, e) in [(a, q1), (q1, mid), (mid, q2), (q2, b)] {
                m.fill(&Rod { a: s, b: e, r: 0.04 }, &|p, _| (ROPE, if ((p[0] / 0.08).fract()) < 0.3 { -1 } else { 0 }));
            }
        }
    }
    m.part("B02");
    for x in &xs {
        for y in [0.85, 0.5] {
            m.fill(&Cyl::up([*x, y - 0.05, 0.0], 0.15, 0.1), &|_, _| (ROPE, 0));
        }
    }
    m
}

fn fence_build(_s: State, only: Option<&'static str>) -> Model {
    rope_fence_len(4.8, only)
}

pub fn fence_def() -> Def {
    Def { id: "rope-fence", name: "Rope-post quay fence", tms: false, breakable: false, footprint: [4.8, 0.3], hp: 0, plan: FENCE_PLAN, build: fence_build, debris: super::no_debris }
}

// ---------- low foreground battlement ----------

pub const PARAPET_PLAN: &[PlanRow] = &[("A01", "parapet wall", 1), ("A02", "merlons", 2), ("B01", "moss and ivy", 3)];

/// A low crenellated wall along x (0..len), face at z = 0, for the arena's front edge.
pub fn parapet(len: f32, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-0.1, 0.0, -0.8], [len + 0.1, 1.9, 0.2]);
    m.only = only;
    m.part("A01");
    m.fill(&Cube::span([0.0, 0.0, -0.7], [len, 1.0, 0.0]), &super::walls::wall_paint);
    m.fill(&Cube::span([0.0, 0.9, -0.75], [len, 1.05, 0.05]), &|_, n| (STONE, if n[1] > 0.5 { 1 } else { 0 }));
    m.part("A02");
    let mut x = 0.2;
    while x + 0.6 <= len {
        m.fill(&Cube::span([x, 1.05, -0.7], [x + 0.6, 1.7, 0.0]), &|p, n| {
            let (mm, b) = blocks(STONE, 0.6, 0.32)(p, n);
            (mm, b + if n[1] > 0.5 { 1 } else { 0 })
        });
        x += 1.2;
    }
    m.part("B01");
    for (k, sx) in [0.9f32, len * 0.55, len - 1.0].iter().enumerate() {
        m.fill(&Blob::at([*sx, 0.75, 0.04], [0.35, 0.3, 0.08]), &move |p, _| {
            let v = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, k as i32 + 70);
            (IVY, if v < 0.3 { -1 } else if v > 0.8 { 1 } else { 0 })
        });
    }
    m
}

fn parapet_build(_s: State, only: Option<&'static str>) -> Model {
    parapet(6.0, only)
}

pub fn parapet_def() -> Def {
    Def { id: "battlement", name: "Low foreground battlement", tms: false, breakable: false, footprint: [6.0, 0.7], hp: 0, plan: PARAPET_PLAN, build: parapet_build, debris: super::no_debris }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yard_objects_draw_every_part() {
        for d in [raised_bed_def(), pile_def(), crane_def(), fence_def(), parapet_def()] {
            for (code, _, _) in d.plan {
                assert!((d.build)(State::Intact, Some(code)).count() > 0, "{} {code}", d.id);
            }
        }
    }

    #[test]
    fn piles_hold_whole_props_and_stand_on_the_ground() {
        let one = (crate_box::build)(State::Intact, None).count();
        for v in 0..2 {
            let m = pile(v, None);
            assert!(m.count() > 2 * one, "pile {v}: {}", m.count());
            let (lo, hi) = m.filled_bounds().unwrap();
            assert!(lo[1].abs() < 0.06 && hi[1] > 1.5, "pile {v}: {lo:?} {hi:?}");
        }
    }

    #[test]
    fn the_crane_net_hangs_below_the_jib() {
        let (_, hi) = crane(State::Intact, Some("A03")).filled_bounds().unwrap();
        let (nlo, nhi) = crane(State::Intact, Some("C01")).filled_bounds().unwrap();
        assert!(hi[1] > CRANE_MAST && nhi[1] < hi[1] - 1.5 && nlo[1] > 0.4, "{hi:?} {nlo:?} {nhi:?}");
    }
}
