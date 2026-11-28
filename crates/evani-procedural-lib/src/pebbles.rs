//! Pebbles (rocks-pebbles; the Asset Studio pebbles session, 2026-11-05,
//! best.png: a studio group of ten water-worn stones of mixed rock, from a
//! 5 cm pebble to a 28 cm cobble). Each stone is one welded mesh: a rounded,
//! slightly boxy form (a superellipsoid) cut by a few planes (the faces of
//! the block it wore down from: softened on river-worn stones, crisp breaks
//! on the angular ones, their meeting refined), an egg's taper and one
//! flatter side, gentle bumps from seeded noise, then real wear carved into
//! it: shallow rounded dents (smooth hollows a river leaves), a few fresh
//! chips (flat fracture facets, [`detail::spalls`]) and on the angular
//! cobble a ledge, one fracture face stepped down where a slab came off.
//! Each rock is one part in the stone recipe (rc_stone.wgsl: world space in
//! 3D, so it works in any game that lists the stone recipe): the water-worn
//! variant 11 (sandy 1-3 mm specks, a cloudy tone, stains, veins, a soft
//! relief) or, for the granites, the crystalline variant 9 (interlocking
//! crystals), each rock its own colours and shares.
//!
//! The first ten stones lie as the reference's group (scaled by `size`);
//! past them each is set down as near the middle as it fits without passing
//! into another, so a dozen read as a pile and two hundred as a scatter.

use evani_procedural::detail;
use evani_procedural::geo::{self, Mesh};
use evani_procedural::noise;
use evani_procedural::shapes as sh;
use evani_procedural::surface::{Surface, presets};

/// The library colour param's default: at it every rock keeps its own tone.
pub const COLOR: [f32; 3] = [0.36, 0.33, 0.3];

/// The water-worn paint's rock type (the stone recipe's extras bits 4-5,
/// rc_stone.wgsl variant 11; 0 sandstone, 1 gneiss, unused since the cobble
/// took the crystalline paint in round 7): slate, fine greywacke and basalt.
const SLATE: u8 = 2 << 4;
const FINE: u8 = 3 << 4;
/// The stone recipe's extras bit 6 (variant 11; column 71 round 1): veins
/// that run straight (the greywacke's one thin band).
const STRAIGHT: u8 = 1 << 6;
/// The stone recipe's extras bit 7 (variant 11; column 71 round 3): a
/// crinkled skin, each grain a raised cell of its own height with a darker
/// crease round it (best.png's stones; round 2's flecks read as beads in a
/// coating on smooth stone).
const CRINKLE: u8 = 1 << 7;

/// The big cobble's own faces (a normal and how far out it sits, in the unit
/// form's radii; x along the stone, y up, z to the reference camera; column
/// 71 round 1: seeded planes made it a tent with an overhanging low end).
/// Round 2, its outline measured against best.png's column by column: two
/// planes seen edge-on from the camera set it (a long 47 degree slope up from
/// the left end, then a crest rising gently to a peak right of the middle),
/// a third the slope down its right; a front left, a front and a right front
/// face are what the camera sees, and a back.
/// Round 3 (the review: a narrow ridge with its paint stretched along it,
/// not a worn rounded crown): edge-on, those two roof planes showed as a thin
/// grazing strip. They lean back from the camera now, and two bevels towards
/// it round the crown under the same outline; the front faces lean back more.
const COBBLE: [([f32; 3], f32); 9] = [([-0.74, 0.63, -0.25], 0.8), ([-0.48, 0.84, -0.25], 0.735), ([-0.7, 0.6, 0.38], 0.72), ([-0.45, 0.8, 0.4], 0.665), ([-0.55, 0.45, 0.7], 0.8), ([0.1, 0.45, 0.89], 0.8), ([0.75, 0.3, 0.58], 0.9), ([0.0, 0.3, -0.95], 0.86), ([0.8, 0.6, 0.0], 1.02)];
/// The slate's: a block of two top faces meeting at a ridge, a front, two
/// ends, a lower front bevel and a back.
const SLATE_FACES: [([f32; 3], f32); 7] = [([-0.45, 0.8, 0.35], 0.8), ([0.45, 0.85, 0.25], 0.82), ([-0.1, 0.25, 0.96], 0.86), ([0.92, 0.2, 0.35], 0.88), ([-0.9, 0.2, 0.4], 0.9), ([0.55, -0.15, 0.82], 0.9), ([0.1, 0.3, -0.95], 0.85)];

