//! Harbour sail boat (TMS hero object; moored, not breakable).
//!
//! Frame: metres, y up, the WATERLINE at y = 0 (the scene sets it on the
//! harbour water), keel along x with the bow toward +x, the sail facing +Z
//! (the camera), origin at the hull's centre on the waterline.
//! Reference sheet: work/boat-build/ref/sheet.png.

use super::{no_debris, Def, PlanRow, State};
use crate::pal::*;
use crate::vox::*;

pub mod bp {
    /// Hull: half-length, half-beam, depth, sheer (gunwale) height above water.
    pub const HALF_L: f32 = 2.5;
    pub const HALF_B: f32 = 0.9;
    pub const DEPTH: f32 = 0.75;
    pub const SHEER: f32 = 0.7;
    /// Strake height (the clinker planks).
    pub const STRAKE: f32 = 0.15;
    /// Mast: x position, height above water; yard height; sail box.
    pub const MAST_X: f32 = 0.4;
    pub const MAST_H: f32 = 4.9;
    pub const YARD_Y: f32 = 4.4;
    pub const SAIL: (f32, f32, f32, f32) = (-0.75, 1.55, 2.0, 4.35);
    pub const RADIUS: f32 = 3.2;
}

pub const PLAN: &[PlanRow] = &[
    ("A01", "hull planks", 1),
    ("A02", "keel and bow post", 1),
    ("A03", "gunwale and top strake", 2),
    ("A04", "thwart seats", 3),
    ("B01", "mast and yard", 4),
    ("B02", "square sail", 5),
    ("B03", "rigging ropes", 5),
    ("B04", "steering oar", 4),
];

/// Half-beam of the hull at a point along the keel (pointed ends).
fn beam(x: f32) -> f32 {
    let t = (x / bp::HALF_L).clamp(-1.0, 1.0);
    bp::HALF_B * (1.0 - t * t).max(0.0).powf(0.6)
}

/// The hull as a shape: a pointed boat section whose sides flare upward.
struct Hull {
    grow: f32,
}

impl Shape for Hull {
    fn sdf(&self, p: V3) -> f32 {
        let b = beam(p[0]) + self.grow;
        // Depth below water at this x: the keel rises toward the ends.
        let t = (p[0] / bp::HALF_L).clamp(-1.0, 1.0);
        let keel = -(bp::DEPTH - 0.6 * t * t * bp::DEPTH) - self.grow;
        let sheer = bp::SHEER + 0.35 * t * t * t.signum().max(0.0) + 0.2 * t * t + self.grow;
        // A rounded V: the half-beam shrinks toward the keel.
        let h = ((p[1] - keel) / (sheer - keel)).clamp(0.0, 1.0);
        let w = b * (h.sqrt());
        let side = p[2].abs() - w;
        let bottom = keel - p[1];
        let top = p[1] - sheer;
        let ends = p[0].abs() - bp::HALF_L - self.grow;
        side.max(bottom).max(top).max(ends) * 0.7
    }
    fn bounds(&self) -> (V3, V3) {
        ([-bp::HALF_L - 0.2, -bp::DEPTH - 0.2, -bp::HALF_B - 0.2], [bp::HALF_L + 0.2, bp::SHEER + 0.6, bp::HALF_B + 0.2])
    }
}

fn strakes(p: V3, _n: V3) -> (Mat, i8) {
    let r = (p[1] + 1.0) / bp::STRAKE;
    let f = r - r.floor();
    let k = r.floor() as i32;
    (TIMBER, if f < 0.25 { -1 } else if hash(k, 2, 3).is_multiple_of(3) { 1 } else { 0 })
}

fn a01_hull(m: &mut Model) {
    m.part("A01");
    m.fill(&Hull { grow: 0.0 }, &strakes);
    // Hollow it out, leaving one-voxel planking and a floor.
    m.cut(&Clip { s: Hull { grow: -0.1 }, lo: [-3.0, -0.25, -2.0], hi: [3.0, 2.0, 2.0] });
    // Below the water nothing shows: keep the hull from the waterline up.
    m.cut(&Cube::span([-4.0, -2.0, -2.0], [4.0, -0.1, 2.0]));
}

fn a02_keel(m: &mut Model) {
    m.part("A02");
    // The bow post sweeps up and curls; a lower stern post.
    let bow = [[2.3, 0.4, 0.0], [2.6, 0.9, 0.0], [2.7, 1.35, 0.0], [2.55, 1.6, 0.0], [2.4, 1.5, 0.0]];
    for w in bow.windows(2) {
        m.fill(&Rod { a: w[0], b: w[1], r: 0.08 }, &|_, _| (DARKWOOD, 1));
    }
    m.fill(&Rod { a: [-2.35, 0.3, 0.0], b: [-2.65, 1.1, 0.0], r: 0.08 }, &|_, _| (DARKWOOD, 1));
}

