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
//! * The wave foam block (`water-wave-foam`, a part) lies along the
//!   waterline as the foam the last broken wave washed up ([`Edge::foam`]):
//!   its sheet is flat and the beach is not, so it is laid facing the sea,
//!   its front (the fresh froth) a few metres out over the shallows at the
//!   water's own level and the rest running up under the beach, which hides
//!   it a couple of metres up: only the band of froth along the waterline
//!   shows, never a flat sheet out at sea where the troughs would bare it.
//!   Its water takes the colour of the wet bed it lies on ([`FOAM_WATER`]).
//! * The dynamic sky dome and the distance fog are parts: the sky lights the
//!   water and the sea mirrors it; the fog's reach is set for the open sea
//!   ([`FOG`]) so only the far water and the horizon haze over.
//!
//! Every value here is the composite's own: how its blocks are laid and
//! fitted together. No block's own look is drawn or changed here. Written
//! fresh for Evani.Dev.

use evani_core::params::ParamValue;

/// The beach's rise per metre by default: a gentle sand shelf.
pub const SLOPE: f32 = 0.03;
/// Where the foam sheet's front lies (m up the bed from the waterline;
/// negative: out over the shallows).
pub const FOAM_FRONT: f32 = -3.0;
/// The foam sheet's base under the waterline's level (m, negative: down):
/// its swell (about 5 to 16 cm over its base) then lies at the water's own
/// level, under the bed a few metres up the beach.
pub const FOAM_SINK: f32 = -0.11;
/// The foam sheet's width (m, square), wide enough to fill a player's view
/// along the waterline, and how far back its lace reaches (m; up the beach,
/// under the sand past the first metres).
pub const FOAM_SIZE: f32 = 90.0;
pub const FOAM_REACH: f32 = 24.0;
/// The fresh froth's depth (the block's `fresh`, 0 to 2): a band a few
/// metres deep, the swash's width.
pub const FOAM_FRESH: f32 = 1.6;
/// The wet bed's colour under the foam (linear): the sheet's own water
/// stands in nowhere, it takes the bed's tone so only its foam shows.
pub const FOAM_WATER: [f32; 3] = [0.2, 0.172, 0.128];
/// The distance fog over the open sea: four of the fog block's own params
/// (the rest is its folded recipe). Clear for the first few hundred metres,
/// a light sea haze that whitens only the last kilometres to the horizon,
/// in a low layer over the water with a trace aloft.
pub const FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 400.0),
    ("procedural.sky.distance_fog.visibility", 16_000.0),
    ("procedural.sky.distance_fog.height", 160.0),
    ("procedural.distance_fog.aloft", 0.004),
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

    /// Where the wave foam block's sheet is laid (its base's middle) and its
    /// turn about y (radians): its front edge (the sheet's +z side) `front`
    /// metres up the bed from the waterline (negative: out to sea) and
    /// facing the sea, the sheet running up the beach from there, centred
    /// across from `along` (a plan point whose foot on the waterline the
    /// sheet's middle faces), its base `sink` metres from the water's level.
    pub fn foam(&self, along: [f32; 2], front: f32, size: f32, sink: f32) -> ([f32; 3], f32) {
        let u = self.up(along);
        let foot = [along[0] - u * self.land[0], along[1] - u * self.land[1]];
        let mid = front + size * 0.5;
        let at = [foot[0] + mid * self.land[0], sink, foot[1] + mid * self.land[1]];
        (at, (-self.land[0]).atan2(-self.land[1]))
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
        ("procedural.water.wave_foam.water", ParamValue::Color(FOAM_WATER)),
    ]
}

/// Oceans' own setting of the sea on top of the ocean waves' recipe: the
/// height of the waves that rear up and break over the bed's shelf (no
/// white water: the recipe keeps the sea's own foam off, the foam is its
/// own block).
pub fn sea_edge() -> Vec<(&'static str, ParamValue)> {
    vec![("material.nature.water.breaker_height", ParamValue::F32(0.55))]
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

    /// The foam sheet's front edge lies `front` from the waterline, facing
    /// the sea; the sheet runs up the beach, where the bed covers it a few
    /// metres up (over its highest swell, 16 cm over its base).
    #[test]
    fn the_foam_lies_along_the_waterline() {
        let e = Edge::new([0.0, -6.0], 25.0, SLOPE);
        let (at, yaw) = e.foam([0.0, 0.0], FOAM_FRONT, FOAM_SIZE, FOAM_SINK);
        // The sheet's +z turned by yaw about y is the sea's way.
        let front = [at[0] + yaw.sin() * FOAM_SIZE * 0.5, at[2] + yaw.cos() * FOAM_SIZE * 0.5];
        assert!((e.up(front) - FOAM_FRONT).abs() < 1e-3, "{front:?}");
        assert!(e.up([at[0], at[2]]) > 0.0, "its middle is up the beach");
        assert!((yaw.sin() + e.land[0]).abs() < 1e-5 && (yaw.cos() + e.land[1]).abs() < 1e-5);
        assert!(e.ground(e.waterline) + e.slope * 4.0 > at[1] + 0.17, "buried 4 m up the beach");
        assert!(e.slope * FOAM_FRONT < at[1] + 0.05, "over the bed at its front");
    }
}