/// The brown cobble's: its upper left worn to a slanting shoulder (column 71
/// round 2: a boxy dome with two square shoulders). Round 3 (the review: too
/// regular a dome): a broad worn face on its upper left front and a right
/// shoulder.
const BROWN: [([f32; 3], f32); 3] = [([-0.53, 0.848, 0.0], 0.895), ([-0.3, 0.75, 0.6], 0.84), ([0.8, 0.2, 0.55], 0.97)];
/// The red stone's: a long worn slope on its right; round 3: a worn face on
/// its left front, so its crown sits off centre.
const RED: [([f32; 3], f32); 2] = [([0.6, 0.78, 0.15], 0.88), ([-0.45, 0.55, 0.7], 0.84)];

/// A rock type: its stone, how flat, angular and boxy it wears, how many
/// dents and chips it shows, and whether one fracture face steps down in a
/// ledge.
#[derive(Clone, Copy)]
struct Kind {
    surface: Surface,
    /// Height over the long side.
    flat: f32,
    /// Width over the long side.
    wide: f32,
    /// 0 water-worn round .. 1 angular (its block's faces barely softened).
    angular: f32,
    /// Superellipsoid exponent: 2 an ellipsoid, higher boxier.
    boxy: f32,
    dents: f32,
    chips: f32,
    ledge: bool,
    /// How much taller one end stands than the other (0 level; 0.3: the
    /// +x end 30% taller, the other 30% lower), a boulder's slope; the
    /// height measured up from its underside, so the low end slopes down to
    /// the floor (column 7 round 3: scaling about the middle lifted the low
    /// end off the floor; round 4: scaling the upper half alone left a slab
    /// jutting out at the low end).
    lean: f32,
    /// Its own fracture faces (a normal, how far out); empty: seeded ones.
    faces: &'static [([f32; 3], f32)],
    /// Faces added to the seeded ones (a worn shoulder on a round stone).
    more: &'static [([f32; 3], f32)],
}

/// A step in one fracture face: plane `plane` sits `depth` lower (in the
/// unit form's radii) where the direction passes `at` along `along`.
struct Ledge {
    plane: usize,
    along: [f32; 3],
    at: f32,
    depth: f32,
}

/// sRGB bytes into colour `k` of a block.
fn srgb(mut s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.block[4 + 3 * k..7 + 3 * k].copy_from_slice(&c);
    s
}

/// A water-worn stone (the stone recipe's variant 11): base `a`, dark specks
/// of `b`, pale specks, mottle and veins of `c`; `dark` and `pale` the
/// specks' shares (0-1), `speck` their scale (per m, 100-1000), `mottle` the
/// cloud towards `c`, `veins` their width (0: none) `per_m` apart, `pits`
/// the relief, `rough` the roughness; weathering stains and a broad tone
/// at a middle strength (number 8; round 7) and no foliation (number 9;
/// slate's).
#[allow(clippy::too_many_arguments)]
fn worn(a: [u8; 3], b: [u8; 3], c: [u8; 3], dark: f32, pale: f32, speck: f32, mottle: f32, veins: f32, per_m: f32, pits: f32, rough: f32) -> Surface {
    let s = presets::ROCK_GRANITE_GREY.variant(11).extras(0);
    srgb(srgb(srgb(s, 0, a), 1, b), 2, c)
        .number(0, rough)
        .number(1, veins)
        .number(2, (per_m - 1.0) / 49.0)
        .number(3, (speck - 100.0) / 900.0)
        .number(4, dark)
        .number(5, pale)
        .number(6, mottle)
        .number(7, pits)
        .number(8, 0.5)
        .number(9, 0.0)
}

/// A granite pebble (the stone recipe's crystalline variant 9, the granite
/// ball's: interlocking crystals of four minerals, the dark ones gathered in
/// clusters): base `a` (plagioclase towards `c`), dark minerals of `b`,
/// feldspar of `c`; `dark`, `buff` and `quartz` their shares (as the ball's
/// sliders), crystals `mm` across (1.25-5: number 8 shrinks the ball's
/// smallest), `rough` the polish; number 5 (0 on the ball) weathers it:
/// each crystal a low dome, the dark ones hollow, and buff crust stains
/// (column 7 round 7).
fn granite(a: [u8; 3], b: [u8; 3], c: [u8; 3], [dark, buff, quartz]: [f32; 3], mm: f32, rough: f32) -> Surface {
    let s = presets::ROCK_GRANITE_GREY.variant(9).extras(0);
    srgb(srgb(srgb(s, 0, a), 1, b), 2, c)
        .number(0, rough)
        .number(1, dark / 0.5)
        .number(2, 1.0)
        .number(3, 1.0)
        .number(4, buff / 0.8)
        .number(5, 0.6)
        .number(6, quartz / 0.6)
        .number(7, 0.6)
        .number(8, (5.0 / mm.clamp(1.25, 5.0) - 1.0) / 3.0)
}

