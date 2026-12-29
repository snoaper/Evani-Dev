//! Stony soil scar (`planned:stony-scar`, the block tree's mix: worn bare
//! soil on a steep bank with broken rock in it, the rolling hills' scars): a
//! mix has no generator of its own, so it is laid as an assembly of its two
//! finished parts (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an
//! assembly"), here in the photoreal style (Cinematic Realism `WK24`,
//! Evani.commons column 147). Each part keeps its own recipe; this file says
//! only how they are laid (and how their paints' own numbers are set for it).
//!
//! * The soil is the folded dark loam's paint for a ground it covers
//!   ([`crate::linked::surface`], the link's own route, as Turf's) on a
//!   block of a steep bank cut out of a hillside: its top climbs evenly from
//!   a toe of about a hand's height at the front to the back edge, highest at
//!   the back right, and a low ridge of bedrock lifts it along the rib.
//!   Down its middle runs a bare worn track (the scar), cut by two or three
//!   shallow gullies and softer rills straight down the fall line, strongest
//!   on the steep part and fading out at the toe; where it is most worn the
//!   soil is paler and dustier (the same paint, lightened), and pale dusty
//!   and darker damp patches break up the rest. Its four cut sides go
//!   straight down to the floor in the loam's plain paint with small stones
//!   in it, their top edges crumbled, and bigger stones set in them.
//! * The rocks are the library's medium rocks ([`crate::medium_rocks::group`],
//!   unchanged): its fine dark block (crisp fracture faces, a flat top),
//!   broken by the generator's own `wear` and `rough` params, its paint set
//!   for weathered stone (a warm grey, brown stains, pale lichen crusts,
//!   matte; each rock lighter or darker), each at the link's scale range on
//!   the generator's typical size and only where the bank is no steeper than
//!   the link's slope band. Most of them are the bedrock rib: stacks of
//!   plates (each rock flattened to a plate), all dipping the same way, from
//!   the crest at the back right down the right side; the rest lie along
//!   the left and right margins and only a few on the open slope; the worn
//!   track down the middle stays bare. Each is sunk a third to a half into
//!   the bank, and the soil is banked up against its uphill side.
//! * Fragments broken off them (the same stone's paint, its tones a little
//!   apart) lie as real geometry at three sizes: cobbles of 10 to 24 cm (a
//!   few flat fracture faces each) along the margins and the rib and in
//!   aprons below the rocks, stones of a few centimetres round them, and a
//!   layer of grit over the whole bank, thickest round the rocks, along the
//!   rib, in gravel bands down the fall line and in the gullies' floors.
//!
//! Round 2 (review of round 1, 47.5/100: rocks spread evenly, no rills, a
//! flat outline, speckled granite-like rocks sitting on the soil, bark-like
//! cut sides): the layout, the bank's form, the gullies, the rock kinds and
//! their burial, the cut sides and the scene's camera all redone.
//!
//! Round 3 (review of round 2, 63.3/100): the crest's heap of boulders
//! became the bedrock rib of stacked plates down the right side; the rocks'
//! paint matte, lighter, warmer and weathered (no salt-and-pepper grains);
//! cobbles and more stones on the margins; the soil patchier and calmer, the
//! finest rills gone; the cut sides an even loam with stones in it; the
//! studio floor darker and neutral. Not done: the review's grass tufts and
//! moss (the tree links this mix to its two parts only, loam and medium
//! rocks; adding a part is the owner's change to the tree).
//!
//! Round 4 (review of round 3, 65.5/100, and the owner on round 2: "looks
//! more like sand than dry dirt"): the soil a darker, less pink dry dirt
//! (coarser crumb, its pale grains drawn to its earth, darker damp and pale
//! dusty patches over the whole bank rather than a pale track, crumbs and
//! clods of soil lying on it as real geometry, a cracked crust on the
//! dustiest patches); the cut sides a crumbly dark loam with grey stones in
//! it; the rocks shaded crisp along their fracture edges (each face flat
//! where two meet at a sharp angle), a coarser grain, fewer flakes (round
//! 3's dark dashes), a yellow-grey lichen and no cool tint; the rib's plates
//! sunk deeper with soil banked up round them on a higher bedrock hump; two
//! large rocks half buried at the worn track's edges half way down. Dry
//! loam's clods against sand's loose single grains: soil-texture field
//! guides (see the round's references).
//!
//! Round 6 (review of round 5, 75/100): the cut sides without painted
//! stones (round black dots in rows), a paler, mottled loam with angular
//! grey-brown stones and crumbs of soil standing out of it as geometry; the
//! gullies' floors a dusty lag of fine gravel (no damp, dark crumb); the
//! crest's soil compact, loose only round the rocks' feet; the bedrock
//! hump 6 cm lower at the rib's head and the crest's plates bigger, thicker
//! and less sunk, so the rock tops the outline; the rocks greyer, crisper
//! and more finely grained. Not done: the review's grass tufts (the tree
//! links this mix to its two parts only).
//!
//! [`photoreal::lay`] is the mesh (what `commons stats` counts for
//! `mix-stony-scar` with no style named, as for every photoreal item); the
//! proc-field kit's `scar` scene draws it on the grey studio set.

use evani_procedural::Part;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-stony-scar";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:stony-scar";
/// The base part: the ground.
pub const SOIL: &str = "material:ground.soil.loam";
/// The scattered part: the broken rock.
pub const ROCKS: &str = "rocks-medium-rocks";
/// The art style this build lays the mix in (photoreal: Cinematic Realism).
pub const PHOTOREAL: &str = evani_procedural::style::REALISM;

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        None => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(s) => Err(format!("{KEY}: this build lays the stony soil scar only in the photoreal style ({PHOTOREAL}), not {s}")),
    }
}

/// The stony soil scar in the photoreal style.
pub mod photoreal {
    use evani_procedural::compose::Kind;
    use evani_procedural::geo::{self, MeshBuilder, smooth_normals};
    use evani_procedural::noise::{self, smoothstep};
    use evani_procedural::shapes as sh;
    use evani_procedural::surface::{Surface, srgb_to_linear};
    use evani_procedural::Part;
    use evani_render::mesh::Mesh;

    /// The patch's length up the bank (m, along z) by default.
    pub const SIDE: f32 = 3.0;
    /// The patch's width across the bank (m, along x) by default: the
    /// reference's block, fitted from its visible corners and edges, is
    /// about five sixths as wide as it is long.
    pub const WIDTH: f32 = 2.47;
    /// The top's grid cell (m): 3 cm, five to eight cells across a gully.
    pub const CELL: f32 = 0.03;
    /// The rocks' mesh density (the generator's tier density): the outcrop's
    /// and the others' (under 0.6 the generator leaves out its finest facet
    /// relief, which a rock this size in the picture doesn't show).
    pub const ROCK_DENSITY: [f32; 2] = [0.42, 0.3];
    /// How far a cut side's foot stands out from its top edge, per metre of
    /// its height: a cut bank leans back a little.
    pub const BATTER: f32 = 0.07;
    /// The most rows down a cut side, and the height of one row (m).
    pub const WALL_ROWS: usize = 12;
    pub const WALL_ROW: f32 = 0.08;
    /// The medium rocks' typical length (m): the generator's own default
    /// `size`, the length the link's scale range is a share of.
    pub const ROCK_SIZE: f32 = 0.4;
    /// The generator's rock kind this laying takes (its group's order): 2,
    /// the fine dark block (crisp fracture faces, a flat top, chipped
    /// ridges), tinted darker than round 1's pale grey so its flecks stay
    /// quiet. Its granite reads as a speckled terrazzo at this distance, its
    /// schist slab as a smooth pebble, and its sandstone's pale bedding
    /// ribbons turn a bluish white under a grey tint (round 2's tries).
    pub const KIND: usize = 2;
    /// The generator's own `rough` (faces' unevenness; its default 0.6) and
    /// `wear` (how many breaks and flakes; its default 1, up to 1.5): broken
    /// rock out of a bank, more fractured than its studio group. Round 3
    /// (review: "painted dark dash cracks"): fewer, shallower flakes (their
    /// thin stepped faces drew dark dashes), the faces a little rougher.
    /// Round 4 (review: "a few still carry painted dark dash cracks"): fewer
    /// flakes still.
    pub const ROUGH: f32 = 0.9;
    pub const WEAR: f32 = 0.75;
    /// The sharpest angle (degrees) at which two faces of a rock are still
    /// shaded as one smooth surface: sharper edges (the fracture planes'
    /// arrises) stay crisp. Round 4 (review: "smooth rounded facets").
    /// Round 6 (review: "soft, smooth-faced ... not fractured stone with
    /// crisp plates"): crisper still.
    pub const CREASE: f32 = 20.0;
    /// The kinds' lengths in the generator's group at its typical size (its
    /// `GROUP` table), so a rock comes out at the length asked for.
    const GROUP_LEN: [f32; 5] = [0.8, 0.62, 0.68, 0.65, 0.71];
    /// The rocks' weathered warm grey (sRGB, the paint's colour A), before
    /// the per-rock variation. Round 3 (review: "dark olive-khaki and alike
    /// from stone to stone", lit L 104 against the reference's 127, red over
    /// blue 17 against 25): lighter and warmer, a neutral grey-brown.
    /// Round 4 (measured red over blue 30-39 against the reference's
    /// 18-28: olive): greyer.
    /// Round 5 (review: "too cold and pale-blotchy (R-B 14-16 vs 25-28)"):
    /// a warmer grey-brown again.
    /// Round 6 (review: "soft, smooth-faced beige (sandstone-like), not
    /// fractured grey-brown stone"; the front rocks' lit faces 96 against
    /// 127; the reference's crest rocks red over blue 15): greyer and
    /// lighter.
    pub const STONE: [u8; 3] = [92, 87, 79];
    /// The stone's weathering (sRGB): brown iron and soil stains (the paint's
    /// colour B, its dark cloud) and pale grey-green crusts of lichen (colour
    /// C, its pale cloud), in place of the generator's dark and pale mineral
    /// grains (round 2's "uniform white salt-and-pepper"). Round 4 (review:
    /// "a cold teal tint on a few rocks"; "lichen yellow-grey and pale"):
    /// the stains a darker grey-brown (also the dark grains), the lichen a
    /// warmer yellow-grey.
    /// Round 6 (review: "a greyer brown with small pale lichen"): the stains
    /// a darker grey-brown (also the dark grains: more fine detail), the
    /// lichen paler.
    pub const STAIN: [u8; 3] = [62, 56, 50];
    pub const LICHEN: [u8; 3] = [146, 142, 120];
    /// The bank's own noise seed.
    pub const SEED: u32 = 0x5c47_0147;

