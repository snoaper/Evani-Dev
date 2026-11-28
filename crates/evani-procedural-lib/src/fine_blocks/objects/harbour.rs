//! Harbour pieces: the quay wall edge (cut stone dropping to the water,
//! coping stones, mooring rings, bollards) and the wooden pier on posts with
//! rope rails and mooring rings.
//!
//! Frame: metres, y up, the courtyard ground at y = 0 and the harbour water
//! at y = WATER (below it), front +Z (toward the camera and the open water).

use super::small::bollard;
use super::{no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;
use std::f32::consts::FRAC_PI_2;

/// Water level below the courtyard, metres.
pub const WATER: f32 = -1.2;

pub const QUAY_PLAN: &[PlanRow] = &[("A01", "quay face", 1), ("A02", "coping stones", 2), ("B01", "mooring rings", 3), ("B02", "bollards", 3)];

/// Length of one quay piece, metres.
pub const QUAY_L: f32 = 9.0;

/// One quay piece from x = 0 to QUAY_L, its face at z = 0.
pub fn quay(_s: State, only: Option<&'static str>) -> Model {
    let l = QUAY_L;
    let mut m = Model::new([-0.1, WATER - 0.2, -0.8], [l + 0.1, 0.9, 0.5]);
    m.only = only;
    m.part("A01");
    m.fill(&Cube::span([0.0, WATER - 0.2, -0.6], [l, 0.0, 0.0]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.6, 0.3)(p, n);
        // Wet, darker stone and weed near the water line.
        if p[1] < WATER + 0.35 {
            return (if rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, 5) > 0.6 { MOSS } else { mm }, b - 1);
        }
        (mm, b)
    });
    m.part("A02");
    m.fill(&Cube::span([0.0, 0.0, -0.6], [l, 0.15, 0.12]), &|p, n| {
        let (mm, b) = blocks(STONE, 0.9, 0.15)(p, n);
        (mm, b + 1)
    });
    m.part("B01");
    for k in 0..3 {
        let x = 1.5 + k as f32 * 3.0;
        m.fill(&Cube::span([x - 0.06, -0.45, 0.0], [x + 0.06, -0.3, 0.06]), &plain(IRON));
        m.fill(&Ring { f: Frame::rot_x([x, -0.55, 0.06], FRAC_PI_2), rr: 0.14, r: 0.035 }, &|p, _| (IRON, if p[0] < x { 1 } else { 0 }));
    }
    m.part("B02");
    let b = bollard();
    for x in [3.0f32, 6.0] {
        // Copy the bollard's voxels onto the coping.
        for kk in 0..b.n[2] {
            for jj in 0..b.n[1] {
                for ii in 0..b.n[0] {
                    let c = b.cells[b.idx(ii, jj, kk)];
                    if c.mat == EMPTY {
                        continue;
                    }
                    let p = b.centre(ii, jj, kk);
                    let q = [p[0] + x, p[1] + 0.15, p[2] - 0.25];
                    let i = ((q[0] - m.lo[0]) / VOX) as i32;
                    let j = ((q[1] - m.lo[1]) / VOX) as i32;
                    let k = ((q[2] - m.lo[2]) / VOX) as i32;
                    if i >= 0 && j >= 0 && k >= 0 && (i as usize) < m.n[0] && (j as usize) < m.n[1] && (k as usize) < m.n[2] && m.only.is_none_or(|o| o == "B02") {
                        let id = m.idx(i as usize, j as usize, k as usize);
                        m.cells[id] = c;
                    }
                }
            }
        }
    }
    m
}

pub fn quay_def() -> Def {
    Def { id: "quay", name: "Harbour quay edge", tms: false, breakable: false, footprint: [QUAY_L, 0.6], hp: 0, plan: QUAY_PLAN, build: quay, debris: no_debris }
}

pub const PIER_PLAN: &[PlanRow] = &[("A01", "deck planks", 1), ("A02", "posts", 1), ("B01", "rope rails", 2), ("B02", "mooring rings", 3)];

