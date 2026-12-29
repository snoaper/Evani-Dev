//! Oceans (`water-oceans`, Evani.commons column 145, photoreal): the open
//! sea as a player standing at its edge meets it, built from its blocks
//! (catalog/procedural/blocks.json) and drawn by the engine's spectral sea.
//!
//! * Its surface is the ocean waves block (`water-ocean-waves`, merged: both
//!   are drawn by the spectral sea, so the sea wears the waves' folded
//!   photoreal recipe as its own; `linked::recipe`).
//! * Its edge is its own: the sea's straight beach ([`Edge`]): the bed rises
//!   out of the water at a gentle slope, so the waves shrink and steepen over
//!   the shallows, the water thins to nothing at the waterline and its clear
//!   shallows show the bed through them. A host draws the bed as its own
//!   ground ([`Edge::bed_rotation`], [`Edge::ground`]); the sea reads it
//!   through the water.
//! * The wave foam block (`water-wave-foam`, a part) lies on the bed under
//!   the shallows ([`Edge::foam`]): its sheet takes the bed's tilt, its front
//!   (the fresh froth) faces the land at the waterline and its lace trails
//!   out to sea under the clear shallow water, fading by its reach; the
//!   sea's own swash runs up over its front. Its water is the bed's tone
//!   ([`BED`]), so only its foam shows.
//! * The dynamic sky dome and the distance fog are parts: the sky lights the
//!   water and the sea mirrors it; the fog's reach is set for the open sea
//!   ([`FOG`]) so only the far water and the horizon haze over.
//!
//! Every value here is the composite's own: how its blocks are laid and
//! fitted together. No block's own look is drawn or changed here. Written
//! fresh for Evani.Dev.

use evani_core::params::ParamValue;

/// The beach's rise per metre by default: a sand shelf steep enough that
/// the open sea's chop stands close in and the breakers break 15 to 40 m out
/// (round 2; 0.03 before kept the near sea a smooth shoal of swell rows).
pub const SLOPE: f32 = 0.06;
/// The bed's tone (linear): plain sand, the staging under the water's edge
/// and the foam sheet's water, so the sheet's edges vanish into the bed.
pub const BED: [f32; 3] = [0.4, 0.36, 0.29];
/// Where the foam sheet's front lies (m up the bed from the waterline;
/// negative: out over the shallows): just up the beach, under the swash.
pub const FOAM_FRONT: f32 = 0.6;
/// The foam sheet's base from the bed (m, along its normal): 4 cm under it,
/// so its low swell (5 to 17 cm over its base) lies 1 to 13 cm over the bed.
pub const FOAM_SINK: f32 = -0.04;
/// The foam sheet's width (m, square): wide enough along the waterline for
/// the view, and deep enough that its far edge lies under water too deep to
/// see the bed through; how far out its lace reaches (m).
pub const FOAM_SIZE: f32 = 80.0;
pub const FOAM_REACH: f32 = 16.0;
/// The fresh froth's depth (the block's `fresh`, 0 to 2): a thin band about
/// a metre deep along the waterline.
pub const FOAM_FRESH: f32 = 0.35;
/// The distance fog over the open sea: four of the fog block's own params
/// (the rest is its folded recipe). Clear for the first few hundred metres,
/// a light sea haze that whitens only the last kilometres to the horizon,
/// in a low layer over the water with a trace aloft.
/// (Round 2: the fog's far mist, `lie`, is a staging's 60 m mist that
/// greyed every bit of sea past it into a flat slab under the horizon: off
/// over the open sea, so the sea under the horizon stays dark blue.)
pub const FOG: [(&str, f32); 5] = [
    ("procedural.sky.distance_fog.start", 1500.0),
    ("procedural.sky.distance_fog.visibility", 40_000.0),
    ("procedural.sky.distance_fog.height", 160.0),
    ("procedural.distance_fog.aloft", 0.004),
    ("procedural.distance_fog.lie", 0.0),
];

/// The sea's straight edge: a point on the waterline, the way to the land
/// (a unit vector over plan x, z) and the bed's rise per metre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub waterline: [f32; 2],
    pub land: [f32; 2],
    pub slope: f32,
}

impl Edge {
    /// The edge through `waterline` (plan x, z), the land lying `heading`
    /// degrees round from +z towards -x (0: the land behind a player who
    /// looks along -z; 25: behind and to the left, so the waterline runs
    /// from near on the right to far on the left).
    pub fn new(waterline: [f32; 2], heading: f32, slope: f32) -> Self {
        let h = heading.to_radians();
        Self { waterline, land: [-h.sin(), h.cos()], slope: slope.max(0.0) }
    }

    /// Metres up the beach from the waterline (negative: out to sea).
    pub fn up(&self, p: [f32; 2]) -> f32 {
        (p[0] - self.waterline[0]) * self.land[0] + (p[1] - self.waterline[1]) * self.land[1]
    }