    /// How the soil and the rocks are laid.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The patch's length up the bank (m, along z).
        pub side: f32,
        /// The patch's width across it (m, along x).
        pub width: f32,
        /// How high the top stands over the floor at the toe (m): the front
        /// cut side.
        pub base: f32,
        /// How much higher the back right corner stands than the toe (m).
        pub rise: f32,
        /// The share of the rise the back left corner keeps.
        pub twist: f32,
        /// How deep the deepest gully is (m); the rills are a third of it.
        pub rills: f32,
        /// How far apart the gullies run (m).
        pub gap: f32,
        /// How many rocks stick out of the scar.
        pub rocks: f32,
        /// How deep the rocks are sunk: a share of each rock's height.
        pub sink: f32,
        /// How many broken fragments lie on it (1: the default count).
        pub stones: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { side: SIDE, width: WIDTH, base: 0.3, rise: 0.85, twist: 0.6, rills: 0.075, gap: 0.22, rocks: 18.0, sink: 0.5, stones: 1.0 }
        }
    }

    /// The link's scale range for the rocks (`blocks.json`
    /// `needs["planned:stony-scar"]`), and the steepest slope (degrees) it
    /// lays them on.
    pub fn link() -> ([f32; 2], f32) {
        crate::blocks_table::GRAPH
            .edges(super::MIX)
            .iter()
            .find_map(|e| match &e.kind {
                Kind::Scatter(s) if e.block == super::ROCKS => Some((s.scale, s.slope[1])),
                _ => None,
            })
            .unwrap_or(([0.7, 1.4], 45.0))
    }

    /// The patch's half width (x) and half length (z), m.
    pub fn half(lay: &Lay) -> [f32; 2] {
        [lay.width.max(0.5) * 0.5, lay.side.max(0.5) * 0.5]
    }

    /// The bank's plan coordinates: `u` from the front edge (0, z = +side/2)
    /// to the back (1), `v` from the left edge (0, x = -width/2) to the right
    /// (1).
    pub fn uv(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let [hx, hz] = half(lay);
        (((hz - z) / (2.0 * hz)).clamp(0.0, 1.0), ((x + hx) / (2.0 * hx)).clamp(0.0, 1.0))
    }

    /// Plan point (m) of bank coordinates (u, v).
    fn at_uv(u: f32, v: f32, lay: &Lay) -> [f32; 2] {
        let [hx, hz] = half(lay);
        [-hx + 2.0 * hx * v, hz - 2.0 * hz * u]
    }

    /// The bank's form before wear: climbing evenly from the toe, a little
    /// steeper near the top, the back right higher than the back left.
    fn bank(u: f32, v: f32, lay: &Lay) -> f32 {
        let p = u * (0.85 + 0.15 * u);
        let w = lay.twist + (1.0 - lay.twist) * v;
        lay.base + lay.rise * p * w
    }

    /// The bedrock rib's line (u, v): from the crest at the back right it
    /// runs down the right side of the bank and dies out a little over half
    /// way down. Round 3 (review of round 2: "a heap of loose separate
    /// boulders sitting on the soil; the reference's is a fractured bedrock
    /// rib of stacked angular plates rising from the bank and running down
    /// the right side").
    pub const RIB: [[f32; 2]; 6] = [[0.965, 0.47], [0.93, 0.64], [0.84, 0.79], [0.7, 0.865], [0.53, 0.89], [0.36, 0.885]];

    /// The rib's line in plan (m), each point with the length run so far.
    fn rib_line(lay: &Lay) -> [([f32; 2], f32); RIB.len()] {
        let mut out = [([0.0_f32; 2], 0.0_f32); RIB.len()];
        let mut last: Option<([f32; 2], f32)> = None;
        for (o, p) in out.iter_mut().zip(RIB) {
            let q = at_uv(p[0], p[1], lay);
            let run = last.map_or(0.0, |(a, r)| r + ((q[0] - a[0]).powi(2) + (q[1] - a[1]).powi(2)).sqrt());
            *o = (q, run);
            last = Some(*o);
        }
        out
    }

    /// The point `s` of the way down the rib (plan m) and its direction
    /// there (a plan unit vector, from the crest downwards).
    fn rib_at(s: f32, lay: &Lay) -> ([f32; 2], [f32; 2]) {
        let line = rib_line(lay);
        let total = line.last().map_or(1.0, |(_, r)| r.max(1e-4));
        let want = s.clamp(0.0, 1.0) * total;
        for w in line.windows(2) {
            let [(a, ra), (b, rb)] = [w[0], w[1]];
            if want <= rb || rb >= total {
                let t = ((want - ra) / (rb - ra).max(1e-4)).clamp(0.0, 1.0);
                let d = [b[0] - a[0], b[1] - a[1]];
                let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
                return ([a[0] + d[0] * t, a[1] + d[1] * t], [d[0] / l, d[1] / l]);
            }
        }
        (line.last().map_or([0.0; 2], |(p, _)| *p), [0.0, 1.0])
    }

    /// How far plan point (x, z) is from the rib (m) and how far down the
    /// rib its nearest point is (0 at the crest, 1 where it dies out).
    pub fn rib_near(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let line = rib_line(lay);
        let total = line.last().map_or(1.0, |(_, r)| r.max(1e-4));
        let mut best = (f32::MAX, 0.0_f32);
        for w in line.windows(2) {
            let [(a, ra), (b, rb)] = [w[0], w[1]];
            let d = [b[0] - a[0], b[1] - a[1]];
            let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-8);
            let t = (((x - a[0]) * d[0] + (z - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
            let q = [a[0] + d[0] * t, a[1] + d[1] * t];
            let dist = ((x - q[0]).powi(2) + (z - q[1]).powi(2)).sqrt();
            if dist < best.0 {
                best = (dist, (ra + (rb - ra) * t) / total);
            }
        }
        best
    }

    /// The bedrock under the rib lifting the soil (m): a low ridge along it,
    /// highest at the crest, dying out down the bank. Round 4 (review: "the
    /// crest cluster still sits on top like a loose pile"): higher and a
    /// little broader, so the crest's plates rise out of a bedrock hump.
    fn mound(x: f32, z: f32, lay: &Lay) -> f32 {
        let (d, s) = rib_near(x, z, lay);
        // Round 5 (review: "the back soil hump peaks within 8 px of the frame
        // top ... in the reference the crest rocks, not the soil, are the
        // highest point"): 7 cm lower at the crest. Round 6 (review: "the
        // soil hump peaks at y 32 near x 1056, the reference's 72"): 6 cm
        // lower still, over a little more of the rib's head.
        let h = (0.16 * (1.0 - 0.7 * s) - 0.13 * (1.0 - smoothstep(0.0, 0.45, s))) * (1.0 - smoothstep(0.85, 1.0, s));
        h * (-(d / 0.34).powi(2)).exp()
    }

    /// The fall line (plan x, z: straight down the bank at its middle) and
    /// the direction across it.
    pub fn fall(lay: &Lay) -> ([f32; 2], [f32; 2]) {
        let e = 0.05;
        let f = |x: f32, z: f32| {
            let (u, v) = uv(x, z, lay);
            bank(u, v, lay)
        };
        let gx = (f(e, 0.0) - f(-e, 0.0)) / (2.0 * e);
        let gz = (f(0.0, e) - f(0.0, -e)) / (2.0 * e);
        let l = (gx * gx + gz * gz).sqrt().max(1e-6);
        let down = [-gx / l, -gz / l];
        (down, [down[1], -down[0]])
    }

    /// The worn track's middle at height share `u` up the bank (`v`: across
    /// the patch, its plan x as a share), meandering a little; it drifts
    /// left towards the top, as the reference's scar does.
    fn track_mid(u: f32) -> f32 {
        0.45 - 0.16 * u + 0.035 * noise::fbm(u * 2.3, 0.7, SEED ^ 0x21, 2, 2.0, 0.5)
    }

    /// The worn track's half width (m).
    const TRACK_HALF: f32 = 0.42;

    /// How far plan point (x, z) is across from the worn track's middle (m,
    /// positive to the right).
    fn track_off(x: f32, z: f32, lay: &Lay) -> f32 {
        let [hx, _] = half(lay);
        let (u, _) = uv(x, z, lay);
        x - (-hx + 2.0 * hx * track_mid(u))
    }

    /// The worn track's share at plan point (x, z): 1 over its floor, fading
    /// out at its sides, and only on the bank below its top edge.
    pub fn track(x: f32, z: f32, lay: &Lay) -> f32 {
        let (u, _) = uv(x, z, lay);
        let (wx, wz) = noise::warp(x, z, SEED ^ 0x31, 1.1, 0.07);
        let t = track_off(wx, wz, lay) / TRACK_HALF;
        (-(t * t * t * t)).exp() * smoothstep(0.02, 0.12, u) * (1.0 - smoothstep(0.86, 0.97, u))
    }

    /// The gullies cut into the track: depth (m, positive downwards) at
    /// plan point (x, z) and their floors' share (1 on a floor).
    fn gullies(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let (u, _) = uv(x, z, lay);
        // Strongest on the steep part, fading out at the toe and under the
        // crest.
        let steep = smoothstep(0.06, 0.4, u) * (1.0 - smoothstep(0.84, 0.97, u));
        if steep <= 0.0 {
            return (0.0, 0.0);
        }
        let off = track_off(x, z, lay);
        let g = lay.gap.clamp(0.08, 1.0);
        let mut depth = 0.0_f32;
        let mut floor = 0.0_f32;
        // (offset in gaps, share of the depth, half width m, how far up it
        // starts)
        // Round 4 (review: "streaky, stretched soil texture" on the gully
        // walls): a fifth wider, so their walls are less steep.
        for (k, (o, d, w, start)) in [(-1.1_f32, 0.7_f32, 0.1_f32, 0.15_f32), (0.0, 1.0, 0.13, 0.05), (0.9, 0.55, 0.09, 0.25)].into_iter().enumerate() {
            let meander = 0.07 * noise::fbm(u * 2.2 + k as f32 * 4.7, 0.3, SEED ^ 0x61, 3, 2.0, 0.5);
            let dt = (off - o * g - meander) / w;
            // Deeper and shallower along its length, as runoff cut it.
            let pulse = 0.65 + 0.35 * noise::fbm(u * 5.0 - k as f32 * 2.3, 1.9, SEED ^ 0x62, 2, 2.0, 0.5);
            let begin = smoothstep(start, start + 0.12, u) * pulse;
            let a = (1.0 - dt * dt).max(0.0);
            // A rounded floor, steep walls, a low lip either side.
            let lip = 0.18 * (-((dt.abs() - 1.25) / 0.3).powi(2)).exp();
            depth = depth.max(lay.rills * d * steep * begin * (a.powf(1.4) - lip));
            floor = floor.max(a * steep * begin);
        }
        (depth, floor)
    }

    /// The rills: fine runnels between the gullies, down the fall line,
    /// strongest in the worn track (m, positive upwards). Round 3 (review:
    /// "stretched, streaky soil texture" on the gully and rill walls): the
    /// finest runnels (a centimetre or two wide, nine times as long) left
    /// out, the others a little broader and softer-sided: a soft striping
    /// down the fall line.
    fn rills(x: f32, z: f32, lay: &Lay) -> f32 {
        let (down, across) = fall(lay);
        let (wx, wz) = noise::warp(x, z, SEED ^ 0x41, 1.4, 0.05);
        let t = wx * across[0] + wz * across[1];
        let s = wx * down[0] + wz * down[1];
        // Round 5 (review: "smeared, stretched streaks" in the gullies, "the
        // rills are hard to read from view 0"): broader (a third fewer
        // across, each a third wider: thin runnels drew wavy streaks on the
        // 3 cm grid) and a third deeper.
        let r = noise::fbm(t * 4.2, s * 0.9, SEED ^ 0x42, 3, 2.0, 0.5);
        let ch = 1.0 - smoothstep(0.0, 0.22, r.abs());
        -lay.rills * 0.4 * ch * ch * (3.0 - 2.0 * ch)
    }

    /// How much the cut edges have crumbled away at plan point (x, z) (m).
    fn crumble(x: f32, z: f32, lay: &Lay) -> f32 {
        let [hx, hz] = half(lay);
        let dx = hx - x.abs();
        let dz = hz - z.abs();
        let d = dx.min(dz);
        if d > 0.08 {
            return 0.0;
        }
        let along = if dx < dz { z } else { x };
        let n = 0.5 + 0.5 * noise::fbm(along * 6.0 + 1.7, d * 3.0, SEED ^ 0x71, 3, 2.0, 0.55);
        // Now and then a deeper bite out of the edge.
        let bite = smoothstep(0.62, 0.8, 0.5 + 0.5 * noise::fbm(along * 2.2 - 3.1, 0.4, SEED ^ 0x72, 2, 2.0, 0.5));
        let k = 1.0 - d / 0.08;
        // Round 4 (review: "an uneven top edge"): deeper crumbs and bites.
        (0.016 + 0.042 * n + 0.07 * bite) * k * k
    }

    /// The soil's top at plan point (x, z) (m over the floor), before it is
    /// banked against the rocks.
    pub fn top(x: f32, z: f32, lay: &Lay) -> f32 {
        let (u, v) = uv(x, z, lay);
        let mut y = bank(u, v, lay) + mound(x, z, lay);
        let worn = track(x, z, lay);
        // Low slumps and lumps over the bank (calmer on the worn track),
        // fading out at the toe so the front cut side stays even.
        let toe = smoothstep(0.0, 0.2, u);
        y += 0.05 * noise::fbm(x * 0.8 + 1.3, z * 0.8 - 0.7, SEED, 3, 2.0, 0.5) * toe;
        y += 0.016 * noise::fbm(x * 3.1 - 0.4, z * 3.1 + 2.2, SEED ^ 0x13, 2, 2.0, 0.5) * toe * (1.0 - 0.5 * worn);
        // The track worn a little down into the bank.
        y -= 0.03 * worn * smoothstep(0.05, 0.3, u);
        // The gullies in it and the rills over it, fading at the cut edges.
        let [hx, hz] = half(lay);
        let edge = smoothstep(0.0, 0.12, hx - x.abs()) * smoothstep(0.0, 0.12, hz - z.abs());
        y -= gullies(x, z, lay).0 * edge;
        y += rills(x, z, lay) * (0.35 + 0.65 * worn) * smoothstep(0.04, 0.3, u) * edge;
        // Crumbs and clods of a few centimetres, fewer on the track.
        y += 0.006 * (1.0 - 0.5 * worn) * noise::fbm(x * 9.0 + 0.3, z * 9.0 - 4.1, SEED ^ 7, 2, 2.0, 0.5);
        y -= crumble(x, z, lay);
        y.max(0.03)
    }

    /// The soil's normal at plan point (x, z).
    pub fn normal(x: f32, z: f32, lay: &Lay) -> [f32; 3] {
        let e = 0.03;
        let gx = (top(x + e, z, lay) - top(x - e, z, lay)) / (2.0 * e);
        let gz = (top(x, z + e, lay) - top(x, z - e, lay)) / (2.0 * e);
        geo::normalize([-gx, 1.0, -gz])
    }

    /// One rock laid: its plan centre (m), length (m), heading (radians),
    /// the generator's seed and kind.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Rock {
        pub at: [f32; 2],
        pub len: f32,
        pub yaw: f32,
        pub seed: u32,
        /// The generator's rock kind ([`KIND`]).
        pub kind: usize,
        /// Whether it is one of the bedrock rib's plates.
        pub crag: bool,
        /// A plate's strike (a plan unit vector along the rib, downwards), how
        /// far its top dips towards the outside (radians), the share of its
        /// stack's lowest plate's height under the soil, the place on the rib
        /// its stack stands on (plan m) and how far it stands over the stack's
        /// lowest plate (m).
        pub dir: [f32; 2],
        pub dip: f32,
        pub sink: f32,
        pub root: [f32; 2],
        pub lift: f32,
        /// A plate's thickness: the share of its generator form's height
        /// kept ([`PLATE`] down the rib, more at the crest).
        pub thick: f32,
    }

    /// How many places down the rib hold a stack of plates (at the default
    /// count), and how thick a plate is: the share of its generator form's
    /// height kept.
    pub const STATIONS: usize = 7;
    pub const PLATE: f32 = 0.46;

    /// The bedrock rib: at each place down it a stack of plates, the strata
    /// of the bedrock broken out of the bank (three at the crest, two half
    /// way down, one where the rib dies out). Every plate of a stack lies
    /// along the rib and dips the same way, towards the outside; each one up
    /// is a little shorter, stands on the one below and is stepped back
    /// (outwards: up the bank at the crest, towards the right edge lower
    /// down), so the stack's broken edges rise as ledges facing the worn
    /// track and down the slope. The places are close enough that the
    /// stacks touch, one rib from the crest down; the biggest at the crest.
    fn rib(lay: &Lay, share: f32, cos_max: f32, out: &mut Vec<Rock>) {
        let ([lo, hi], _) = link();
        let [hx, hz] = half(lay);
        let n = ((STATIONS as f32) * share).round().clamp(2.0, 16.0) as usize;
        for k in 0..n {
            let i = 9000 + k as u32 * 4;
            let s = ((k as f32 + 0.5 + 0.4 * (sh::rnd(SEED, i, 81) - 0.5)) / n as f32).clamp(0.0, 1.0);
            let (p, tan) = rib_at(s, lay);
            if normal(p[0], p[1], lay)[1] < cos_max {
                continue;
            }
            let outward = [tan[1], -tan[0]];
            // Round 6 (review: "the crest is still a cluster of separate
            // plates, not one fractured rock rib topping the outline: crest
            // rocks at y 48 vs the reference's 24"): the crest's stacks (the
            // rib's head, `crest` 1) the biggest a little way down the rib,
            // under the outline's high point, their plates thicker, steeper,
            // less sunk and packed closer, so they rise as one outcrop.
            let crest = 1.0 - smoothstep(0.15, 0.45, s);
            let big = 1.0 - 0.65 * (s - 0.18).max(0.0) - 0.4 * (0.18 - s).max(0.0);
            let thick = PLATE + 0.1 * crest;
            let layers = if s < 0.35 {
                3
            } else if s < 0.7 {
                2
            } else {
                1
            };
            let len0 = ROCK_SIZE * (lo + (hi - lo) * (big * (0.7 + 0.3 * sh::rnd(SEED, i, 83))).clamp(0.0, 1.0));
            let turn = (sh::rnd(SEED, i, 86) - 0.5) * (0.3 - 0.15 * crest);
            let (sn, cs) = turn.sin_cos();
            let dir = [tan[0] * cs - tan[1] * sn, tan[0] * sn + tan[1] * cs];
            let dip = (14.0 + 12.0 * sh::rnd(SEED, i, 87) + 2.5 * crest).min(28.0).to_radians();
            // Round 4 (review: "separate stones laid in a line on the
            // soil"): the lowest plate deeper in the bank.
            let sink = 0.62 + 0.1 * sh::rnd(SEED, i, 88) - 0.08 * crest;
            let mut lift = 0.0_f32;
            for l in 0..layers {
                let j = i + l;
                let len = (len0 * 0.86_f32.powi(l as i32)).max(ROCK_SIZE * lo);
                let back = l as f32 * len0 * (0.3 - 0.1 * crest) + (sh::rnd(SEED, j, 84) - 0.5) * 0.04;
                let along = (sh::rnd(SEED, j, 85) - 0.5) * (0.08 - 0.04 * crest);
                let at = [p[0] + outward[0] * back + tan[0] * along, p[1] + outward[1] * back + tan[1] * along];
                // Clear of the side and front cut edges; the crest's may
                // reach the back one.
                if at[0].abs() > hx - len * 0.4 - 0.03 || at[1] > hz - len * 0.45 - 0.04 || at[1] < -hz + 0.05 {
                    continue;
                }
                out.push(Rock { at, len, yaw: 0.0, seed: 0x0147_0000 ^ j.wrapping_mul(0x9e37_79b9), kind: KIND, crag: true, dir, dip, sink, root: p, lift, thick });
                lift += len * 0.8 * thick * (0.3 + 0.12 * sh::rnd(SEED, j, 89));
            }
        }
    }

    /// Where the other rocks gather: clusters (u, v of the middle, how far
    /// round it in m, how many of the default 18, the size share range in
    /// the link's scale range). Round 3 (review: "too few stones overall
    /// ... 18 rocks of one size"): more of them on the margins, mostly small
    /// ones, a few large.
    type Zone = ([f32; 2], f32, f32, [f32; 2]);
    const ZONES: [Zone; 11] = [
        // Fallen off the rib, just inside it.
        ([0.62, 0.74], 0.2, 1.0, [0.0, 0.7]),
        // Lower down the right margin, where the rib dies out.
        ([0.26, 0.86], 0.3, 2.0, [0.0, 0.9]),
        // Up the left margin.
        ([0.76, 0.11], 0.32, 2.0, [0.0, 0.8]),
        // Half way down the left margin.
        ([0.47, 0.09], 0.24, 2.0, [0.0, 0.7]),
        // At the front left corner.
        ([0.15, 0.13], 0.25, 1.0, [0.0, 0.5]),
        // One on the open slope beside the track.
        ([0.45, 0.62], 0.4, 1.0, [0.1, 0.65]),
        // At the front right.
        ([0.13, 0.78], 0.2, 1.0, [0.0, 0.5]),
        // On the crest at the back left.
        ([0.92, 0.2], 0.2, 1.0, [0.0, 0.6]),
        // Under the crest, left of the rib.
        ([0.82, 0.45], 0.2, 1.0, [0.0, 0.6]),
        // Round 4 (review: "the reference's few large rocks half-buried
        // along the scar's edges"): one large rock at the worn track's left
        // edge half way down, one on the right margin below it (laid before
        // the others, see [`ORDER`]).
        ([0.4, 0.15], 0.1, 1.0, [0.85, 1.0]),
        ([0.3, 0.86], 0.08, 1.0, [0.8, 0.95]),
    ];

    /// The order the zones are laid in: the two large rocks first, so the
    /// smaller ones settle round them (each zone keeps its own seeds).
    const ORDER: [usize; 11] = [9, 10, 0, 1, 2, 3, 4, 5, 6, 7, 8];

    /// The rocks the bank holds: the rib's plates, then the others zone by
    /// zone (seeded throws), each at the link's scale range and never where
    /// the bank is steeper than the link's slope band, the others apart from
    /// one another, and none on the worn track.
    pub fn rocks(lay: &Lay) -> Vec<Rock> {
        let ([lo, hi], max_slope) = link();
        let share = lay.rocks.clamp(0.0, 40.0) / 18.0;
        let cos_max = max_slope.to_radians().cos();
        let [hx, hz] = half(lay);
        let mut out: Vec<Rock> = Vec::new();
        rib(lay, share.max(0.3), cos_max, &mut out);
        for (zi, (mid, reach, n, kr)) in ORDER.iter().filter_map(|&z| ZONES.get(z).map(|zone| (z, zone))) {
            let want = (n * share).round() as usize;
            let mut got = 0;
            let c = at_uv(mid[0], mid[1], lay);
            for j in 0..400u32 {
                if got >= want {
                    break;
                }
                let i = zi as u32 * 1000 + j;
                // Round the cluster's middle, most near it.
                let a = sh::rnd(SEED, i, 1) * sh::TAU;
                let d = reach * sh::rnd(SEED, i, 2).sqrt();
                let (x, z) = (c[0] + a.cos() * d, c[1] + a.sin() * d * 1.2);
                let t = sh::rnd(SEED, i, 4);
                let k = kr[0] + (kr[1] - kr[0]) * t * t;
                let len = ROCK_SIZE * (lo + (hi - lo) * k);
                // Clear of the cut edges.
                let back = len * 0.45 + 0.04;
                if x.abs() > hx - len * 0.45 - 0.04 || z > hz - len * 0.45 - 0.04 || z < -hz + back {
                    continue;
                }
                if track(x, z, lay) > 0.35 {
                    continue;
                }
                if normal(x, z, lay)[1] < cos_max {
                    continue;
                }
                let clear = out.iter().all(|r| {
                    let d = ((r.at[0] - x).powi(2) + (r.at[1] - z).powi(2)).sqrt();
                    d > (r.len + len) * 0.5 * 0.85
                });
                if !clear {
                    continue;
                }
                out.push(Rock { at: [x, z], len, yaw: sh::rnd(SEED, i, 5) * sh::TAU, seed: 0x0147_0000 ^ i.wrapping_mul(0x9e37_79b9), kind: KIND, crag: false, dir: [1.0, 0.0], dip: 0.0, sink: 0.0, root: [x, z], lift: 0.0, thick: 1.0 });
                got += 1;
            }
        }
        out
    }

    /// How many cobbles lie on the bank at the default stone count.
    pub const COBBLES: f32 = 48.0;

    /// The cobbles: stones of 10 to 24 cm broken off the rocks (a few flat
    /// fracture faces each, [`cobble`], in the rocks' stone: a generator
    /// rock costs some 2,000 triangles at any size, 48 of them would double
    /// the budget), along the left margin, down the inside of the rib and in
    /// aprons below the rocks, never on the worn track. Round 3 (review: "the reference's left margin and right rib
    /// carry many small-to-medium stones with gravel aprons").
    pub fn cobbles(lay: &Lay, rocks: &[Rock]) -> Vec<Rock> {
        let [hx, hz] = half(lay);
        let (down, across) = fall(lay);
        let want = (COBBLES * lay.stones.max(0.0)).round() as usize;
        let mut out: Vec<Rock> = Vec::new();
        for i in 0..(want as u32 * 30) {
            if out.len() >= want {
                break;
            }
            let len = 0.1 + 0.14 * sh::rnd(SEED ^ 0x3c, i, 1).powf(1.5);
            let pick = sh::rnd(SEED ^ 0x3c, i, 2);
            let (x, z) = if pick < 0.45 && !rocks.is_empty() {
                // Below a rock: its apron.
                let r = &rocks[(sh::rnd(SEED ^ 0x3c, i, 3) * rocks.len() as f32) as usize % rocks.len()];
                let along = r.len * (0.55 + 1.2 * sh::rnd(SEED ^ 0x3c, i, 4));
                let off = (sh::rnd(SEED ^ 0x3c, i, 5) - 0.5) * r.len * 1.3;
                (r.at[0] + down[0] * along + across[0] * off, r.at[1] + down[1] * along + across[1] * off)
            } else {
                let x = sh::range(SEED ^ 0x3c, i, 6, -hx, hx);
                let z = sh::range(SEED ^ 0x3c, i, 7, -hz, hz);
                let (u, v) = uv(x, z, lay);
                let (d, s) = rib_near(x, z, lay);
                let margin = smoothstep(0.24, 0.06, v) + (1.0 - smoothstep(0.15, 0.4, d)) * (1.0 - smoothstep(0.9, 1.1, s)) + 0.5 * smoothstep(0.86, 0.96, u);
                if sh::rnd(SEED ^ 0x3c, i, 8) > 0.05 + 0.8 * margin {
                    continue;
                }
                (x, z)
            };
            if x.abs() > hx - len * 0.5 - 0.03 || z.abs() > hz - len * 0.5 - 0.03 || track(x, z, lay) > 0.3 {
                continue;
            }
            let clear = rocks.iter().chain(out.iter()).all(|r| ((r.at[0] - x).powi(2) + (r.at[1] - z).powi(2)).sqrt() > (r.len + len) * 0.5 * 0.9);
            if !clear {
                continue;
            }
            out.push(Rock { at: [x, z], len, yaw: sh::rnd(SEED ^ 0x3c, i, 9) * sh::TAU, seed: 0x0c47_0000 ^ i.wrapping_mul(0x85eb_ca6b), kind: KIND, crag: false, dir: [1.0, 0.0], dip: 0.0, sink: 0.0, root: [x, z], lift: 0.0, thick: 1.0 });
        }
        out
    }

    /// The soil banked against the rocks at plan point (x, z) (m): a low
    /// ring round each, highest against its uphill side.
    fn berm(x: f32, z: f32, rocks: &[Rock], down: [f32; 2]) -> f32 {
        let mut h = 0.0_f32;
        for r in rocks {
            let rad = r.len * 0.5;
            let (dx, dz) = (x - r.at[0], z - r.at[1]);
            let d = (dx * dx + dz * dz).sqrt();
            if d > rad * 3.0 {
                continue;
            }
            let up = -(dx * down[0] + dz * down[1]) / d.max(1e-4);
            // Highest at the rock's foot, falling away smoothly (no ridge
            // with a hollow behind it). Round 4 (review: "no soil lips or
            // ledges where the plates meet the ground"): round the rib's
            // plates a higher lip all the way round, a broad ledge uphill.
            // (Higher, 0.42 over 1.15 of the radius, buried the rib.)
            let (lip, reach, low) = if r.crag { (0.28, 1.0, 0.55) } else { (0.16, 0.75, 0.25) };
            let fall_off = (-((d - rad * 0.55).max(0.0) / (rad * reach)).powi(2)).exp();
            let side = low + (1.0 - low) * smoothstep(-0.3, 0.8, up);
            h = h.max(rad * lip * fall_off * side);
        }
        h
    }

    /// Turn a mesh about the unit axis `k` by `angle` (radians), positions
    /// and normals.
    fn turn(m: &mut Mesh, k: [f32; 3], angle: f32) {
        if angle.abs() < 1e-5 {
            return;
        }
        sh::rotate(m, k, angle);
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    /// Stand mesh `m` (its foot at y = 0 round the origin) on the bank at
    /// plan point `at`: turned by `yaw`, tilted `lean` of the way from upright
    /// to the bank's normal, then let down until the bed's highest point (its
    /// vertices under `bed` m in its own frame) lies `depth` m under the soil.
    fn set_in(mut m: Mesh, at: [f32; 2], yaw: f32, lean: f32, bed: f32, depth: f32, lay: &Lay) -> Mesh {
        let low: Vec<bool> = m.vertices.iter().map(|v| v[1] < bed).collect();
        turn(&mut m, [0.0, 1.0, 0.0], yaw);
        let n = normal(at[0], at[1], lay);
        let up = geo::normalize([n[0] * lean, 1.0 - lean + n[1] * lean, n[2] * lean]);
        let axis = cross([0.0, 1.0, 0.0], up);
        let s = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if s > 1e-5 {
            turn(&mut m, [axis[0] / s, axis[1] / s, axis[2] / s], s.min(1.0).asin());
        }
        let ground = top(at[0], at[1], lay);
        let high = m
            .vertices
            .iter()
            .zip(&low)
            .filter(|(_, l)| **l)
            .map(|(v, _)| v[1] + ground - top(v[0] + at[0], v[2] + at[1], lay))
            .reduce(f32::max)
            .unwrap_or(0.0);
        geo::transform(&mut m, [1.0; 3], [at[0], ground - high - depth, at[1]]);
        m
    }

    /// Lay one of the rib's plates (rock `r`, mesh `m` with its length along
    /// x and its foot at y = 0): the rock flattened to a plate ([`PLATE`] of
    /// its height), its length along the strike `r.dir`, its top dipping
    /// `r.dip` towards the outside (right of the strike: up the bank at the
    /// crest, towards the right edge lower down), so its raised broken edge
    /// faces the worn track and down the slope; then set `r.sink` of its
    /// height under the soil at its stack's place on the rib, raised by
    /// `r.lift` onto the plates under it.
    fn plate(mut m: Mesh, r: &Rock, lay: &Lay) -> Mesh {
        geo::transform(&mut m, [1.0, r.thick, 1.0], [0.0; 3]);
        let out = [r.dir[1], -r.dir[0]];
        let (ds, dc) = r.dip.sin_cos();
        let t = [r.dir[0], 0.0, r.dir[1]];
        let n = [out[0] * ds, dc, out[1] * ds];
        let s = cross(t, n);
        for v in &mut m.vertices {
            let (p, q) = ([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
            for k in 0..3 {
                v[k] = t[k] * p[0] + n[k] * p[1] + s[k] * p[2];
                v[3 + k] = t[k] * q[0] + n[k] * q[1] + s[k] * q[2];
            }
        }
        let (at, sink) = (r.at, r.sink);
        let (lo, hi) = geo::bounds(&m);
        let mid = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let ground = top(r.root[0], r.root[1], lay);
        let h = hi[1] - lo[1];
        geo::transform(&mut m, [1.0; 3], [at[0] - mid[0], ground - lo[1] - sink * h + r.lift, at[1] - mid[1]]);
        m
    }

    /// Cut away what of a laid rock lies under the soil (`surf`, the soil's
    /// height with its banking): every triangle whose three corners are
    /// more than a centimetre under it, which no view can see, and the
    /// corners only they used.
    fn bury(m: &Mesh, surf: &impl Fn(f32, f32) -> f32) -> Mesh {
        let under: Vec<bool> = m.vertices.iter().map(|v| v[1] < surf(v[0], v[2]) - 0.01).collect();
        let mut b = MeshBuilder::new();
        let mut map = vec![u32::MAX; m.vertices.len()];
        for t in m.indices.as_chunks::<3>().0 {
            if t.iter().all(|&i| under.get(i as usize).copied().unwrap_or(true)) {
                continue;
            }
            let mut ids = [0u32; 3];
            for (k, &i) in t.iter().enumerate() {
                let (Some(slot), Some(v)) = (map.get_mut(i as usize), m.vertices.get(i as usize)) else { continue };
                if *slot == u32::MAX {
                    *slot = b.vertex([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                }
                if let Some(id) = ids.get_mut(k) {
                    *id = *slot;
                }
            }
            b.tri(ids[0], ids[1], ids[2]);
        }
        b.finish()
    }

    /// Rock `r`'s paint: the generator's broken-rock paint with its colours
    /// and grains set for weathered stone out of a bank (round 3, review:
    /// "uniform white salt-and-pepper dots on every rock, a wet glossy sheen
    /// ... the reference's stones are matte, weathered, lichen-stained"):
    /// colour A the warm grey ([`STONE`]), each rock lighter or darker by
    /// about 15 levels and a little warmer or cooler; its broad cloud (the
    /// paint's mottle) turned to brown stains ([`STAIN`], colour B) and pale
    /// lichen crusts ([`LICHEN`], colour C); fewer dark grains and no pale
    /// ones; fully rough. Round 4 (review: "about half the reference's fine
    /// detail"; "a cold teal tint"): a coarser grain (number 3: about 210
    /// per metre, 5 mm grains, two or three pixels in the reference view
    /// where round 3's 2.6 mm fell under one), more dark grains in the
    /// stains' grey-brown (so the grain reads as a rough granular face, not
    /// salt and pepper; pale grains in the lichen's tone glittered gold);
    /// each rock only warmer, never cooler.
    fn stone_paint(s: Surface, r: &Rock) -> Surface {
        let lum = 0.74 + 0.4 * sh::rnd(r.seed, 1, 61);
        let warm = 0.02 + sh::rnd(r.seed, 2, 62) * 0.05;
        let lin = |c: [u8; 3], f: f32| {
            let l = c.map(srgb_to_linear);
            [l[0] * f * (1.0 + warm), l[1] * f, l[2] * f * (1.0 - warm)]
        };
        s.set_colour(0, lin(STONE, lum))
            .set_colour(1, lin(STAIN, lum.sqrt()))
            .set_colour(2, lin(LICHEN, lum.sqrt()))
            .number(0, 1.0)
            .number(3, 0.12)
            // Round 6 (review: the rocks' fine detail 9 against 13): more dark
            // grains, in a darker stain. (The paint's fissure network, number
            // 8, drew glossy gold swirls close up; coarser grains a crackle
            // glaze; pale grains a terrazzo speckle.)
            .number(4, 0.45)
            .number(5, 0.0)
            // Round 5 (review: "large white blotches read as granite or
            // concrete"): the lichen and stain cloud fainter.
            .number(6, 0.14 + 0.1 * sh::rnd(r.seed, 3, 63))
    }

    /// `m` shaded crisp along its sharp edges: each triangle on corners of
    /// its own, each corner's normal the mean of the faces round that point
    /// within [`CREASE`] of the triangle's own (area weighted), so a broken
    /// face reads as one flat plane with a crisp arris where it meets the
    /// next, and only gentle bends stay smooth. The triangles are the same.
    fn crease(m: &Mesh) -> Mesh {
        use std::collections::HashMap;
        let cos_max = CREASE.to_radians().cos();
        let mut ids: HashMap<[i32; 3], usize> = HashMap::new();
        let weld: Vec<usize> = m
            .vertices
            .iter()
            .map(|v| {
                let n = ids.len();
                *ids.entry([(v[0] * 4000.0).round() as i32, (v[1] * 4000.0).round() as i32, (v[2] * 4000.0).round() as i32]).or_insert(n)
            })
            .collect();
        let tris = m.indices.as_chunks::<3>().0;
        let pos = |i: u32| m.vertices.get(i as usize).map_or([0.0; 3], |v| [v[0], v[1], v[2]]);
        let face: Vec<[f32; 3]> = tris
            .iter()
            .map(|t| {
                let (a, b, c) = (pos(t[0]), pos(t[1]), pos(t[2]));
                cross([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]])
            })
            .collect();
        let unit: Vec<[f32; 3]> = face.iter().map(|f| geo::normalize(*f)).collect();
        let mut round: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
        for (f, t) in tris.iter().enumerate() {
            for &i in t {
                if let Some(list) = weld.get(i as usize).and_then(|&w| round.get_mut(w)) {
                    list.push(f);
                }
            }
        }
        let mut b = MeshBuilder::new();
        for (f, t) in tris.iter().enumerate() {
            let own = unit.get(f).copied().unwrap_or([0.0, 1.0, 0.0]);
            let mut c = [0u32; 3];
            for (k, &i) in t.iter().enumerate() {
                let mut s = [0.0_f32; 3];
                for &g in weld.get(i as usize).and_then(|&w| round.get(w)).map_or(&[][..], |l| l.as_slice()) {
                    let (Some(u), Some(a)) = (unit.get(g), face.get(g)) else { continue };
                    if u[0] * own[0] + u[1] * own[1] + u[2] * own[2] >= cos_max {
                        s = [s[0] + a[0], s[1] + a[1], s[2] + a[2]];
                    }
                }
                let n = if s[0] * s[0] + s[1] * s[1] + s[2] * s[2] > 1e-20 { geo::normalize(s) } else { own };
                if let Some(slot) = c.get_mut(k) {
                    *slot = b.vertex(pos(i), n);
                }
            }
            b.tri(c[0], c[1], c[2]);
        }
        b.finish()
    }

    /// One rock of the medium rocks, as the generator makes it (its fine dark
    /// block, kind [`KIND`]: the group with its `mix` param at 0 lays every
    /// rock as that block, the first at 0.8 of the typical size, so one call
    /// makes one rock at the length asked for), painted by [`stone_paint`],
    /// its foot centred on the origin.
    fn rock_part(r: &Rock, density: f32) -> Option<(Mesh, Surface)> {
        let size = r.len * ROCK_SIZE / GROUP_LEN[0];
        let p = crate::medium_rocks::group(1, size, crate::medium_rocks::COLOR, ROUGH, 0.0, WEAR, r.seed, density).into_iter().next()?;
        let s = stone_paint(p.surface?, r);
        let mut m = p.mesh;
        let (lo, hi) = geo::bounds(&m);
        geo::transform(&mut m, [1.0; 3], [-(lo[0] + hi[0]) * 0.5, -lo[1], -(lo[2] + hi[2]) * 0.5]);
        Some((m, s))
    }

    /// A broken fragment: an irregular chip of `n`-sided form (8 an
    /// octahedron's faces for grit, 20 an icosahedron's for a stone), `size`
    /// across, flatter than wide, each face its own flat facet; its foot at
    /// y = 0 round the origin.
    fn chip(seed: u32, i: u32, size: f32, stone: bool) -> Mesh {
        let src = if stone { sh::icosphere(0) } else { octahedron() };
        let flat = sh::range(seed, i, 21, 0.45, 0.8);
        let wide = sh::range(seed, i, 22, 0.7, 1.0);
        // Each corner pushed in or out on its own, so no two chips match.
        let pos: Vec<[f32; 3]> = src
            .vertices
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let j = sh::range(seed, i * 64 + k as u32, 23, 0.72, 1.18);
                [v[0] * size * 0.5 * j, v[1] * size * 0.5 * flat * j, v[2] * size * 0.5 * wide * j]
            })
            .collect();
        let mut b = MeshBuilder::new();
        for t in src.indices.as_chunks::<3>().0 {
            let p = t.map(|k| pos.get(k as usize).copied().unwrap_or([0.0; 3]));
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = geo::normalize(cross(e1, e2));
            let a = b.vertex(p[0], n);
            let c = b.vertex(p[1], n);
            let d = b.vertex(p[2], n);
            b.tri(a, c, d);
        }
        let mut m = b.finish();
        sh::to_ground(&mut m);
        m
    }

    /// A cobble `len` long: a round stone (an icosphere's 80 faces) broken
    /// by six to nine fracture planes, each flattening a cap of it to one
    /// flat face, then made flatter and narrower than long; each triangle
    /// shaded flat, so a fracture face reads as one crisp facet. Its foot at
    /// y = 0 round the origin.
    fn cobble(seed: u32, len: f32) -> Mesh {
        let src = sh::icosphere(1);
        let cuts: Vec<([f32; 3], f32)> = (0..6 + (sh::rnd(seed, 0, 90) * 4.0) as u32)
            .map(|k| {
                let n = geo::normalize([sh::rnd(seed, k, 91) - 0.5, (sh::rnd(seed, k, 92) - 0.3) * 0.8, sh::rnd(seed, k, 93) - 0.5]);
                (n, sh::range(seed, k, 94, 0.4, 0.74))
            })
            .collect();
        let flat = sh::range(seed, 1, 95, 0.45, 0.7);
        let wide = sh::range(seed, 2, 96, 0.65, 0.9);
        let pos: Vec<[f32; 3]> = src
            .vertices
            .iter()
            .map(|v| {
                let mut p = geo::normalize([v[0], v[1], v[2]]);
                for (n, d) in &cuts {
                    let over = p[0] * n[0] + p[1] * n[1] + p[2] * n[2] - d;
                    if over > 0.0 {
                        p = [p[0] - n[0] * over, p[1] - n[1] * over, p[2] - n[2] * over];
                    }
                }
                [p[0] * len * 0.5, p[1] * len * 0.5 * flat, p[2] * len * 0.5 * wide]
            })
            .collect();
        let mut b = MeshBuilder::new();
        for t in src.indices.as_chunks::<3>().0 {
            let p = t.map(|k| pos.get(k as usize).copied().unwrap_or([0.0; 3]));
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = geo::normalize(cross(e1, e2));
            let a = b.vertex(p[0], n);
            let c = b.vertex(p[1], n);
            let d = b.vertex(p[2], n);
            b.tri(a, c, d);
        }
        let mut m = b.finish();
        sh::to_ground(&mut m);
        m
    }

    /// A unit octahedron (counter-clockwise from outside).
    fn octahedron() -> Mesh {
        let mut b = MeshBuilder::new();
        let p = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
        for q in p {
            b.vertex(q, q);
        }
        for [a, c, d] in [[0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0], [0, 4, 3], [4, 1, 3], [1, 5, 3], [5, 0, 3]] {
            b.tri(a, c, d);
        }
        b.finish()
    }

    /// The fragments' paints: the rocks' stone a step darker, as it is and
    /// a step paler; and (round 4, review: the cut faces "dotted with white
    /// beads ... the reference shows ... grey stones") the stones in the cut
    /// sides, half in shade under the bank's lip.
    /// Round 6 (review: "round black dots in even rows ... the reference
    /// shows angular grey stones in crumbly loam"): the cut sides' stones a
    /// grey brown about the rocks' own tone, not a dark grey (a little
    /// warmer: in the cut sides' shade the cool fill greys them).
    fn chip_paints(stone: &Surface) -> [Surface; 4] {
        let a = stone.colour(0);
        let k = |f: f32, s: u32| stone.seed(s).tint([a[0] * f, a[1] * f, a[2] * f]);
        let g = (a[0] + a[1] + a[2]) / 3.0;
        [k(0.74, 11), k(0.95, 12), k(1.12, 13), stone.seed(14).tint([g * 1.2, g, g * 0.78])]
    }

    /// How many crumbs and clods of soil lie on the bank at the default
    /// stone count.
    pub const CLODS: f32 = 460.0;

    /// The soil's paints: the loam as folded for a ground it covers; on the
    /// worn track the same paint a step and two steps paler and dustier (its
    /// red pulled back a little, as dry dust on worn soil); and a step darker
    /// in damper patches off the track. Round 3 (review: "the soil is too
    /// even, mid-scale mottle 5 against 9"): the pale and dark patches are
    /// broken up over the whole bank at a few tens of centimetres (see
    /// [`soil`]), the loam's pale grains drawn a little closer to its earth,
    /// and its crumb a little closer (clump 0.9, worn soil trodden down:
    /// fewer pores and lower lumps, whose shade drew long streaks down the
    /// gully walls at 1), so the grain reads as texture rather than
    /// speckle. The cut
    /// sides take the loam's plain paint (no crumb: round 2's crumb drew
    /// near-black pores on the front face) in the folded heap's clod tone,
    /// with small stones set in it as the ground recipe sets stones in a
    /// soil (number 1 their size, about 2.5 cm, number 2 how many), in a
    /// grey-brown stone tone close to the loam's: dark loam with embedded
    /// stones (a paler stone and more of them read as polka dots); its clump
    /// (number 6, the plain paint's 7 cm cloud) low, so the face reads as one
    /// even loam rather than camouflage blotches. (Round 2 tried
    /// the heap's body tone on the top: a grey mauve beside the reference's
    /// warm tan.)
    ///
    /// Round 4 (the owner on round 2: "looks more like sand than dry dirt";
    /// review of round 3: "too light and pink-orange ... too even"): dry
    /// sand is loose single grains, dry loam lies in crumbs and clods with
    /// its grit masked (soil-texture field guides). So the loam's crumb is
    /// coarser ([`CRUMB`]: lumps of about 1.5 cm, crumbs of 7 mm, three times
    /// round 3's, so the earth reads as clods in the reference view where
    /// round 3's fine grain read as sand), in a darker, less red earth
    /// ([`EARTH`]) with its pale grains a grey-brown close to it
    /// ([`GRAIN`]), not pink. The four tones: the bank's earth, a paler
    /// dusty tone and a paler still (a little greyer, trodden closer), and a
    /// darker damp tone, loose. (A dry crust cracked into plates, the ground
    /// recipe's cracks, drew glossy tiles at this scale; the crumb on the cut
    /// sides drew them near black, 48 against the reference's 74, as round
    /// 2's did.) The cut sides keep the plain paint in a greyer loam
    /// ([`CUT`]; review: "smooth plaster dotted with white beads ... the side
    /// face too red"), with small grey stones of about 2 cm set in it (and
    /// the bigger ones as geometry, [`chip_paints`]) and a stronger mottle,
    /// so the face reads granular.
    ///
    /// Round 5 (review of round 4: "the whole top is still an even carpet of
    /// small pale granules ... loose grit"; "the reference's dry dirt has a
    /// compacted, dusty skin, with smoother worn ground between the rills
    /// and fine gravel pressed in"): a dry soil's surface seals into a
    /// compact crust once rain has washed its loose crumbs away (soil-crust
    /// guides). So the bank's crumb is finer ([`CRUMB`]: its grains under a
    /// pixel in the reference view, where they average out, its lumps and
    /// crumbs still there close up) and, over most of it, compact (clump
    /// just over 0.8: few pores, low lumps); on the worn track and in dusty
    /// patches it is a little paler and greyer, with fine gravel of about a
    /// centimetre pressed into it (the ground recipe's stones, in a grey
    /// brown). The loose crumb (clump near 1: hollows and pores) stays where
    /// loose soil lies: the margins, round the rocks (the soil banked
    /// against them), the gullies' walls and loose patches ([`LOOSE`]), and
    /// the darker damp patches. The four tones: the compact earth, the
    /// dusty gravelly track, the loose crumb, the damp crumb. (A plain,
    /// crumbless skin read as smooth mud with pale dots, its edges blocky
    /// against the crumb.) Every tone's third colour (the stones' pale
    /// share) is the gravel's own, so no stone shows as a pale bead.
    fn soil_paints(paint: &Surface) -> ([Surface; 4], Surface) {
        let lin = |c: [u8; 3]| c.map(srgb_to_linear);
        let a = lin(EARTH);
        let g = lin(GRAVEL);
        let earth = paint.set_colour(0, a).set_colour(1, lin(GRAIN)).set_colour(2, g).number(6, 0.84).number(7, CRUMB);
        let tone = |f: [f32; 3]| earth.tint([a[0] * f[0], a[1] * f[1], a[2] * f[2]]);
        let dusty = tone([1.04, 1.06, 1.09]).set_colour(1, g).set_colour(2, g).number(1, 0.014).number(2, 0.22).number(6, 0.82);
        let loose = earth.number(6, 0.94);
        let damp = tone([0.76, 0.76, 0.76]).number(6, 0.95);
        // Round 6 (review: the cut faces' "round black dots in even rows";
        // "too dark (61 vs 74) and smooth (fine 7 vs 12)"): no painted
        // stones at all (the recipe's stones are domes on a cell grid: big
        // ones read as dots, fine ones as rows of rivets), a paler earth with
        // a stronger mottle ([`CUT`]), and the stones and pebbles in it all
        // real geometry, more of them. (Tried and dropped: the loam's crumb,
        // even at its finest a hard black-and-pale speckle here, fine grain
        // 26 to 45 against the reference's 8 to 13, as the key light grazes
        // the front face and every lump's shade falls across it; and the
        // recipe's crushed fragments, a pattern of scales.)
        let c = lin(CUT[1]);
        let cut = paint.extras(0).set_colour(0, lin(CUT[0])).set_colour(1, c).set_colour(2, c).number(2, 0.0).number(6, CUT_MOTTLE);
        ([earth, dusty, loose, damp], cut)
    }

    /// The cut sides' mottle (the ground recipe's clump: its 7 cm cloud of
    /// lighter and darker earth, and as much relief): stronger than round
    /// 5's 0.3, so the face reads as uneven, crumbly earth.
    const CUT_MOTTLE: f32 = 0.5;

    /// The fine gravel pressed into the track (sRGB): a grey brown.
    const GRAVEL: [u8; 3] = [98, 90, 80];
    /// Where loose crumb lies in patches in the open (a noise threshold).
    const LOOSE: f32 = 0.42;

    /// The bank's dry earth and its crumb's pale grains (sRGB): the folded
    /// loam's turf body (104, 83, 68) a little darker (the crumb's cool pores
    /// and shade grey it, so the paint keeps its warmth);
    /// the grains a grey-brown a step paler (the loam's own are 158, 117,
    /// 93: a pink speckle under the studio key).
    const EARTH: [u8; 3] = [97, 78, 63];
    const GRAIN: [u8; 3] = [118, 104, 92];
    /// The crumb's scale (the ground recipe's number 7: 1 + 49 x per m): 29
    /// per m, plates of 3.4 cm (round 3's 1, 50 per m, drew a sandy speckle
    /// in pale pink grains; round 4's 0.42, 22 per m, an even carpet of
    /// granules, fine grain 21 to 24 against the reference's 14 to 17).
    const CRUMB: f32 = 0.85;

    /// The cut sides' paint (sRGB): a darker, greyer loam than the top's (a
    /// cut through the bank, under the dry crust), and the grey stones set
    /// in it.
    /// Round 5 (review: "a blurred photo of lumps ... the reference's cut
    /// faces are crumbly, with small sharp stones"): the mottle calmer and
    /// many small dark stones of about 1.3 cm.
    /// Round 6: the earth paler (the crumb's pores and shade darken it by
    /// about a third), its crumb's pale grains a grey brown.
    /// Round 6: the earth paler (the face lifted towards the reference's
    /// L 74).
    const CUT: [[u8; 3]; 2] = [[96, 82, 69], [96, 86, 76]];

    /// The soil: its top (four tones: by how worn it is, and in pale dusty
    /// and darker damp patches over the bank) and its four cut sides, the top
    /// banked against `rocks`.
    fn soil(lay: &Lay, rocks: &[Rock]) -> ([Mesh; 4], Mesh) {
        let [hx, hz] = half(lay);
        let (down, _) = fall(lay);
        let surf = |x: f32, z: f32| top(x, z, lay) + berm(x, z, rocks, down);
        let nx = ((2.0 * hx / CELL).round() as usize).clamp(8, 400);
        let nz = ((2.0 * hz / CELL).round() as usize).clamp(8, 400);
        let px = |k: usize| -hx + 2.0 * hx * k as f32 / nx as f32;
        let pz = |k: usize| -hz + 2.0 * hz * k as f32 / nz as f32;
        let row = nx + 1;
        let mut b = MeshBuilder::new();
        for j in 0..=nz {
            for i in 0..=nx {
                let (x, z) = (px(i), pz(j));
                b.vertex([x, surf(x, z), z], [0.0, 1.0, 0.0]);
            }
        }
        let mut quads: Vec<([u32; 4], usize)> = Vec::with_capacity(nx * nz);
        for j in 0..nz {
            for i in 0..nx {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
                // How worn: pale dusty patches of a few tens of centimetres
                // over the whole bank, a little more of them on the worn
                // track, and darker damp patches between. Round 4 (review:
                // the track 124 against the reference's 100, paler than the
                // bank round it; "lacks darker damp and dusty variation"):
                // the track no paler than the rest, the patches over all of
                // it.
                let (x, z) = ((px(i) + px(i + 1)) * 0.5, (pz(j) + pz(j + 1)) * 0.5);
                let patch = noise::fbm(x * 2.2 - 2.0, z * 2.2 + 1.1, SEED ^ 0x81, 3, 2.0, 0.55);
                let w = 0.3 * track(x, z, lay) + 0.55 * patch + 0.15 * noise::fbm(x * 7.0 + 0.6, z * 7.0 - 1.9, SEED ^ 0x82, 2, 2.0, 0.5);
                // Round 6 (review: "gully floors filled with very dark crumb
                // ... the reference's rills are soft, dusty and only slightly
                // darker than the track"): runoff leaves a rill's floor a lag
                // of dust and fine gravel, not damp; so the floors take the
                // dusty gravelly tone and their walls the compact earth (no
                // damp, no loose crumb in a gully).
                let (gd, gf) = gullies(x, z, lay);
                let damp = noise::fbm(x * 1.6 + 5.1, z * 1.6 - 3.3, SEED ^ 0x83, 3, 2.0, 0.55);
                // Round 5: loose crumb on the margins, banked round the
                // rocks and in patches; the compact skin elsewhere, dustier
                // on the track. Round 6 (review: "up close the crest soil is
                // still a loose granular crumb ... firmer"): towards the
                // crest only right round the rocks' feet.
                let (u, v) = uv(x, z, lay);
                let crest = smoothstep(0.7, 0.85, u);
                let edge = !(0.06..=0.95).contains(&v) || u < 0.03;
                let banked = berm(x, z, rocks, down) > 0.01 + 0.02 * crest;
                let gully = gd > 0.008;
                let patchy = noise::fbm(x * 3.3 + 2.7, z * 3.3 - 0.9, SEED ^ 0x84, 2, 2.0, 0.5) > LOOSE + 0.3 * crest;
                let t = if gully && gf >= 0.5 {
                    1
                } else if gully {
                    0
                } else if damp < -0.2 && track(x, z, lay) < 0.5 {
                    3
                } else if banked || ((edge || patchy) && crest < 0.5) {
                    2
                } else if track(x, z, lay) > 0.55 || w > 0.3 {
                    1
                } else {
                    0
                };
                quads.push(([a, a + r, a + r + 1, a + 1], t));
            }
        }
        // Normals from the whole top, so the tones share them at their seams.
        let mut whole = b.finish();
        smooth_normals(&mut whole);
        let mut tops: [MeshBuilder; 4] = Default::default();
        let mut map = vec![[u32::MAX; 4]; whole.vertices.len()];
        for (q, t) in &quads {
            let t = (*t).min(3);
            let mut ids = [0u32; 4];
            let (Some(slots), Some(b)) = (map.get_mut(..), tops.get_mut(t)) else { continue };
            for (k, &vi) in q.iter().enumerate() {
                let (Some(slot), Some(v)) = (slots.get_mut(vi as usize).and_then(|m| m.get_mut(t)), whole.vertices.get(vi as usize)) else { continue };
                if *slot == u32::MAX {
                    *slot = b.vertex([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                }
                if let Some(id) = ids.get_mut(k) {
                    *id = *slot;
                }
            }
            b.quad(ids[0], ids[1], ids[2], ids[3]);
        }
        let tops = tops.map(MeshBuilder::finish);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out (crumbs, clods and stones in the cut), most near
        // the crumbled top.
        let mut s = MeshBuilder::new();
        let outs: [[f32; 3]; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (k, out) in outs.iter().enumerate() {
            // The side's top edge on the top's own edge points (no slit
            // between them), its rows as many as its height needs.
            let n = if k < 2 { nx } else { nz };
            let edge: Vec<(f32, f32)> = (0..=n)
                .map(|c| match k {
                    0 => (px(c), -hz),
                    1 => (px(c), hz),
                    2 => (-hx, pz(c)),
                    _ => (hx, pz(c)),
                })
                .collect();
            let tall = edge.iter().map(|(x, z)| surf(*x, *z)).fold(0.0_f32, f32::max);
            let rows = ((tall / WALL_ROW).ceil() as usize).clamp(2, WALL_ROWS);
            let first = s.mesh.vertices.len() as u32;
            for (x, z) in &edge {
                let a = if k < 2 { *x } else { *z };
                let y0 = surf(*x, *z);
                for r in 0..=rows {
                    let t = r as f32 / rows as f32;
                    let y = y0 * (1.0 - t);
                    // A cut bank leans back: its foot stands out from the
                    // top's edge by a share of the height above it.
                    let batter = BATTER * (y0 - y);
                    let push = if r == 0 || r == rows {
                        0.0
                    } else {
                        let near_top = 1.0 + 0.8 * (1.0 - t);
                        near_top * (0.012 * noise::fbm(a * 7.0 + k as f32 * 7.1, y * 9.0, SEED ^ 6, 3, 2.0, 0.5) + 0.006 * noise::fbm(a * 23.0, y * 25.0 + k as f32, SEED ^ 0x16, 2, 2.0, 0.5))
                    };
                    s.vertex([x + out[0] * (push + batter), y, z + out[2] * (push + batter)], *out);
                }
            }
            let col = (rows + 1) as u32;
            for c in 0..n as u32 {
                for r in 0..rows as u32 {
                    let a = first + c * col + r;
                    let d = first + (c + 1) * col + r;
                    let v = |i: u32| s.mesh.vertices.get(i as usize).map_or([0.0; 3], |p| [p[0], p[1], p[2]]);
                    let (pa, pb, pc) = (v(a), v(a + 1), v(d + 1));
                    let e1 = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let e2 = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
                    let f = cross(e1, e2);
                    if f[0] * out[0] + f[2] * out[2] >= 0.0 {
                        s.quad(a, a + 1, d + 1, d);
                    } else {
                        s.quad(a, d, d + 1, a + 1);
                    }
                }
            }
        }
        let mut sides = s.finish();
        smooth_normals(&mut sides);
        (tops, sides)
    }

    /// Crumbs and clods of the soil lying on its top (round 4, the owner:
    /// "looks more like sand than dry dirt"; dry loam lies in clods, sand in
    /// loose grains): lumps of 1.5 to 5 cm, a few flat faces each, a third
    /// to a half in the soil, most on the margins, round the rocks and on
    /// the rib, fewer on the worn track; each in the bank's earth or its
    /// damp tone (merged into the loose crumb's and the damp crumb's tops,
    /// `tops[2]` and `tops[3]`).
    fn clods(lay: &Lay, rocks: &[Rock], tops: &mut [Mesh; 4]) {
        let [hx, hz] = half(lay);
        let (ix, iz) = (hx - 0.04, hz - 0.04);
        let want = (CLODS * lay.stones.max(0.0)) as u32;
        let mut laid = 0u32;
        for i in 0..want * 6 {
            if laid >= want {
                break;
            }
            let x = sh::range(SEED ^ 0xc1, i, 1, -ix, ix);
            let z = sh::range(SEED ^ 0xc1, i, 2, -iz, iz);
            let (u, v) = uv(x, z, lay);
            let near = rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * 1.3).powi(2));
            let on = rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * 0.45).powi(2));
            let margin = smoothstep(0.3, 0.08, v) + smoothstep(0.75, 0.95, v) + smoothstep(0.8, 0.95, u);
            let keep = 0.3 + 0.3 * margin + if near { 0.35 } else { 0.0 } - 0.22 * track(x, z, lay);
            if on || sh::rnd(SEED ^ 0xc1, i, 3) > keep {
                continue;
            }
            let size = 0.015 + 0.035 * sh::rnd(SEED ^ 0xc1, i, 4).powi(2);
            let m = chip(SEED ^ 0xc1, i, size, false);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(SEED ^ 0xc1, i, 5) * sh::TAU, 0.9, height * 0.4, height * (0.3 + 0.2 * sh::rnd(SEED ^ 0xc1, i, 6)), lay);
            let tone = if sh::rnd(SEED ^ 0xc1, i, 7) < 0.4 { 3 } else { 2 };
            if let Some(t) = tops.get_mut(tone) {
                geo::merge(t, &placed);
            }
            laid += 1;
        }
    }

    /// How many crumbs of soil stand out of the cut sides at the default
    /// stone count.
    pub const WALL_CRUMBS: f32 = 300.0;

    /// Crumbs of the loam standing out of the cut sides (round 6, review:
    /// the cut faces "too smooth (fine 7 vs 12)"; the reference's are
    /// crumbly): lumps of 1.2 to 2.8 cm, a few flat faces each, about half
    /// of each proud of the face, most in its upper half (the crumbly
    /// topsoil under the bank's lip), merged into the sides (`sides`, the
    /// cut sides' own paint).
    fn wall_crumbs(lay: &Lay, sides: &mut Mesh) {
        let [hx, hz] = half(lay);
        let (ix, iz) = (hx - 0.02, hz - 0.02);
        let want = (WALL_CRUMBS * lay.stones.max(0.0)) as u32;
        for i in 0..want {
            let k = (sh::rnd(SEED ^ 0xa7, i, 1) * 4.0) as usize % 4;
            let a = sh::rnd(SEED ^ 0xa7, i, 2) * 2.0 - 1.0;
            let (x, z, out) = match k {
                0 => (a * ix, -hz, [0.0, 0.0, -1.0]),
                1 => (a * ix, hz, [0.0, 0.0, 1.0]),
                2 => (-hx, a * iz, [-1.0, 0.0, 0.0]),
                _ => (hx, a * iz, [1.0, 0.0, 0.0]),
            };
            let wall = top(x, z, lay);
            let size = 0.012 + 0.016 * sh::rnd(SEED ^ 0xa7, i, 3);
            if wall < size * 3.0 {
                continue;
            }
            let y = size * 0.5 + (wall - size * 1.5) * (1.0 - sh::rnd(SEED ^ 0xa7, i, 4).powf(1.4));
            let mut m = chip(SEED ^ 0xa7, i, size, false);
            turn(&mut m, [0.0, 1.0, 0.0], sh::rnd(SEED ^ 0xa7, i, 5) * sh::TAU);
            let lift = -size * 0.05 - BATTER * (wall - y);
            geo::transform(&mut m, [1.0; 3], [x - out[0] * lift, y, z - out[2] * lift]);
            geo::merge(sides, &m);
        }
    }

    /// The stony soil scar laid: the soil (its top in four tones, with its
    /// clods, and its cut sides), each rock and cobble its own part (the
    /// rib's rocks laid as plates), the fragments in three tones and the cut
    /// sides' stones in a fourth.
    /// Standing on the floor (y = 0), its centre over the origin.
    pub fn lay(lay: Lay) -> Vec<Part> {
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let (tones, wall) = soil_paints(&paint);
        let rocks = rocks(&lay);
        let (mut tops, mut sides) = soil(&lay, &rocks);
        clods(&lay, &rocks, &mut tops);
        wall_crumbs(&lay, &mut sides);
        let mut parts: Vec<Part> = tops.into_iter().zip(tones).filter(|(m, _)| !m.indices.is_empty()).map(|(m, s)| Part::surfaced(m, s)).collect();
        parts.push(Part::surfaced(sides, wall));
        let (down, across) = fall(&lay);
        let surf = |x: f32, z: f32| top(x, z, &lay) + berm(x, z, &rocks, down);
        let cobbles = cobbles(&lay, &rocks);
        let mut stone: Option<Surface> = None;
        for r in &rocks {
            let density = if r.crag { ROCK_DENSITY[0] } else { ROCK_DENSITY[1] };
            let Some((m, s)) = rock_part(r, density) else { continue };
            let (_, hi) = geo::bounds(&m);
            let height = hi[1].max(0.01);
            let placed = if r.crag {
                // A plate of the bedrock rib.
                plate(m, r, &lay)
            } else {
                // Lying with the bank, a third to a half under the soil.
                let sink = lay.sink * (0.8 + 0.3 * sh::rnd(r.seed, 5, 73));
                set_in(m, r.at, r.yaw, 0.75, height * 0.1, height * sink * 0.85, &lay)
            };
            parts.push(Part::surfaced(crease(&bury(&placed, &surf)), s));
            if stone.is_none() {
                stone = Some(s);
            }
        }
        let Some(stone) = stone else { return parts };
        let paints = chip_paints(&stone);
        let mut bins: [Mesh; 4] = Default::default();
        let [hx, hz] = half(&lay);
        let (ix, iz) = (hx - 0.03, hz - 0.03);
        let inside = |x: f32, z: f32| x.abs() < ix && z.abs() < iz;
        let amount = lay.stones.max(0.0);
        let on_rock = |x: f32, z: f32, k: f32| rocks.iter().chain(cobbles.iter()).any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * k).powi(2));
        // Stones of a few centimetres: most in aprons below the rocks (and
        // banked on their uphill side), the rest along the margins and the
        // crest; hardly any on the worn track.
        let n_stones = (260.0 * amount) as u32;
        let mut laid = 0u32;
        for i in 0..n_stones * 8 {
            if laid >= n_stones {
                break;
            }
            let (x, z) = if i % 3 != 2 && !rocks.is_empty() {
                let r = &rocks[(sh::rnd(SEED, i, 30) * rocks.len() as f32) as usize % rocks.len()];
                let below = sh::rnd(SEED, i, 39) < 0.75;
                let along = r.len * (0.4 + 1.1 * sh::rnd(SEED, i, 31).powf(1.6)) * if below { 1.0 } else { -0.5 };
                let off = (sh::rnd(SEED, i, 32) - 0.5) * r.len * (0.9 + along.abs() / r.len);
                (r.at[0] + down[0] * along + across[0] * off, r.at[1] + down[1] * along + across[1] * off)
            } else {
                let x = sh::range(SEED, i, 33, -ix, ix);
                let z = sh::range(SEED, i, 34, -iz, iz);
                let (u, v) = uv(x, z, &lay);
                let rib = 1.0 - smoothstep(0.1, 0.45, rib_near(x, z, &lay).0);
                let margin = smoothstep(0.25, 0.08, v) + smoothstep(0.78, 0.94, v) + smoothstep(0.82, 0.95, u) + rib;
                let keep = 0.08 + 0.6 * margin - 0.5 * track(x, z, &lay);
                if sh::rnd(SEED, i, 35) > keep {
                    continue;
                }
                (x, z)
            };
            if !inside(x, z) || on_rock(x, z, 0.4) || (track(x, z, &lay) > 0.8 && sh::rnd(SEED, i, 40) < 0.7) {
                continue;
            }
            let size = 0.025 + 0.065 * sh::rnd(SEED, i, 36).powi(2);
            let m = chip(SEED, i, size, true);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(SEED, i, 37) * sh::TAU, 0.8, height * 0.3, height * 0.3, &lay);
            geo::merge(&mut bins[(sh::rnd(SEED, i, 38) * 3.0) as usize % 3], &placed);
            laid += 1;
        }
        // The cobbles, each in one of the three stone tones, a third to a
        // half in the soil.
        for (i, c) in cobbles.iter().enumerate() {
            let i = i as u32;
            let m = cobble(c.seed, c.len);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, c.at, c.yaw, 0.8, height * 0.2, height * (0.25 + 0.2 * sh::rnd(c.seed, i, 74)), &lay);
            geo::merge(&mut bins[(sh::rnd(c.seed, i, 75) * 3.0) as usize % 3], &bury(&placed, &surf));
        }
        // Grit: a fine gravel layer over the whole bank, thick round the
        // rocks, thinner on the worn track (round 6: and only a little more
        // in the gullies' floors, whose dark grit read as damp stripes).
        // Round 4: fewer (the soil's own clods take their place on the
        // budget; grit everywhere read as sand). Round 6: fewer still (the
        // cut sides' crumbs take their place).
        let n_grit = (850.0 * amount) as u32;
        laid = 0;
        for i in 0..n_grit * 5 {
            if laid >= n_grit {
                break;
            }
            let x = sh::range(SEED ^ 0x77, i, 40, -ix, ix);
            let z = sh::range(SEED ^ 0x77, i, 41, -iz, iz);
            let near = rocks.iter().any(|r| {
                let d = [x - r.at[0], z - r.at[1]];
                let along = d[0] * down[0] + d[1] * down[1];
                let off = (d[0] * across[0] + d[1] * across[1]).abs();
                along > -r.len * 0.7 && along < r.len * 1.7 && off < r.len * 0.8
            });
            // Gravel bands down the fall line (round 3: "the reference's scar
            // has dusty patches, gravel bands"), and thick along the rib.
            let t = x * across[0] + z * across[1];
            let along = x * down[0] + z * down[1];
            let band = smoothstep(0.15, 0.4, noise::fbm(t * 4.5 + 2.3, along * 0.8, SEED ^ 0x78, 2, 2.0, 0.5));
            let rib = 1.0 - smoothstep(0.1, 0.4, rib_near(x, z, &lay).0);
            let keep = 0.22 + 0.1 * gullies(x, z, &lay).1 + 0.45 * band + 0.4 * rib + if near { 0.6 } else { 0.0 } - 0.18 * track(x, z, &lay);
            if sh::rnd(SEED ^ 0x77, i, 42) > keep || on_rock(x, z, 0.38) {
                continue;
            }
            let size = 0.01 + 0.024 * sh::rnd(SEED ^ 0x77, i, 43).powi(2);
            let m = chip(SEED ^ 0x77, i, size, false);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(SEED ^ 0x77, i, 44) * sh::TAU, 0.9, height * 0.4, height * 0.35, &lay);
            // Round 6: in a gully's floor only the paler tones (a dusty lag
            // of fine gravel, not dark grit).
            let tone = (sh::rnd(SEED ^ 0x77, i, 45) * 3.0) as usize % 3;
            let tone = if gullies(x, z, &lay).1 > 0.5 { tone.max(1) } else { tone };
            geo::merge(&mut bins[tone], &placed);
            laid += 1;
        }
        // Stones and pebbles set in the cut sides. Round 6 (review: "many
        // round black dots in even rows ... the reference shows angular grey
        // stones in crumbly loam"; "fewer angular grey-brown stones of varied
        // size, half buried"): fewer of them, the bigger ones broken
        // cobbles (flat fracture faces), the sizes from 2 to 12 cm, about
        // half of each proud of the face, more of them near its top (the
        // stony topsoil) than at its foot.
        let n_wall = (220.0 * amount) as u32;
        for i in 0..n_wall {
            let k = (sh::rnd(SEED ^ 0x99, i, 50) * 4.0) as usize % 4;
            let a = sh::rnd(SEED ^ 0x99, i, 51) * 2.0 - 1.0;
            let (x, z, out) = match k {
                0 => (a * ix, -hz, [0.0, 0.0, -1.0]),
                1 => (a * ix, hz, [0.0, 0.0, 1.0]),
                2 => (-hx, a * iz, [-1.0, 0.0, 0.0]),
                _ => (hx, a * iz, [1.0, 0.0, 0.0]),
            };
            let wall = top(x, z, &lay);
            let size = 0.02 + 0.1 * sh::rnd(SEED ^ 0x99, i, 52).powf(1.7);
            if wall < size * 1.6 {
                continue;
            }
            let y = size * 0.3 + (wall - size * 1.2) * (1.0 - sh::rnd(SEED ^ 0x99, i, 53).powf(1.6));
            let mut m = if size > 0.06 { cobble(SEED ^ 0x99 ^ i.wrapping_mul(0x2c1b_3c6d), size) } else { chip(SEED ^ 0x99, i, size, true) };
            turn(&mut m, [0.0, 1.0, 0.0], sh::rnd(SEED ^ 0x99, i, 54) * sh::TAU);
            // Set in the leaning face at its height, about half of it proud.
            let lift = size * 0.12 - BATTER * (wall - y);
            geo::transform(&mut m, [1.0; 3], [x - out[0] * lift, y, z - out[2] * lift]);
            geo::merge(&mut bins[3], &m);
        }
        for (m, s) in bins.into_iter().zip(paints) {
            if !m.indices.is_empty() {
                parts.push(Part::surfaced(m, s));
            }
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::photoreal::*;

    fn tris(p: &[evani_procedural::Part]) -> u32 {
        p.iter().map(|x| x.mesh.triangles()).sum()
    }

    /// The scar is laid from its two parts as the tree links them: the loam
    /// as the base surface, the medium rocks scattered at the link's scale
    /// range, never on a slope over the link's band.
    #[test]
    fn stony_scar_lays_its_two_parts_as_the_tree_links_them() {
        let edges = crate::blocks_table::GRAPH.edges(super::MIX);
        assert!(edges.iter().any(|e| e.block == super::SOIL));
        assert!(edges.iter().any(|e| e.block == super::ROCKS));
        let lay = Lay::default();
        let ([lo, hi], max_slope) = link();
        let rocks = rocks(&lay);
        assert!(rocks.len() >= 15, "{} rocks", rocks.len());
        for r in &rocks {
            assert!(r.len >= ROCK_SIZE * lo - 1e-4 && r.len <= ROCK_SIZE * hi + 1e-4, "{r:?}");
            let n = normal(r.at[0], r.at[1], &lay);
            assert!(n[1] >= max_slope.to_radians().cos() - 1e-4, "{r:?}");
            assert_eq!(r.kind, KIND, "{r:?}");
        }
        // The bedrock rib holds a dozen or more of them as plates: on its
        // line, from the crest at the back right down the right side, all
        // dipping the same way (out of the rib), the biggest at the crest.
        let rib: Vec<_> = rocks.iter().filter(|r| r.crag).collect();
        assert!(rib.len() >= 10, "{}", rib.len());
        for r in &rib {
            let (u, v) = uv(r.at[0], r.at[1], &lay);
            assert!(rib_near(r.at[0], r.at[1], &lay).0 < 0.4 && u > 0.3 && v > 0.4, "{r:?}");
            assert!(r.dip > 0.2 && r.dip < 0.5 && (r.dir[0].hypot(r.dir[1]) - 1.0).abs() < 1e-3, "{r:?}");
        }
        assert!(rib.iter().any(|r| uv(r.at[0], r.at[1], &lay).0 > 0.85), "no plate at the crest");
        assert!(rib.iter().any(|r| uv(r.at[0], r.at[1], &lay).0 < 0.6), "the rib stops at the crest");
        // Cobbles of 10 to 24 cm lie along the margins, none on the track.
        let cobbles = cobbles(&lay, &rocks);
        assert!(cobbles.len() >= 30, "{}", cobbles.len());
        for c in &cobbles {
            assert!(c.len >= 0.1 && c.len <= 0.24 && track(c.at[0], c.at[1], &lay) <= 0.3, "{c:?}");
        }
    }

    /// The worn track down the middle stays bare: no rock on it, and the
    /// open slope holds only a few.
    #[test]
    fn stony_scar_keeps_its_worn_track_bare() {
        let lay = Lay::default();
        let rocks = rocks(&lay);
        for r in rocks.iter().filter(|r| !r.crag) {
            assert!(track(r.at[0], r.at[1], &lay) <= 0.35, "{r:?}");
        }
        let open = rocks
            .iter()
            .filter(|r| {
                let (u, v) = uv(r.at[0], r.at[1], &lay);
                !r.crag && u > 0.25 && (0.25..0.75).contains(&v)
            })
            .count();
        assert!(open <= 5, "{open} rocks on the open slope");
        // The gullies cut into the track on the steep part, not at the toe.
        let [hx, hz] = half(&lay);
        let mid = |u: f32| {
            let z = hz - 2.0 * hz * u;
            let row: Vec<f32> = (0..200).map(|i| top(-hx + 2.0 * hx * i as f32 / 199.0, z, &lay)).collect();
            let lo = row.iter().cloned().fold(f32::MAX, f32::min);
            let mean = row.iter().sum::<f32>() / row.len() as f32;
            mean - lo
        };
        assert!(mid(0.55) > 0.05, "{}", mid(0.55));
    }

    /// The bank: a toe about a hand high at the front, the back higher than
    /// the front, the back right highest; on the floor, inside its plan.
    #[test]
    fn stony_scar_is_a_steep_bank_on_the_floor() {
        let lay = Lay::default();
        let [hx, hz] = half(&lay);
        let front_l = top(-hx + 0.1, hz - 0.1, &lay);
        let front_r = top(hx - 0.1, hz - 0.1, &lay);
        let back_l = top(-hx + 0.1, -hz + 0.1, &lay);
        let back_r = top(hx - 0.1, -hz + 0.1, &lay);
        assert!(front_l > 0.12 && front_l < 0.35 && front_r > 0.12 && front_r < 0.35, "{front_l} {front_r}");
        assert!(back_r > 0.6, "{back_r}");
        assert!(back_l > front_l + 0.2 && back_l < back_r, "{back_l}");
        let parts = super::parts(None).unwrap_or_default();
        for p in &parts {
            assert!(p.surface.is_some());
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[1] > -0.3 && v[1] < 2.0, "{v:?}");
                assert!(v[0].abs() < hx + 0.35 && v[2].abs() < hz + 0.35, "{v:?}");
            }
        }
    }

    /// Under the object budget (100,000 triangles at the High tier), the same
    /// each time, and no other style laid.
    #[test]
    fn stony_scar_is_under_the_budget_and_repeatable() {
        let a = super::parts(None).unwrap_or_default();
        let b = super::parts(Some(super::PHOTOREAL)).unwrap_or_default();
        let t = tris(&a);
        println!("stony scar: {t} triangles in {} parts: {:?}", a.len(), a.iter().map(|p| p.mesh.triangles()).collect::<Vec<_>>());
        assert!(t > 40_000 && t < 99_000, "{t}");
        assert_eq!(t, tris(&b));
        assert_eq!(a.len(), b.len());
        assert!(super::parts(Some("WK08")).is_err());
    }
}
