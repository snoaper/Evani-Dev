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
//!   The water's edge is the sea's swash running up the sand and back: its
//!   front scallops in and out along the beach (the sea's own run-up and
//!   set-up, which vary with the breakers along it), a thin line of foam on
//!   it and filaments of lace behind; the sand it leaves is wet and darker.
//! * The wave foam block (`water-wave-foam`, a part) lies on the bed under
//!   the clear shallows ([`Edge::foam`]): its sheet takes the bed's slope,
//!   its front faces the land a little out from the waterline, under the
//!   water, and its lace trails out to sea under the shallows, fading out
//!   by its reach. Its water is the wet bed's tone ([`FOAM_WATER`]), so its
//!   sheet vanishes into the bed and only its lace shows, through the water.
//! * The dynamic sky dome and the distance fog are parts: the sky lights the
//!   water and the sea mirrors it; the fog's reach is set for the open sea
//!   ([`FOG`], its floor [`FOG_FLOOR`] under the water) so the near and
//!   middle sea keep their colour and chop and only the last kilometres to
//!   the horizon haze over.
//!
//! Every value here is the composite's own: how its blocks are laid and
//! fitted together. No block's own look is drawn or changed here. Written
//! fresh for Evani.Dev.

use evani_core::params::ParamValue;

/// The beach's rise per metre by default: a sand shelf steep enough that
/// the open sea's chop stands close in and the breakers stand some 20 to
/// 50 m out (round 1's 0.03 kept the near sea a smooth shoal of long rows).
pub const SLOPE: f32 = 0.06;
/// The dry sand's tone (linear): a warm, light beach sand.
pub const BED: [f32; 3] = [0.36, 0.3, 0.22];
/// Where the foam sheet's front lies (m up the bed from the waterline;
/// negative: out over the shallows): far enough out that its low swell
/// stays under the water, so the sheet never stands on the sand.
pub const FOAM_FRONT: f32 = -3.5;
/// The foam sheet's base from the bed (m, along the bed's normal): its low
/// swell (some 5 to 17 cm over its base) lies a few centimetres over the
/// bed, never through it.
pub const FOAM_SINK: f32 = -0.05;
/// The foam sheet's width (m, square): wide enough along the waterline for
/// the whole view; and how far out its lace reaches (m), over the shallows
/// only (round 1: 24 m of froth and lace, a white band on the water).
pub const FOAM_SIZE: f32 = 160.0;
pub const FOAM_REACH: f32 = 12.0;
/// The fresh froth's depth (the block's `fresh`, 0 to 2): none (the sea's
/// own swash draws the foam line at the water's edge; a band of round froth
/// under it read as sponge).
pub const FOAM_FRESH: f32 = 0.0;
/// The lace's width (the block's `lace`, 0 to 2): thin.
pub const FOAM_LACE: f32 = 0.6;
/// The foam sheet's water (linear): the bed's own sand at about two fifths
/// (the sheet is smooth and mirrors the sky, which a matte bed does not; in
/// the bed's full tone it stood out of the bed as a pale band with a
/// ruler-straight front), so its sheet vanishes into the bed under the
/// water (the sea wets both alike).
pub const FOAM_WATER: [f32; 3] = [0.15, 0.126, 0.092];
/// The distance fog over the open sea: five of the fog block's own params
/// (the rest is its folded recipe), each inside the block's own range (a
/// visibility of at most 2 km, starting at most 200 m out: round 1 asked
/// for 16 km from 400 m, out of range, and got a dense 2 km haze that
/// greyed the far sea into a flat strip under the horizon). The fog's floor
/// lies [`FOG_FLOOR`] m under the water and it thins by e every
/// [`FOG_HEIGHT`] m over it, so at the sea's surface it is a tenth or so as
/// dense: a clear coastal morning, the haze only in the last kilometres. No
/// low mist on the far "ground" (the sea), a trace aloft.
pub const FOG: [(&str, f32); 5] = [
    ("procedural.sky.distance_fog.start", 200.0),
    ("procedural.sky.distance_fog.visibility", 2000.0),
    (FOG_HEIGHT_PARAM, FOG_HEIGHT),
    ("procedural.distance_fog.aloft", 0.004),
    ("procedural.distance_fog.lie", 0.0),
];
/// The fog's layer param (m: it thins by e every this many metres up).
pub const FOG_HEIGHT_PARAM: &str = "procedural.sky.distance_fog.height";
pub const FOG_HEIGHT: f32 = 30.0;
/// Where the fog's floor lies (m, under the water's level).
pub const FOG_FLOOR: f32 = -140.0;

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

    /// Where the wave foam block's sheet is laid on the bed: its base's
    /// middle, its turn about y (radians) and its up (the bed's normal). Its
    /// front edge (the sheet's +z side) lies `front` metres up the bed from
    /// the waterline (negative: out to sea) facing the land, the sheet
    /// running out to sea from there, centred across from `along` (a plan
    /// point whose foot on the waterline the sheet's middle faces), its base
    /// `sink` metres from the bed along its normal.
    pub fn foam(&self, along: [f32; 2], front: f32, size: f32, sink: f32) -> ([f32; 3], f32, [f32; 3]) {
        let u = self.up(along);
        let foot = [along[0] - u * self.land[0], along[1] - u * self.land[1]];
        // (Tilted, the sheet's depth spans a hair less in plan: cos of the
        // slope, under 0.2 % on a beach.)
        let mid = front - size * 0.5;
        let p = [foot[0] + mid * self.land[0], foot[1] + mid * self.land[1]];
        let n = self.normal();
        let at = [p[0] + sink * n[0], self.ground(p) + sink * n[1], p[1] + sink * n[2]];
        (at, self.land[0].atan2(self.land[1]), n)
    }
}