/// The ten rock types, in the reference group's order (largest first).
fn kinds() -> [Kind; 10] {
    let k = |surface, flat, wide, angular, boxy, dents, chips, ledge| Kind { surface, flat, wide, angular, boxy, dents, chips, ledge, lean: 0.0, faces: &[], more: &[] };
    [
        // 0: grey granite gneiss, the big sub-angular cobble: a dense
        // grey grain, buff streaks along a faint foliation, rough; one
        // fracture face stepped.
        // Column 7 round 2: a long mass sloping up to the right (the
        // review: a tall squared block), its faces softer, no ledge (it
        // read as a deep bite), darker.
        // Column 7 round 3: gneiss (rock type 1): its grains lenses in the
        // foliation, cream exposures worn a little hollow, broken cream
        // seams; fewer pale flecks, more and coarser dark grains; darker;
        // more chips and dents.
        // Round 7 (the review: broad smooth dotted faces with pale cloudy
        // exposures; best.png's cobble is interwoven minerals, a weathered
        // crust and small fractures): the crystalline paint, as the
        // granites', grey, dense in dark minerals, foliated (number 9) so
        // they lie in streaks, its crust stained buff (number 5); a gentler
        // slope (its low end read as an abrupt slab).
        // Round 8 (the review: its grain too conspicuous, evenly chip-like;
        // a smooth bulging mass): fewer dark minerals and larger crystals,
        // a little cooler and darker, a fainter foliation (at .6 its side
        // read as stretched), less crust (at .85 a buff stain covered half
        // its face); crisper fracture planes, a gentler slope (angular .88
        // with 3 chips cut a flat shelf at its low end).
        // Round 9: quieter and cooler still, the foliation a little stronger.
        // Round 10: pale mineral strands along the foliation (number 9), a
        // steeper slope to a worn shoulder (the blunt low end read as cut).
        // Column 71 round 1 (best.png's cobble is a long rounded mass of
        // three broad soft faces, dense dark-grey fine grain, buff only on
        // ridges and old breaks, a rough crust): its own faces, softer
        // (angular .5), fewer chips; finer and darker crystals, more quartz
        // flecks and crust relief, a fainter foliation.
        // Less crust (at .7 its buff patches spread over the whole stone;
        // best.png's is grey with buff on ridges only).
        // A gentler slope and lower (lean .3 and flat .7 stood 2 cm over
        // best.png's outline at the top right).
        // Column 71 round 2 (the review: its light mineral areas lost; a
        // boxy upper shoulder, a flattened crest and a near-vertical right
        // end): more feldspar, larger crystals and a stronger weathered
        // relief; the form from its own profile (see COBBLE), softer edges.
        // Column 71 round 3 (the review: bead-like flecks in a coating, a
        // stretched pale crest, smooth inflated faces): the water-worn paint
        // with the crinkled skin in place of the crystalline one, a dense grey
        // grain, tan streaks along a foliation that climbs to the right (its
        // seed, in `group`); crisper faces and more chips.
        Kind { lean: 0.05, faces: &COBBLE, ..k(worn([110, 107, 101], [58, 58, 58], [186, 172, 150], 0.5, 0.3, 560.0, 0.4, 0.35, 10.0, 1.0, 0.86).number(8, 0.6).number(9, 0.6).extras(CRINKLE), 0.745, 0.62, 0.55, 2.3, 1.0, 1.5, false) },
        // 1: brown sandstone, a warm umber egg, finely crinkled.
        // Round 3: pale crusts and broken pale streaks (sandstone, rock
        // type 0); darker, as every worn stone here (the scene's tight
        // contact occlusion no longer darkens the whole group).
        // Round 7: rust stains and a broad tone (number 8). Round 8: its
        // weathering drawn out in streaks (number 9). Round 9: its fine
        // grain back (coarser grains lost it), fewer pale specks, lighter.
        // Round 10: fewer pale specks (at stain 1.0 and mottle .75 its rust
        // skin read as leopard spots).
        // Column 71 round 1 (one even olive-brown, finely crinkled): no
        // veins, the pale mottle nearly gone, the full relief; no
        // chips (their rims read as pale circular arcs).
        // Taller (its top lay 37 px under best.png's).
        // Column 71 round 2 (the review: an evenly distributed fine grain
        // where best.png has varied mineral flecks and a worn relief): the
        // grains near 3 mm, as best.png's crinkle (at 1 mm they and their
        // relief were two pixels across and read as even noise); a quarter
        // of them buff flecks (C a modest lighter tone: white read as salt,
        // and every grain a fleck as polka dots), an eighth dark pits; wavy
        // laminations (number 9) and more weathering.
        // Column 71 round 3 (the review: bead-like flecks): the crinkled skin,
        // 2 mm grains, its flecks a modest buff and umber (a third lighter and
        // darker than the base, not white and black), fainter laminations.
        Kind { lean: 0.0, faces: &BROWN, ..k(worn([99, 92, 83], [72, 64, 57], [132, 119, 102], 0.3, 0.4, 500.0, 0.4, 0.0, 8.0, 1.0, 0.86).number(8, 0.55).number(9, 0.3).extras(CRINKLE), 0.83, 0.74, 0.1, 2.2, 0.35, 0.0, false) },
        // 2: dark slate, foliated, thin wandering pale quartz veins;
        // sub-angular, its faces crisp.
        // Round 3: slate (rock type 2): veins that branch, taper and break,
        // a quieter fine grain, more chipped. Round 4: a denser, wider vein
        // network, more fracture facets (angular 0.7, chips 2.2) in place
        // of broad dents, a neutral grey.
        // Round 7: thinner veins (they read as bright cords on its face);
        // more and crisper fracture planes and chips (broad rounded folds).
        // Round 8: crisper still (angular .75; .8 went over the 40k
        // triangles at High).
        // Column 71 round 1 (a block of clear flat faces and crisp ridges,
        // mid-dark grey, many fine parallel white veins): its own faces,
        // boxier, one chip; lighter, the veins closer and whiter.
        // Column 71 round 2 (the review: thin continuous white strokes, the
        // stone 8 levels too light): darker; fewer and wider seams, so their
        // swelling, tapering and breaks show; a coarser grain and relief.
        // Column 71 round 3 (the review: clean, bright painted lines): thinner
        // seams 3 cm apart (they break into hairlines), hardly a pale fleck, a
        // faint crinkle; more chips.
        Kind { faces: &SLATE_FACES, ..k(worn([77, 77, 76], [46, 46, 46], [170, 168, 162], 0.4, 0.05, 700.0, 0.2, 0.15, 34.0, 0.5, 0.8).number(8, 0.45).number(9, 0.6).extras(SLATE | CRINKLE), 0.72, 0.74, 0.72, 2.8, 0.1, 1.4, false) },
        // 3: pale salt-and-pepper granite, round.
        // Round 3: larger crystals of more varied size, so the minerals
        // gather at a larger scale. Round 4: more variation inside each
        // crystal (number 7), and number 8 (the crystal size, 0 on the
        // granite ball) also gathers them into lighter and darker clusters
        // and softens the dark flakes' edges (rc_stone.wgsl).
        // Round 8: more crust (number 5) and stronger clusters (smaller
        // crystals); the small granite below its own mix.
        // Column 71 round 1: a rounder egg, finer grained, less crust.
        k(granite([118, 116, 109], [122, 118, 114], [164, 160, 148], [0.15, 0.25, 0.15], 2.6, 0.62).number(5, 0.55), 0.72, 0.76, 0.05, 2.1, 0.4, 0.0, false),
        // 4: red-brown sandstone, finely crinkled.
        // Column 71 round 1 (a smooth dome, a few small pale scuffs, no
        // clouds): rounder, no chips, the mottle and veins down.
        // Column 71 round 2: grains near 3 mm, grey-pink flecks and cloud over
        // a rust base (best.png's is two-toned), dark pits, the full relief.
        // Column 71 round 3 (the review: pinker and less rusty than
        // best.png's): a muted rust base, pale scuffs in place of the grey-pink
        // flecks, the crinkled skin.
        Kind { more: &RED, ..k(worn([112, 93, 81], [74, 56, 48], [158, 146, 136], 0.3, 0.2, 520.0, 0.35, 0.05, 9.0, 1.0, 0.85).number(8, 0.6).number(9, 0.3).extras(CRINKLE), 0.68, 0.74, 0.1, 2.15, 0.4, 0.0, false) },
        // 5: flat grey greywacke with one thin pale quartz band.
        // Round 3: greywacke (rock type 3): the band ragged, broken, with
        // pale grains beside it; warmer. (Rounds 1-2 set
        // numbers 10 and 11, which land on number 9: foliation 0.45.)
        // Round 7: its contrast in weathering (number 8), less in the
        // speck (the review: mid-scale too strong, the broad tone too weak).
        // Round 10: its band narrower (where the curved top runs along the
        // band's plane it spread into broad pale patches), less weathering.
        // Column 71 round 1 (one thin beaded band, a fine grain; ours had
        // broad white smears and a chip's circular arc): the band straight,
        // less mottle and weathering, no chips, a little darker.
        // Column 71 round 2: a coarser grain and more relief; the band a
        // little wider.
        // Column 71 round 3 (the review: the band too faint): a narrow, paler
        // band, few pale flecks beside it, the crinkled skin.
        k(worn([96, 94, 89], [58, 57, 54], [178, 175, 168], 0.3, 0.1, 600.0, 0.12, 0.06, 6.3, 1.0, 0.8).number(8, 0.5).number(9, 0.3).extras(FINE | STRAIGHT | CRINKLE), 0.6, 0.66, 0.0, 2.0, 0.25, 0.0, false),
        // 6: ochre sandstone.
        // Column 71 round 1: more orange, a strong relief, no veins, clouds
        // or chips.
        // Column 71 round 2 (the review: 100 against best.png's 116, too
        // saturated): lighter and greyer, grains near 2.5 mm, sand flecks,
        // laminations (a fibrous crinkle).
        // Column 71 round 3: the crinkled skin, quieter flecks.
        k(worn([118, 98, 81], [80, 62, 48], [168, 142, 108], 0.25, 0.45, 480.0, 0.3, 0.0, 9.0, 1.0, 0.85).number(8, 0.55).number(9, 0.3).extras(CRINKLE), 0.56, 0.72, 0.05, 2.1, 0.35, 0.0, false),
        // 7: small pink-grey granite.
        // Column 71 round 2: darker and less pink (139 against 129).
        k(granite([117, 114, 110], [120, 115, 110], [164, 158, 152], [0.18, 0.32, 0.2], 2.7, 0.62).number(5, 0.4), 0.6, 0.72, 0.2, 2.0, 0.2, 0.1, false),
        // 8: small dark green-grey, pale yellow flecks (round 3: crinkled).
        k(worn([113, 113, 107], [70, 70, 66], [160, 152, 124], 0.2, 0.3, 620.0, 0.2, 0.0, 1.0, 1.0, 0.75).extras(CRINKLE), 0.7, 0.74, 0.0, 2.2, 0.2, 0.0, false),
        // 9: small dark grey basalt, fine (round 3: crinkled).
        k(worn([77, 77, 73], [48, 48, 47], [118, 117, 110], 0.3, 0.3, 650.0, 0.2, 0.0, 1.0, 1.0, 0.7).extras(FINE | CRINKLE), 0.58, 0.72, 0.0, 2.2, 0.2, 0.0, false),
    ]
}