/// The pier: a ramp down from the quay, then a deck along x in front of it.
pub const PIER_L: f32 = 8.0;
pub const PIER_W: f32 = 2.0;
pub const DECK_Y: f32 = -0.45;
/// The deck runs from z = PIER_Z0 to PIER_Z0 + PIER_W in front of the quay.
pub const PIER_Z0: f32 = 1.0;

fn post(m: &mut Model, x: f32, z: f32, top: f32) {
    m.fill(&Cyl::up([x, WATER - 0.2, z], 0.13, top - WATER + 0.2), &|p, _| {
        let wet = p[1] < WATER + 0.25;
        (if wet { DARKWOOD } else { TIMBER }, if ((p[1] / 0.3).fract()) < 0.15 { -1 } else { 0 })
    });
    m.fill(&Cyl::up([x, top, z], 0.15, 0.05), &|_, _| (DARKWOOD, 1));
}

/// A sagging rope between two post tops.
fn rope(m: &mut Model, a: V3, b: V3) {
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 - 0.15, (a[2] + b[2]) / 2.0];
    m.fill(&Rod { a, b: mid, r: 0.035 }, &plain(ROPE));
    m.fill(&Rod { a: mid, b, r: 0.035 }, &plain(ROPE));
}

pub fn pier(_s: State, only: Option<&'static str>) -> Model {
    let (l, w, y, z0) = (PIER_L, PIER_W, DECK_Y, PIER_Z0);
    let mut m = Model::new([-0.3, WATER - 0.3, -0.2], [l + 0.3, 0.9, z0 + w + 0.4]);
    m.only = only;
    m.part("A01");
    // Ramp from the quay top down to the deck at the left end.
    let ramp_len = z0;
    let ang = ((0.0 - y) / ramp_len).atan();
    let ramp_c = [1.2, y / 2.0, ramp_len / 2.0];
    m.fill(&Cube { f: Frame::rot_x(ramp_c, ang), h: [0.7, 0.05, ramp_len / ang.cos() / 2.0], r: 0.0 }, &planks(TIMBER, 0.25, 2));
    m.fill(&Cube::span([0.0, y - 0.1, z0], [l, y, z0 + w]), &|p, n| {
        let (mm, b) = planks(TIMBER, 0.25, 0)(p, n);
        // Nail rows over the joists.
        let nail = ((p[2] - z0 - 0.15) / 0.85).fract() < 0.06 && ((p[0] / 0.25).fract() - 0.5).abs() < 0.2;
        (if nail { IRON } else { mm }, b)
    });
    // Joists under the deck edge.
    m.fill(&Cube::span([0.0, y - 0.25, z0 + w - 0.1], [l, y - 0.1, z0 + w]), &plain(DARKWOOD));
    m.part("A02");
    let xs: Vec<f32> = (0..=4).map(|k| 0.1 + k as f32 * (l - 0.2) / 4.0).collect();
    for &x in &xs {
        post(&mut m, x, z0 + w + 0.05, y + 0.55);
        post(&mut m, x, z0 + 0.05, y + 0.1);
    }
    m.part("B01");
    for wx in xs.windows(2) {
        rope(&mut m, [wx[0], y + 0.5, z0 + w + 0.05], [wx[1], y + 0.5, z0 + w + 0.05]);
    }
    m.part("B02");
    for &x in &[xs[1], xs[3]] {
        m.fill(&Ring { f: Frame::rot_x([x, y - 0.35, z0 + w + 0.2], FRAC_PI_2), rr: 0.12, r: 0.03 }, &plain(IRON));
    }
    m
}

pub fn pier_def() -> Def {
    Def { id: "pier", name: "Wooden pier with rope rails", tms: false, breakable: false, footprint: [PIER_L, PIER_W], hp: 0, plan: PIER_PLAN, build: pier, debris: no_debris }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harbour_parts_draw() {
        for d in [quay_def(), pier_def()] {
            for (code, _, _) in d.plan {
                assert!((d.build)(State::Intact, Some(code)).count() > 0, "{} {code}", d.id);
            }
        }
    }
}