/// The wave foam block's link params on Oceans, by its own param names
/// (`procedural.water.wave_foam.*`): its sheet's size, its lace (no fresh
/// froth, thin lace reaching [`FOAM_REACH`] out) and its water in the wet
/// bed's tone.
pub fn foam_link() -> Vec<(&'static str, ParamValue)> {
    foam_link_with(FOAM_REACH, FOAM_FRESH, FOAM_LACE, FOAM_WATER)
}

/// [`foam_link`] with its reach, fresh froth, lace and water given.
pub fn foam_link_with(reach: f32, fresh: f32, lace: f32, water: [f32; 3]) -> Vec<(&'static str, ParamValue)> {
    vec![
        ("procedural.water.wave_foam.size", ParamValue::F32(FOAM_SIZE)),
        ("procedural.water.wave_foam.reach", ParamValue::F32(reach)),
        ("procedural.water.wave_foam.fresh", ParamValue::F32(fresh)),
        ("procedural.water.wave_foam.lace", ParamValue::F32(lace)),
        ("procedural.water.wave_foam.water", ParamValue::Color(water)),
    ]
}

/// Oceans' own setting of the sea at its edge, on top of the ocean waves'
/// recipe (none of it shows on an open sea with no beach): the waves that
/// rear up and break over the bed's shelf, in sections; the sea's shore
/// foam on (the breaking crests' white water, the swash's foam line and the
/// lace filaments over the shallows; the recipe's 0 left the breakers
/// smooth rolls); and the shallows clear, so the bed and its caustics show
/// through them (deep water, past a few metres, keeps the recipe's blue).
pub fn sea_edge() -> Vec<(&'static str, ParamValue)> {
    vec![
        ("material.nature.water.breaker_height", ParamValue::F32(BREAKER_HEIGHT)),
        ("material.nature.water.breaker_length", ParamValue::F32(BREAKER_LENGTH)),
        ("material.nature.water.foam", ParamValue::F32(SHORE_FOAM)),
        ("material.nature.water.clarity", ParamValue::F32(CLARITY)),
    ]
}

/// The breakers' height (m) and length (m) on Oceans' shelf.
pub const BREAKER_HEIGHT: f32 = 0.5;
pub const BREAKER_LENGTH: f32 = 26.0;
/// The sea's shore foam strength (0 to 2).
pub const SHORE_FOAM: f32 = 0.8;
/// The water's clarity (m of water that tint the light to the deep colour):
/// clear coastal water over sand.
pub const CLARITY: f32 = 3.0;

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

    /// The foam sheet lies on the bed under the shallows: its front edge
    /// `front` from the waterline facing the land, the sheet running out to
    /// sea, its up the bed's normal and its base `sink` from the bed; at its
    /// front its highest swell (17 cm over its base) is still under the
    /// water, so it never stands on the sand.
    #[test]
    fn the_foam_lies_on_the_bed_under_the_shallows() {
        let e = Edge::new([0.0, -6.0], 25.0, SLOPE);
        let (at, yaw, n) = e.foam([0.0, 0.0], FOAM_FRONT, FOAM_SIZE, FOAM_SINK);
        // The sheet's +z turned by yaw about y is the land's way.
        assert!((yaw.sin() - e.land[0]).abs() < 1e-5 && (yaw.cos() - e.land[1]).abs() < 1e-5);
        let front = [at[0] + yaw.sin() * FOAM_SIZE * 0.5, at[2] + yaw.cos() * FOAM_SIZE * 0.5];
        assert!((e.up(front) - FOAM_FRONT).abs() < 0.05, "{front:?}");
        assert!(e.up([at[0], at[2]]) < FOAM_FRONT, "its middle is out to sea");
        assert_eq!(n, e.normal());
        // Its base lies `sink` from the bed along the normal.
        let off = at[1] - e.ground([at[0], at[2]]);
        assert!((off - FOAM_SINK * n[1]).abs() < 0.01, "{off}");
        // Its front's highest swell stays under the water's level.
        assert!(e.ground(front) + FOAM_SINK + 0.17 < 0.0, "the front stands out of the water");
    }

    /// The fog's own params stay inside the fog block's ranges (visibility
    /// 5 to 2000 m, start 0 to 200 m, layer 0.5 to 200 m), and its floor is
    /// under the water.
    #[test]
    fn the_fog_stays_inside_its_range() {
        for (n, x) in FOG {
            let ok = match n.rsplit('.').next() {
                Some("visibility") => (5.0..=2000.0).contains(&x),
                Some("start") => (0.0..=200.0).contains(&x),
                Some("height") => (0.5..=200.0).contains(&x),
                _ => (0.0..=4.0).contains(&x),
            };
            assert!(ok, "{n} = {x}");
        }
        const _: () = assert!(FOG_FLOOR < 0.0);
    }
}