/// The reference group at a typical size of 7 cm: length (m), place x and
/// z (m; the camera looks from +z), heading (degrees). Column 7 round 7:
/// the grey greywacke and the small pink granite 0.8 and 1.2 cm further
/// back, their feet where best.png's are (they stood 7 and 5 px low).
/// Column 71 round 1: the ochre stone 1.1 cm to the left and the small pink
/// granite 1.8 cm to the right, under best.png's (22 and 38 px off).
const GROUP: [(f32, f32, f32, f32); 10] = [
    (0.335, -0.112, -0.15, 4.0),
    (0.21, 0.1, -0.105, 12.0),
    (0.172, 0.205, 0.0, -8.0),
    (0.135, -0.24, 0.0, 14.0),
    (0.172, -0.035, 0.03, -6.0),
    (0.141, -0.12, 0.127, 6.0),
    (0.104, 0.104, 0.078, -10.0),
    (0.084, 0.03, 0.118, 2.0),
    (0.055, -0.227, 0.074, 22.0),
    (0.061, 0.205, 0.09, -16.0),
];

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The block's form and each face's radius along unit direction `d` (the
/// ledge's face stepped down past its line), unsoftened: `f(r)` for each.
fn faces(d: [f32; 3], k: &Kind, planes: &[([f32; 3], f32)], ledge: Option<&Ledge>, mut f: impl FnMut(f32)) {
    let p = k.boxy;
    f((d[0].abs().powf(p) + d[1].abs().powf(p) + d[2].abs().powf(p)).powf(-1.0 / p));
    for (i, (n, off)) in planes.iter().enumerate() {
        let c = dot(*n, d);
        if c > 0.05 {
            let step = ledge.filter(|l| l.plane == i).map_or(0.0, |l| l.depth * smoothstep(-0.012, 0.012, dot(d, l.along) - l.at));
            f((off - step) / c);
        }
    }
}

/// How sharp the block's edges stay: water rounds them; angular stones keep
/// a crisp break (column 7 round 1: soft blobs).
fn softness(k: &Kind) -> f32 {
    0.018 + 0.3 * (1.0 - k.angular).powf(1.5)
}

/// The stone's radius along unit direction `d` (before its half extents).
fn shape(d: [f32; 3], k: &Kind, seed: u32, planes: &[([f32; 3], f32)], ledge: Option<&Ledge>) -> f32 {
    let soft = softness(k);
    let mut r = f32::MAX;
    faces(d, k, planes, ledge, |x| r = if r == f32::MAX { x } else { smin(r, x, soft) });
    let q = |s: f32| [d[0] * s, d[1] * s, d[2] * s];
    // A broad unevenness (less on angular stones: round 5, the slate's
    // broad regular ridges); fracture faces stay nearly flat, a worn
    // mid-scale and fine roughness on them (round 8: the mid-scale halved,
    // it read as folded ridges, the fine doubled; round 9: the broad
    // unevenness of the angular ones down a third).
    r * (1.0 + (0.085 - 0.06 * k.angular) * noise::fbm3(q(1.1), seed, 3) + (0.004 + 0.02 * k.angular) * noise::fbm3(q(3.2), seed ^ 0x9e37, 3) + 0.012 * k.angular * noise::fbm3(q(9.0), seed ^ 0x51ed, 2))
}

/// One stone `len` long (x), its rock `k`, seed `s`; on the ground, round
/// the origin. `wear` scales its dents, chips and ledge; `round` softens
/// every stone towards water-worn; `density` the tier's.
fn pebble(len: f32, k: &Kind, s: u32, wear: f32, round: f32, density: f32, sub: u32) -> Mesh {
    let h = |i: u32| sh::rnd(s, i, 77);
    let mut kk = *k;
    kk.angular = (k.angular * (1.0 - round)).clamp(0.0, 1.0);
    let half = [len * 0.5, len * 0.5 * k.flat * (0.94 + 0.12 * h(1)), len * 0.5 * k.wide * (0.94 + 0.12 * h(2))];
    let planes: Vec<([f32; 3], f32)> = if k.faces.is_empty() {
        (0..(3 + (kk.angular * 9.0) as u32))
            .map(|i| {
                let n = geo::normalize([h(10 + i) - 0.5, (h(20 + i) - 0.5) * 0.8, h(30 + i) - 0.5]);
                (n, 0.62 + 0.16 * h(40 + i) + 0.3 * (1.0 - kk.angular))
            })
            .chain(k.more.iter().map(|&(n, d)| (geo::normalize(n), d)))
            .collect()
    } else {
        k.faces.iter().map(|&(n, d)| (geo::normalize(n), d)).collect()
    };
    // A ledge: the face that looks most up and out steps down along a line
    // across it (a fresh break that took a slab off).
    let ledge = (k.ledge && wear > 0.0 && kk.angular > 0.5)
        .then(|| {
            let (i, n) = planes.iter().enumerate().max_by(|a, b| (a.1.0[1] + 0.6 * a.1.0[2]).total_cmp(&(b.1.0[1] + 0.6 * b.1.0[2])))?;
            let a = h(60) * sh::TAU;
            let t = [a.cos(), 0.3 * a.sin(), a.sin()];
            let c = dot(t, n.0);
            let along = geo::normalize([t[0] - c * n.0[0], t[1] - c * n.0[1], t[2] - c * n.0[2]]);
            Some(Ledge { plane: i, along, at: 0.1 * (h(61) - 0.5), depth: 0.07 * wear.min(1.5) })
        })
        .flatten();
    let mut m = sh::icosphere(sub);
    if kk.angular > 0.5 {
        // Crisp edges need small triangles: refine where two faces (or the
        // ledge's riser) meet, before the form is applied.
        let fine = if density < 0.6 { 0.04 } else { 0.02 };
        detail::refine_near(&mut m, fine, 3, |c, e| {
            let d = geo::normalize(c);
            let (mut a, mut b) = (f32::MAX, f32::MAX);
            faces(d, &kk, &planes, ledge.as_ref(), |x| {
                if x < a {
                    b = a;
                    a = x;
                } else if x < b {
                    b = x;
                }
            });
            b - a < 0.5 * e || ledge.as_ref().is_some_and(|l| (dot(d, l.along) - l.at).abs() < 0.012 + e && dot(d, planes[l.plane].0) > 0.3)
        });
    }
    // An egg's taper along its length and one side flatter, so no two read
    // as matching ovals.
    let taper = if k.faces.is_empty() { (h(5) - 0.5) * 0.44 * (1.0 - 0.5 * kk.angular) } else { 0.0 };
    let (flat_side, side) = (0.2 * h(6) * (1.0 - kk.angular), if h(7) < 0.5 { 1.0 } else { -1.0 });
    for v in &mut m.vertices {
        let d = geo::normalize([v[0], v[1], v[2]]);
        let r = shape(d, &kk, s, &planes, ledge.as_ref());
        let f = 1.0 + taper * d[0];
        let z = (d[2] * side).max(0.0);
        // The low end of a sloping stone drawn in as it lowers (round 9: a
        // low end at full length read as a protruding slab; round 10: drawn
        // in less, with a steeper slope, a worn sloping shoulder; column 71
        // round 1: at full length again, best.png's cobble reaches further
        // left and its own faces round that end).
        *v = [d[0] * r * half[0], (d[1] * r * f + 1.0) * half[1] * (1.0 + k.lean * d[0]) - half[1], d[2] * r * half[2] * f * (1.0 - flat_side * z * z), 0.0, 1.0, 0.0];
    }
    // A flatter underside, as it settles: the lowest part of the stone eased
    // up smoothly (column 71 round 3: squashed from a line, the kink drew a
    // hard-edged dark band round every stone's foot; the height is the same).
    let (lo, _) = geo::bounds(&m);
    for v in &mut m.vertices {
        let top = lo[1] * 0.6;
        if v[1] < top {
            let t = (top - v[1]) / (top - lo[1]);
            v[1] = top - (top - lo[1]) * (t - 0.206 * t * t);
        }
    }
    geo::smooth_normals(&mut m);
    let mut moved = vec![false; m.vertices.len()];
    let pick = |m: &Mesh, i: u32, up: f32| -> [f32; 3] {
        // A point on the upper, visible surface (above `up` of its height).
        let (lo, hi) = geo::bounds(m);
        let n = m.vertices.len();
        for t in 0..24 {
            let j = ((sh::rnd(s, i * 31 + t, 91) * n as f32) as usize).min(n - 1);
            let v = m.vertices[j];
            if v[1] > lo[1] + (hi[1] - lo[1]) * up {
                return [v[0], v[1], v[2]];
            }
        }
        let v = m.vertices[0];
        [v[0], v[1], v[2]]
    };
    // Dents: smooth, shallow hollows (a river's knocks, worn round again).
    let nd = (k.dents * wear * (2.0 + 4.0 * h(3))).round() as u32;
    if nd > 0 {
        let dents: Vec<([f32; 3], f32, f32)> = (0..nd)
            .map(|i| {
                let r = len * (0.06 + 0.1 * sh::rnd(s, i, 61));
                (pick(&m, 100 + i, 0.25), r, r * (0.05 + 0.08 * sh::rnd(s, i, 62)))
            })
            .collect();
        // Dents are smooth hollows: triangles 4.5% of the stone across hold
        // them (column 7 round 5: the triangle budget for more chips).
        let fine = (len * 0.045 / density.clamp(0.25, 2.0)).max(0.0012);
        detail::refine_near(&mut m, fine, 6, |c, e| {
            dents.iter().any(|(at, r, _)| {
                let q = [c[0] - at[0], c[1] - at[1], c[2] - at[2]];
                (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() < r * 1.2 + 0.5 * e
            })
        });
        moved.resize(m.vertices.len(), false);
        for (i, v) in m.vertices.iter_mut().enumerate() {
            for (at, r, depth) in &dents {
                let q = [v[0] - at[0], v[1] - at[1], v[2] - at[2]];
                let t = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() / r;
                if t < 1.0 {
                    let f = (1.0 - t * t).powi(2) * depth;
                    v[0] -= v[3] * f;
                    v[1] -= v[4] * f;
                    v[2] -= v[5] * f;
                    moved[i] = true;
                }
            }
        }
    }
    // Chips: a few fresh breaks, flat fracture facets on the upper ridges.
    let nc = (k.chips * wear * (1.0 + 3.0 * h(4))).floor() as u32;
    if nc > 0 {
        let chips: Vec<detail::Chip> = (0..nc)
            .map(|i| {
                let r = len * (0.06 + 0.08 * sh::rnd(s, i, 71));
                detail::Chip { at: pick(&m, 200 + i, 0.4), radius: r, depth: r * (0.2 + 0.15 * sh::rnd(s, i, 72)), fine: (r * 0.35 / density.clamp(0.25, 2.0)).max(0.0015), seed: s ^ i.wrapping_mul(0x2545_f491) }
            })
            .collect();
        let mv = detail::spalls(&mut m, &chips);
        detail::merge_flags(&mut moved, &mv);
    }
    if moved.iter().any(|x| *x) {
        detail::smooth_normals_where(&mut m, &moved);
    }
    sh::to_ground(&mut m);
    m
}

/// One stone of the group: length, rock type, and a fixed place and yaw if the reference has one.
type Stone = (f32, usize, Option<([f32; 2], f32)>);

/// The group: `count` stones of typical size `size` (m) packed round the
/// origin within about `spread` (m), each rock type one surfaced part.
#[allow(clippy::too_many_arguments)]
pub fn group(count: u32, spread: f32, size: f32, colour: [f32; 3], mix: f32, wear: f32, round: f32, seed: u32, density: f32) -> Vec<evani_procedural::Part> {
    let ks = kinds();
    let n = count.max(1);
    let scale = size / 0.07;
    // The reference's ten, then a seeded spread round the typical size.
    let stones: Vec<Stone> = (0..n)
        .map(|i| {
            let (len, kind, at) = match GROUP.get(i as usize) {
                Some(&(l, x, z, yaw)) => (l * scale, i as usize, Some(([x * scale, z * scale], yaw.to_radians()))),
                None => (size * sh::range(seed, i, 9, 0.6, 1.6), (sh::rnd(seed, i, 8) * 10.0) as usize % 10, None),
            };
            let kind = if sh::rnd(seed, i, 7) < mix { kind } else { 5 };
            (len, kind, at)
        })
        .collect();
    // Mesh detail by size, inside the triangle budget (40k at High; the
    // carved wear adds its refinement on top of these).
    let level = |l: f32, kind: usize| -> u32 {
        // The larger worn stones need the finest form (column 71 round 1:
        // at the coarser one their domes showed flat polygons and their
        // outlines corners); the angular stones' creases are refined where
        // they are.
        let base = if l > 0.14 * scale && ks[kind].angular <= 0.5 { 4 } else { 3 };
        if density < 0.6 { base - 1 } else { base }
    };
    let mut subs: Vec<u32> = stones.iter().map(|(l, k, _)| level(*l, *k)).collect();
    let tris = |subs: &[u32]| subs.iter().map(|s| 20usize << (2 * s)).sum::<usize>();
    let cap = if density < 0.6 { 10_000 } else { 30_000 };
    // Over the cap, the smallest of the finest stones loses a level first.
    while tris(&subs) > cap {
        let Some(j) = (0..subs.len()).max_by_key(|&j| subs[j]) else { break };
        if subs[j] <= 1 {
            break;
        }
        subs[j] -= 1;
    }
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    let mut parts: Vec<Mesh> = vec![Mesh::default(); ks.len()];
    for (i, ((len, kind, at), sub)) in stones.iter().zip(subs).enumerate() {
        let i = i as u32;
        let s = seed.wrapping_mul(0x9e37_79b9) ^ i.wrapping_mul(0x85eb_ca6b);
        let m = pebble(*len, &ks[*kind], s, wear, round, density, sub);
        let (lo, hi) = geo::bounds(&m);
        let foot = 0.5 * (hi[0] - lo[0]).max(hi[2] - lo[2]);
        let (p, yaw) = match at {
            Some((p, yaw)) => (*p, *yaw),
            None => {
                // As near the middle as it fits (a little nestling allowed).
                let mut best = ([0.0f32, 0.0], f32::MAX);
                for t in 0..64u32 {
                    let a = sh::rnd(seed, i * 64 + t, 11) * sh::TAU;
                    let r = spread * sh::rnd(seed, i * 64 + t, 12).sqrt();
                    let p = [a.cos() * r, a.sin() * r];
                    let over: f32 = placed.iter().map(|(q, f)| ((foot + f) * 0.8 - ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()).max(0.0)).sum();
                    let cost = over * 40.0 + r;
                    if cost < best.1 {
                        best = (p, cost);
                    }
                }
                (best.0, sh::rnd(seed, i, 13) * sh::TAU)
            }
        };
        placed.push((p, foot));
        geo::merge(&mut parts[*kind], &sh::place(&m, 1.0, yaw, 0.0, [p[0], 0.0, p[1]]));
    }
    let tint = (0..3).any(|c| (colour[c] - COLOR[c]).abs() > 1e-3);
    parts
        .into_iter()
        .zip(ks.iter())
        .enumerate()
        .filter(|(_, (m, _))| !m.indices.is_empty())
        .map(|(i, (m, k))| {
            // Each rock its own pattern (and vein direction).
            let mut sf = k.surface.seed(seed.wrapping_add(i as u32 * 0x2f6b));
            if i == 5 {
                // The greywacke's quartz band crosses its face diagonally,
                // as best.png's (column 7 round 2: a seeded direction ran it
                // nearly upright at the stone's edge): the shader seed sets
                // the band's plane (rc_stone.wgsl, variant 11). Round 3: 109,
                // found by evaluating the band's plane and its warp over the
                // stone's visible face from the reference camera, runs it
                // from the lower left up across the middle (seed 11 ran it
                // steeply down the right).
                // Column 71 round 2 (the review: too steep and straight):
                // 146 turns the band's plane to best.png's gentler diagonal.
                sf.block[23] = 146;
            }
            if i == 0 {
                // The cobble's foliation climbs to the right across its face, as
                // best.png's tan streaks (column 71 round 3).
                sf.block[23] = 2;
            }
            if i == 2 {
                // The slate's seams climb to the right, as best.png's
                // (column 71 round 2).
                sf.block[23] = 148;
            }
            if tint {
                let a = sf.colour(0);
                sf = sf.tint([a[0] * colour[0] / COLOR[0], a[1] * colour[1] / COLOR[1], a[2] * colour[2] / COLOR[2]]);
            }
            evani_procedural::Part::surfaced(m, sf)
        })
        .collect()
}