    /// The bed's height at `p` over the water's level (negative under it).
    pub fn ground(&self, p: [f32; 2]) -> f32 {
        self.slope * self.up(p)
    }

    /// The spectral sea's beach for a sea centred at `centre` (plan x, z):
    /// its rise, its distance from the centre to the waterline and its
    /// heading towards the land, by the sea's own param names.
    pub fn sea_params(&self, centre: [f32; 2]) -> Vec<(&'static str, ParamValue)> {
        let dist = (self.waterline[0] - centre[0]) * self.land[0] + (self.waterline[1] - centre[1]) * self.land[1];
        let dir = self.land[1].atan2(self.land[0]).to_degrees().rem_euclid(360.0);
        vec![
            ("material.nature.water.beach_slope", ParamValue::F32(self.slope)),
            ("material.nature.water.beach_distance", ParamValue::F32(dist)),
            ("material.nature.water.beach_direction", ParamValue::F32(dir)),
        ]
    }

    /// The bed's tilt as a unit quaternion `[x, y, z, w]` that turns a level
    /// plane's up (+y) to the bed's normal.
    pub fn bed_rotation(&self) -> [f32; 4] {
        let n = self.normal();
        // Axis up x n, angle acos(n.y).
        let axis = [n[2], 0.0, -n[0]];
        let len = (axis[0] * axis[0] + axis[2] * axis[2]).sqrt();
        if len < 1e-7 {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let half = n[1].clamp(-1.0, 1.0).acos() * 0.5;
        let s = half.sin() / len;
        [axis[0] * s, 0.0, axis[2] * s, half.cos()]
    }

    /// The bed's normal.
    pub fn normal(&self) -> [f32; 3] {
        let (x, z) = (-self.slope * self.land[0], -self.slope * self.land[1]);
        let l = (x * x + 1.0 + z * z).sqrt();
        [x / l, 1.0 / l, z / l]
    }

    /// Where the wave foam block's sheet is laid on the bed (its base's
    /// middle), its turn about y (radians) and its tilt (the bed's): its
    /// front edge (the sheet's +z side) `front` metres up the bed from the
    /// waterline (negative: out to sea; a few cm less, as the tilt draws the
    /// sheet's depth in a hair in plan) and facing the land, the sheet
    /// running out to sea from there, centred across from `along` (a plan
    /// point whose foot on the waterline the sheet's middle faces), its base
    /// `sink` metres from the bed.
    pub fn foam(&self, along: [f32; 2], front: f32, size: f32, sink: f32) -> ([f32; 3], f32, [f32; 4]) {
        let u = self.up(along);
        let foot = [along[0] - u * self.land[0], along[1] - u * self.land[1]];
        let mid = front - size * 0.5;
        let p = [foot[0] + mid * self.land[0], foot[1] + mid * self.land[1]];
        let n = self.normal();
        let at = [p[0] + sink * n[0], self.ground(p) + sink * n[1], p[1] + sink * n[2]];
        (at, self.land[0].atan2(self.land[1]), self.bed_rotation())
    }
}

/// The wave foam block's link params on Oceans, by its own param names
/// (`procedural.water.wave_foam.*`): its sheet's size, its lace's reach and
/// its water in the wet bed's tone.
pub fn foam_link() -> Vec<(&'static str, ParamValue)> {
    vec![
        ("procedural.water.wave_foam.size", ParamValue::F32(FOAM_SIZE)),
        ("procedural.water.wave_foam.reach", ParamValue::F32(FOAM_REACH)),
        ("procedural.water.wave_foam.fresh", ParamValue::F32(FOAM_FRESH)),
        ("procedural.water.wave_foam.water", ParamValue::Color(BED)),
    ]
}

/// Oceans' own setting of the sea at its edge, on top of the ocean waves'
/// recipe (none of it shows on an open sea with no beach): the waves that
/// rear up and break over the bed's shelf, the white water of the breaking
/// crests and the swash's foam edge on the sand (the sea's shore foam: the
/// recipe's 0 left the breakers as smooth rolls), and the shallows as clear
/// as coastal water over sand (the light through them shows the bed and
/// its caustics; deep water, past a few metres, is as the recipe's).
pub fn sea_edge() -> Vec<(&'static str, ParamValue)> {
    vec![
        ("material.nature.water.breaker_height", ParamValue::F32(0.45)),
        ("material.nature.water.breaker_length", ParamValue::F32(22.0)),
        ("material.nature.water.foam", ParamValue::F32(0.35)),
        ("material.nature.water.clarity", ParamValue::F32(6.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        // v + 2 w (q x v) + 2 q x (q x v)
        let c = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let qv = [q[0], q[1], q[2]];
        let t = c(qv, v);
        let t = [2.0 * t[0], 2.0 * t[1], 2.0 * t[2]];
        let u = c(qv, t);
        [v[0] + q[3] * t[0] + u[0], v[1] + q[3] * t[1] + u[1], v[2] + q[3] * t[2] + u[2]]
    }

    /// The bed rises towards the land and falls out to sea, and its tilt
    /// turns a level plane's up into its normal.
    #[test]
    fn the_bed_rises_to_the_land() {
        let e = Edge::new([0.0, -6.0], 25.0, SLOPE);
        assert!(e.ground([0.0, 0.0]) > 0.0 && e.ground([0.0, -40.0]) < 0.0);
        assert!(e.ground([-3.0, -6.0]) > e.ground([3.0, -6.0]), "the land is to the left");
        let up = rot(e.bed_rotation(), [0.0, 1.0, 0.0]);
        let n = e.normal();
        assert!((0..3).all(|k| (up[k] - n[k]).abs() < 1e-4), "{up:?} {n:?}");
        // A point on the tilted plane through the waterline is on the bed.
        let p = rot(e.bed_rotation(), [3.0, 0.0, -7.0]);
        let g = e.ground([p[0] + e.waterline[0], p[2] + e.waterline[1]]);
        assert!((p[1] - g).abs() < 1e-3, "{p:?} {g}");
    }

    /// The sea's beach puts its waterline where the edge's is: the sea's own
    /// formula (metres seaward = distance - (p - centre) . land) is 0 on it.
    #[test]
    fn the_seas_waterline_is_the_edges() {
        let e = Edge::new([1.0, -6.0], 25.0, SLOPE);
        let centre = [0.0, -150.0];
        let ps = e.sea_params(centre);
        let get = |n: &str| ps.iter().find(|(k, _)| k.ends_with(n)).and_then(|(_, v)| if let ParamValue::F32(x) = v { Some(*x) } else { None });
        let (Some(dist), Some(dir)) = (get("beach_distance"), get("beach_direction")) else { panic!("{ps:?}") };
        let l = [dir.to_radians().cos(), dir.to_radians().sin()];
        let s = |p: [f32; 2]| dist - ((p[0] - centre[0]) * l[0] + (p[1] - centre[1]) * l[1]);
        assert!(s(e.waterline).abs() < 1e-2);
        assert!(s([0.0, -30.0]) > 0.0 && s([0.0, 0.0]) < 0.0, "out to sea is seaward");
        assert!((0.0..=360.0).contains(&dir));
    }

    /// The foam sheet lies on the bed: its front edge `front` up the bed
    /// from the waterline, facing the land, the sheet running out to sea, in
    /// the bed's plane with its swell over the bed and under the water out in
    /// the shallows.
    #[test]
    fn the_foam_lies_on_the_bed_facing_the_land() {
        let e = Edge::new([0.0, -6.0], 25.0, SLOPE);
        let (at, yaw, tilt) = e.foam([0.0, 0.0], FOAM_FRONT, FOAM_SIZE, FOAM_SINK);
        // The sheet's +z (its front) turned by yaw is the land's way.
        assert!((yaw.sin() - e.land[0]).abs() < 1e-5 && (yaw.cos() - e.land[1]).abs() < 1e-5);
        assert!(e.up([at[0], at[2]]) < 0.0, "its middle is out to sea");
        // Its front edge, turned and tilted, is `front` up the bed, on it.
        let q = {
            let (s, c) = (yaw * 0.5).sin_cos();
            let t = tilt;
            [t[0] * c - t[2] * s, t[1] * c + t[3] * s, t[2] * c + t[0] * s, t[3] * c - t[1] * s]
        };
        for (x, z) in [(0.0, FOAM_SIZE * 0.5), (20.0, FOAM_SIZE * 0.5), (-15.0, -10.0)] {
            let r = rot(q, [x, 0.0, z]);
            let p = [at[0] + r[0], at[1] + r[1], at[2] + r[2]];
            let g = e.ground([p[0], p[2]]);
            assert!((p[1] - g - FOAM_SINK).abs() < 0.01, "base {FOAM_SINK} from the bed: {p:?} {g}");
            if z > 0.0 {
                // (Tilted, the sheet's half depth spans a hair less in plan:
                // its cosine, the normal's y.)
                let want = FOAM_FRONT - FOAM_SIZE * 0.5 * (1.0 - e.normal()[1]);
                assert!((e.up([p[0], p[2]]) - want).abs() < 0.01, "front edge {p:?}");
                assert!((want - FOAM_FRONT).abs() < 0.1);
            }
        }
        // Its swell (5 to 17 cm over its base) is over the bed and, 3 m out,
        // under the water.
        assert!(FOAM_SINK + 0.05 > 0.0 && e.ground([0.0, -6.0 - 3.0 / 0.9]) + FOAM_SINK + 0.17 < 0.0);
    }
}