fn a03_gunwale(m: &mut Model) {
    m.part("A03");
    // The top strake: a painted red-brown band under a dark rail.
    m.fill(&Clip { s: Hull { grow: 0.05 }, lo: [-3.0, bp::SHEER - 0.25, -2.0], hi: [3.0, 2.0, 2.0] }, &|p, _| {
        if p[1] > bp::SHEER + 0.25 * (p[0] / bp::HALF_L).powi(2) - 0.05 {
            (DARKWOOD, 1)
        } else {
            (RED, -1)
        }
    });
    m.cut(&Clip { s: Hull { grow: -0.1 }, lo: [-3.0, -0.25, -2.0], hi: [3.0, 2.0, 2.0] });
}

fn a04_thwarts(m: &mut Model) {
    m.part("A04");
    for x in [-1.0, 1.1] {
        let w = beam(x) - 0.05;
        m.fill(&Cube::span([x - 0.15, 0.4, -w], [x + 0.15, 0.45, w]), &planks(TIMBER, 0.15, 0));
    }
}

fn b01_mast(m: &mut Model) {
    m.part("B01");
    m.fill(&Cyl::up([bp::MAST_X, -0.2, 0.0], 0.08, bp::MAST_H + 0.2), &planks(TIMBER, 1.0, 1));
    m.fill(&Rod { a: [bp::SAIL.0 - 0.1, bp::YARD_Y, 0.08], b: [bp::SAIL.1 + 0.1, bp::YARD_Y, 0.08], r: 0.05 }, &plain(DARKWOOD));
    m.fill(&Blob::ball([bp::MAST_X, bp::MAST_H, 0.0], 0.08), &plain(DARKWOOD));
}

fn b02_sail(m: &mut Model) {
    m.part("B02");
    let (x0, x1, y0, y1) = bp::SAIL;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    // The cloth hangs one voxel thick just in front of the mast.
    let cloth = Cube::span([x0, y0, 0.1], [x1, y1, 0.15]);
    m.fill(&cloth, &move |p, _| {
        let u = (p[0] - cx) / hx;
        let v = (p[1] - cy) / hy;
        let d1 = (u - v * 0.9).abs();
        let d2 = (u + v * 0.9).abs();
        let crest = (d1 < 0.13 || d2 < 0.13) && v.abs() < 0.62;
        let guard = (v + 0.32).abs() < 0.05 && u.abs() < 0.42;
        let seam = ((p[1] - y0) / 0.45).fract() < 0.1;
        if crest || guard {
            (RED, 0)
        } else if u.abs() > 0.94 || v.abs() > 0.95 {
            (CREAM, -1)
        } else {
            (CREAM, if seam { -1 } else { 0 })
        }
    });
}

fn b03_rigging(m: &mut Model) {
    m.part("B03");
    let top = [bp::MAST_X, bp::MAST_H - 0.1, 0.0];
    for b in [[2.5, 1.45, 0.0], [-2.6, 1.0, 0.0], [bp::MAST_X - 0.3, bp::SHEER, bp::HALF_B - 0.05], [bp::MAST_X - 0.3, bp::SHEER, -bp::HALF_B + 0.05]] {
        m.fill(&Rod { a: top, b, r: 0.025 }, &plain(ROPE));
    }
    // Sheet line from the sail's foot to the stern.
    m.fill(&Rod { a: [bp::SAIL.0, bp::SAIL.2, 0.12], b: [-2.0, 0.75, 0.3], r: 0.025 }, &plain(ROPE));
}

fn b04_oar(m: &mut Model) {
    m.part("B04");
    m.fill(&Rod { a: [-2.2, 1.1, 0.45], b: [-2.85, -0.05, 0.75], r: 0.04 }, &plain(TIMBER));
    m.fill(&Cube { f: Frame::rot_z([-2.8, 0.05, 0.75], 1.05), h: [0.2, 0.08, 0.026], r: 0.0 }, &plain(TIMBER));
}

pub fn build(_s: State, only: Option<&'static str>) -> Model {
    let mut m = Model::new([-3.2, -0.2, -1.2], [3.2, bp::MAST_H + 0.3, 1.2]);
    m.only = only;
    a01_hull(&mut m);
    a02_keel(&mut m);
    a03_gunwale(&mut m);
    a04_thwarts(&mut m);
    b01_mast(&mut m);
    b02_sail(&mut m);
    b03_rigging(&mut m);
    b04_oar(&mut m);
    m
}

pub fn def() -> Def {
    Def {
        id: "boat",
        name: "Harbour sail boat",
        tms: true,
        breakable: false,
        footprint: [bp::HALF_L * 2.0, bp::HALF_B * 2.0],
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
    fn length_and_mast_match_the_blueprint() {
        let (lo, hi) = build(State::Intact, Some("A01")).filled_bounds().unwrap();
        assert!(((hi[0] - lo[0]) - 2.0 * bp::HALF_L).abs() < 0.2, "{}", hi[0] - lo[0]);
        let (_, hi) = build(State::Intact, Some("B01")).filled_bounds().unwrap();
        assert!((hi[1] - bp::MAST_H - 0.08).abs() < 0.08, "{}", hi[1]);
    }
}
