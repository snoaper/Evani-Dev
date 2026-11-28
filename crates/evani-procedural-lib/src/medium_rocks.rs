//! Medium rocks (rocks-medium-rocks; the Asset Studio medium rocks session,
//! column 23, 2026-11-07: a studio group of five hand-sized to knee-high
//! rocks of different stone, each broken from bedrock rather than worn by a
//! river). Each rock is one welded mesh: a slightly boxy form (a
//! superellipsoid) cut by many fracture planes whose meeting is kept crisp
//! (refined where two faces meet), then further breaks at three sizes, each
//! a plane cutting a set depth off a corner or an edge (round 4), a flat
//! bed underneath, faces that are never quite flat (a broad wave and a fine
//! roughness), plates stepped off its broadest faces along ragged lines,
//! and layered rock (the schist, the sandstone) stepped back layer by layer
//! along its bedding.
//!
//! Each rock type is one part in the stone recipe (rc_stone.wgsl: world
//! space, so it draws the same in any game that lists `stone`): granite in
//! the crystalline variant 9 (white plagioclase, salmon feldspar, smoky
//! quartz and black mica), the others in variant 11 (grain, cloud, stains,
//! foliation streaks, veins), whose vein and foliation direction is the
//! shader seed's: the seed is chosen so the schist's streaks run along its
//! length and the sandstone's pale band crosses its top (see [`vein_seed`]).
//!
//! The first five lie as the reference's group (scaled by `size`); past
//! them each further rock is set down as near the middle as it fits.
//! Written fresh; the form and the carving reuse the pebbles' method
//! (crate::pebbles, column 7), adapted to angular broken rock.

use evani_procedural::detail;
use evani_procedural::geo::{self, Mesh};
use evani_procedural::noise;
use evani_procedural::shapes as sh;
use evani_procedural::surface::{Surface, presets};

/// The library colour param's default: at it every rock keeps its own tone.
pub const COLOR: [f32; 3] = [0.3, 0.29, 0.27];

/// A rock type: its stone, its proportions and how it breaks.
#[derive(Clone, Copy)]
struct Kind {
    surface: Surface,
    /// Height and width over the length.
    flat: f32,
    wide: f32,
    /// Fracture planes cut into the form, and how far in they sit (unit
    /// radii: 0.55 deep cuts .. 0.9 shaving the corners).
    planes: u32,
    cut: f32,
    /// Edge rounding (unit radii): 0.02 a fresh break .. 0.15 weathered.
    soft: f32,
    /// Superellipsoid exponent: 2 an ellipsoid, higher boxier.
    boxy: f32,
    /// A broad wave over the faces and a finer roughness (unit radii).
    wave: f32,
    rough: f32,
    /// A flat top (a bedding or cleavage face) this far up (0: none),
    /// sloping up towards +x by `slope`.
    top: f32,
    slope: f32,
    /// Bedding layers up its height (0: massive rock) and how far each
    /// steps back or out (unit radii).
    layers: f32,
    step: f32,
    /// Flakes: fracture faces stepped down across a ragged line (a thin
    /// plate broken off), this many on the faces the camera sees.
    ledges: u32,
    /// How much taller one end's top stands than the other's (0 level; 0.3:
    /// the +x end's top 30% higher, the other's 30% lower), a wedge; the bed
    /// stays level (round 4: a leaning bed stood each rock on one corner).
    lean: f32,
    /// How much narrower the top is than the foot (0 none; 0.3 a peaked
    /// lump).
    taper: f32,
    /// Breaks (round 4, in place of round 3's flake scars, hollows and
    /// chips): this many further fracture planes, each knocking a corner or
    /// an edge off the rock to a set depth, in three sizes down from `chop`
    /// (unit radii), so its faces meet at many unequal crisp planes.
    chops: u32,
    chop: f32,
    /// Broken relief (round 6, see [`Steps`]; 0 none): step lines some
    /// `facet` times 4 apart (2 on layered rock, smaller ones in patches),
    /// each plate between two lines up to 3 `facet_step` under the face
    /// and dipping by `facet_tilt`, the lines `grain` times closer along
    /// each axis (bedding, foliation).
    facet: f32,
    facet_tilt: f32,
    facet_step: f32,
    grain: [f32; 3],
    /// How far from a big break (direction space) the broken relief takes
    /// to come in (0.08; round 7: the quartz 0.2, as its plates stood 3 cm
    /// proud and each step line met its crest as a triangular tooth).
    clear: f32,
    /// The direction the stone's veins and foliation streaks cross, in the
    /// rock's own frame (zero: any).
    vein: [f32; 3],
}

/// sRGB bytes into colour `k` of a block.
fn srgb(mut s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.block[4 + 3 * k..7 + 3 * k].copy_from_slice(&c);
    s
}

/// Granite in the recipe's crystalline variant 9 (the granite ball's):
/// plagioclase `a`, dark mica and hornblende `b`, feldspar `c`; `dark`,
/// `buff` and `quartz` their shares, crystals `mm` across (1.25-5), `rough`
/// the polish.
fn granite(
    a: [u8; 3],
    b: [u8; 3],
    c: [u8; 3],
    [dark, buff, quartz]: [f32; 3],
    mm: f32,
    rough: f32,
) -> Surface {
    let s = presets::ROCK_GRANITE_GREY.variant(9).extras(0);
    // Number 3 the crystal field's scale (1-200 per m): 160, crystals 5 to
    // 12 mm, about a sixtieth of the big rock as in the reference; number 2
    // their size spread at its widest, number 7 a calmer inside.
    srgb(srgb(srgb(s, 0, a), 1, b), 2, c)
        .number(0, rough)
        .number(1, dark / 0.5)
        .number(2, 1.0)
        .number(3, 0.8)
        .number(4, buff / 0.8)
        .number(5, 0.0)
        .number(6, quartz / 0.6)
        .number(7, 0.3)
        .number(8, (5.0 / mm.clamp(1.25, 5.0) - 1.0) / 3.0)
}

/// A stone in the recipe's broken variant 12 (the medium rocks' own: the
/// water-worn stone without its weathered patches, with pale ribbons along
/// its foliation and a fissure network): base `a`, dark grains of `b`, pale
/// grains, cloud, ribbons, seams and fissure stains of `c`; `dark` and
/// `pale` the grains' shares, `grain` their scale (per m, 100-1000),
/// `mottle` the cloud; `seam` the planar seams' width (0: none) `per_m`
/// apart (also the fissure cells per m); `fissures` the iron-stained
/// fissure network's strength (number 8, also a tone variation; 0: none);
/// `foliation` (0-1) the streaks and pale ribbons; `pits` the relief,
/// `rough`.
#[allow(clippy::too_many_arguments)]
fn broken(
    a: [u8; 3],
    b: [u8; 3],
    c: [u8; 3],
    [dark, pale]: [f32; 2],
    grain: f32,
    mottle: f32,
    [seam, per_m]: [f32; 2],
    fissures: f32,
    foliation: f32,
    pits: f32,
    rough: f32,
) -> Surface {
    let s = presets::ROCK_GRANITE_GREY.variant(12).extras(0);
    srgb(srgb(srgb(s, 0, a), 1, b), 2, c)
        .number(0, rough)
        .number(1, seam)
        .number(2, (per_m - 1.0) / 49.0)
        .number(3, (grain - 100.0) / 900.0)
        .number(4, dark)
        .number(5, pale)
        .number(6, mottle)
        .number(7, pits)
        .number(8, fissures)
        .number(9, foliation)
}

/// The five rock types, in the reference group's order.
fn kinds() -> [Kind; 5] {
    let base = Kind {
        surface: presets::ROCK_GRANITE_GREY,
        flat: 0.7,
        wide: 0.75,
        planes: 9,
        cut: 0.7,
        soft: 0.05,
        boxy: 2.6,
        wave: 0.05,
        rough: 0.02,
        top: 0.0,
        slope: 0.0,
        layers: 0.0,
        step: 0.0,
        ledges: 0,
        lean: 0.0,
        taper: 0.0,
        chops: 16,
        chop: 0.16,
        facet: 0.0,
        facet_tilt: 0.3,
        facet_step: 0.02,
        grain: [1.0; 3],
        clear: 0.08,
        vein: [0.0; 3],
    };
    [
        // 0: grey granite, the big blocky rock at the back with a broken
        // crest: interlocking crystals of white plagioclase, peach
        // feldspar, grey quartz and a few clustered black mica grains; its
        // faces stepped where plates came off.
        Kind {
            // (Variant 9 mixes its white plagioclase halfway to colour C and
            // its K-feldspar a third, warmed: so C is the near-white and A
            // the peach.)
            // Round 4 (review: "too pink overall ... black cutout-like
            // grains"; measured R-B 34 against the reference's 24): less
            // and paler feldspar among more grey quartz and white, the dark
            // minerals a softer charcoal. Round 5 (review: "uniformly tiled
            // crystals and isolated dark cutout grains"): more grey quartz
            // and white, the feldspar rarer, the dark minerals softer still;
            // the relief's small facets break its faces (granular fracture).
            // Evani.commons column 90 round 1 (measured R-B 28, G-B 9 against
            // the reference's 24 and 11: pinker): the feldspar a little more
            // peach, the dark minerals darker and a fifth more of them.
            surface: granite(
                [152, 128, 110],
                [100, 98, 95],
                [178, 176, 170],
                [0.2, 0.24, 0.55],
                5.0,
                0.7,
            )
            .number(3, 0.45)
            .number(7, 0.55),
            flat: 0.86,
            wide: 0.8,
            planes: 14,
            cut: 0.6,
            soft: 0.03,
            boxy: 3.0,
            wave: 0.03,
            rough: 0.008,
            ledges: 2,
            lean: 0.22,
            chops: 26,
            chop: 0.2,
            facet: 0.16,
            facet_tilt: 0.3,
            facet_step: 0.018,
            ..base
        },
        // 1: milky vein quartz: a broad fractured chunk, glossy, cloudy grey
        // where it is clearest, a branching network of iron-stained
        // fissures; many crystalline break faces.
        Kind {
            // Round 4 (review: "cloudy wax ... beige edge bands"; measured
            // neutral grey 158/153/148 against the reference's warm
            // 162/141/119, half its contrast): a milky base, the cloud
            // calmer, the fissure cells 11 cm (were 25: their iron stain,
            // a third of a cell wide, drew broad bands) so the rust follows
            // thin cracks, more relief; boxier (so the breaks facet it),
            // taller and peaked, as the reference's. Round 5 (review: "sparse
            // tan polygon-like patches and a conspicuous straight dark
            // fissure"; crown y 330 against 270): large tilted crystal
            // facets over every face, fainter fissure stains, no flakes (the
            // straight fissure was one), taller. Round 7 (review: "faceted
            // plaster ... fine residual 0.61 against 6.97", luminance SD 12
            // against 26, R-B 25 against 53): its grains were 1 mm and none
            // coloured, so the footprint fade wiped every fine detail at the
            // camera's distance; now 3.5 mm sugary crystals, half of them
            // translucent grey gathering in patches, each tilted its own way
            // (the relief), a milky grey and warm cloud, and the iron-stained
            // fissure network stronger, rustier and in larger cells. Its
            // capture (fine 7.7, but luminance SD 19 against 22-30, and a
            // granite's salt and pepper): a warm milky base, the grains a
            // neutral smoky grey and fewer, the warm cloud calmer; the
            // shader's own quartz crystals, smoky patches and iron cracks
            // soaking unevenly into the stone (rc_stone variant 12) carry
            // the rest. Round 7d (7c: luminance SD 21.3, a blue-grey
            // granite speckle left): fewer grains, a warmer grey, and the
            // shader's smoky patches larger and darker, each crystal's tone
            // further apart. Round 8 (review: "dense grey speckles and tidy
            // orange plate outlines"): no grey grains (the shader's milky and
            // smoky fracture patches and broken iron veins replace its cell
            // network); the smoky grey neutral (a bluer one drew lavender
            // patches), the milky warmer (8d measured R-B 19 against 52).
            // Evani.commons column 90 round 1 (R-B 20 against the
            // reference's 46): a warmer milky base and an ochre stain, the
            // fissures at full strength, the stain soaking out twice as far
            // and the crystal chips' tones closer together (rc_stone).
            surface: broken(
                [184, 148, 98],
                [124, 122, 121],
                [172, 116, 58],
                [0.0, 0.0],
                285.0,
                0.35,
                [0.0, 7.0],
                1.0,
                0.0,
                0.7,
                0.3,
            ),
            flat: 0.84,
            wide: 0.88,
            planes: 8,
            cut: 0.6,
            soft: 0.025,
            boxy: 2.8,
            wave: 0.025,
            rough: 0.005,
            ledges: 0,
            // Round 10 A (review: "evenly packed grey facets on a smooth
            // wedge"; fixed when 3+ fracture faces each span 10% of its
            // width): fewer, deeper fracture planes (8 at 0.6, were 12 at
            // 0.66), so a few broad faces meet at crisp ridges, a rounder
            // lump (taper 0.2), and the breaks smaller and fewer (14 at 0.14,
            // were 30 at 0.2): chips knocked off the ridges, not new faces.
            taper: 0.2,
            chops: 14,
            chop: 0.14,
            facet: 0.3,
            facet_tilt: 0.32,
            // Round 7: shallower plates kept further off the big breaks (one
            // pale triangular notch was left under the crest at 0.02 / 0.2).
            facet_step: 0.016,
            clear: 0.28,
            vein: [0.6, 0.2, 0.75],
            ..base
        },
        // 2: dark basalt: a fine black-grey block, crisp fracture faces and
        // chipped ridges, a flat top, warm flecks and small pits.
        Kind {
            // Round 4 (review: "a broad smooth top and sparse isolated dark
            // dents"; measured half the reference's contrast): the top
            // stepped by ragged flakes and its edges knocked off at three
            // sizes, more pale mineral flecks, more relief; taller. Round 5
            // (review: "a broad smooth dark top, a large uniformly peppered
            // front"): small fracture facets over every face, warm
            // weathered patches (the cloud towards C), taller still.
            // Evani.commons column 90 round 1 (a brown haze over its top;
            // fine detail 4.4 against the reference's 8.4): the cloud and
            // flecks a neutral pale grey, the grains 2.6 mm (were 1.5, below
            // a pixel at the studio distance) with more pale flecks.
            surface: broken(
                [76, 74, 72],
                [40, 39, 38],
                [136, 134, 130],
                [0.32, 0.17],
                380.0,
                0.12,
                [0.0, 1.0],
                0.0,
                0.0,
                1.0,
                0.7,
            ),
            flat: 0.8,
            wide: 0.68,
            planes: 11,
            cut: 0.7,
            soft: 0.02,
            boxy: 3.2,
            wave: 0.025,
            rough: 0.01,
            top: 1.0,
            slope: -0.08,
            ledges: 3,
            chops: 26,
            chop: 0.16,
            facet: 0.13,
            facet_tilt: 0.25,
            facet_step: 0.014,
            ..base
        },
        // 3: red sandstone: a thick wedge of rusty brown, dense fine grain
        // and a soft mottle, its bedding stepped along its sides, flakes off
        // its top and one pale mineral seam across it.
        Kind {
            // Round 4 (review: "too uniform and orange, with excessive
            // bright pinpricks"; measured R 149 against 138, half the
            // reference's contrast): no pale grains, a browner red, fine
            // laminations along its bedding, more relief; the pale seam left
            // out (its wander drew a worm-like squiggle across the top).
            // Round 5 (review: removing it "removed the reference's
            // important pale mineral vein"; "too blocky and tall", width
            // over height 1.34 against 1.49): the seam back, facets long
            // along the bedding and short across it (bedding splits),
            // lower. Evani.commons column 90 round 1 (glossy pale ribbons and
            // a worm-like seam; fine detail 4.5 against 9.7): a coarse 2.8 mm
            // sand of dark grains, no pale grains or seam, the bedding as
            // banded streaks along its length (the foliation direction tilted
            // so its planes dip along the rock), matte; no flake on its top
            // (its line drew saw-teeth).
            surface: broken(
                [138, 94, 70],
                [92, 54, 40],
                [196, 160, 130],
                [0.42, 0.0],
                360.0,
                0.16,
                [0.0, 2.2],
                0.0,
                0.45,
                1.0,
                0.93,
            ),
            flat: 0.52,
            wide: 0.7,
            planes: 10,
            cut: 0.7,
            soft: 0.025,
            boxy: 3.0,
            wave: 0.025,
            rough: 0.008,
            top: 0.8,
            slope: 0.12,
            layers: 5.0,
            step: 0.04,
            ledges: 0,
            lean: -0.25,
            chops: 16,
            chop: 0.14,
            facet: 0.24,
            facet_tilt: 0.2,
            facet_step: 0.018,
            grain: [0.8, 2.4, 0.8],
            vein: [0.0, 0.45, 0.9],
            ..base
        },
        // 4: green schist: a long splintered slab, grey-green with pale
        // mineral lenses along its foliation, stepped plates on its top and
        // down its sides.
        Kind {
            // Round 4 (review: "ribbons too regular, continuous and
            // parallel"; measured darker and greener than the reference's
            // olive grey 112/111/100): an olive grey, the foliation under a
            // third as strong (shorter, broken lenses rather than stripes),
            // duller ribbons. Round 5 (review: "the irregular white mineral
            // ribbons are now largely missing"): the foliation between the
            // two (0.5), splintered facets long along the slab and short
            // across its foliation. Evani.commons column 90 round 1 (smooth
            // marbled bands; fine detail 4.4 against 12.6): 2.5 mm dark and
            // pale flecks, a calmer cloud, the foliation streaks stronger and
            // tilted to run along the slab's length on its top and front.
            surface: broken(
                [104, 105, 93],
                [50, 54, 44],
                [164, 166, 156],
                [0.42, 0.26],
                400.0,
                0.18,
                [0.0, 1.0],
                0.0,
                0.6,
                0.9,
                0.86,
            ),
            flat: 0.5,
            wide: 0.6,
            planes: 9,
            cut: 0.75,
            soft: 0.02,
            boxy: 3.2,
            wave: 0.03,
            rough: 0.008,
            top: 0.78,
            slope: 0.18,
            layers: 8.0,
            step: 0.03,
            ledges: 2,
            lean: 0.25,
            chops: 18,
            chop: 0.13,
            facet: 0.18,
            facet_tilt: 0.24,
            facet_step: 0.018,
            grain: [0.6, 2.6, 1.2],
            vein: [0.0, 0.45, 0.9],
            ..base
        },
    ]
}

/// The reference group at a typical size of 0.4 m: length (m), place x and
/// z (m; the camera looks from +z), heading (degrees; positive turns the
/// rock's +x end away from the camera).
/// Round 3 (review: the rear granite undersized, the quartz narrow): the
/// granite and quartz longer, the others a little. Round 4 (review: the
/// quartz's crown about 110 px and the basalt's 55 px lower than the
/// reference's): the quartz further back and taller, the basalt a little
/// further back. Round 5 (crowns still 60 and 40 px low): the quartz back
/// a little more (and taller, in its kind).
const GROUP: [(f32, f32, f32, f32); 5] = [
    (0.8, -0.42, -0.38, 25.0),
    (0.62, 0.06, -0.17, -10.0),
    (0.68, 0.52, -0.47, -20.0),
    (0.65, -0.38, 0.34, -20.0),
    (0.71, 0.46, 0.32, 28.0),
];

/// Each of the reference group's rocks on the floor at typical length
/// `size`: its middle (x, z), half length and half width (m) and heading
/// (radians), for a scene's contact shadows.
pub fn footprints(size: f32) -> Vec<([f32; 2], f32, f32, f32)> {
    let scale = size / 0.4;
    GROUP
        .iter()
        .zip(kinds().iter())
        .map(|(&(l, x, z, yaw), k)| {
            let len = l * scale;
            ([x * scale, z * scale], len * 0.5, len * 0.5 * k.wide, yaw.to_radians())
        })
        .collect()
}

/// A flake: fracture face `plane` stepped `depth` lower (unit radii) past
/// a ragged line where the direction crosses `at` along `along` (a thin
/// plate broken off it).
struct Ledge {
    plane: usize,
    along: [f32; 3],
    at: f32,
    depth: f32,
    seed: u32,
}

impl Ledge {
    /// How far past its line direction `d` lies (unit sphere): the line
    /// wanders a centimetre or so either way over 5 to 10 cm (round 4: a
    /// straight riser read as cut, not broken; a finer wander zigzagged
    /// across the mesh as saw-teeth).
    fn past(&self, d: [f32; 3]) -> f32 {
        let q = [d[0] * 5.0, d[1] * 5.0, d[2] * 5.0];
        dot(d, self.along) - self.at + 0.03 * noise::fbm3(q, self.seed, 2)
    }
}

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

/// The stone shader's PCG hash (core.wgsl `rc_pcg`).
fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

/// The variant 11 vein direction for shader seed `seed` (rc_stone.wgsl
/// `rc_stone_ww`: kept off the vertical).
fn vein_dir(seed: u32) -> [f32; 3] {
    let h = pcg(seed + 97);
    let f = |x: u32| (x & 255) as f32 / 127.5 - 0.99;
    geo::normalize([f(h), f(h >> 8) * 0.45, f(h >> 16)])
}

/// The shader seed (0-255) whose vein direction is nearest `want` (world
/// space), so the paint's veins and streaks line up with the rock's form.
fn vein_seed(want: [f32; 3]) -> u8 {
    let want = geo::normalize(want);
    (0u32..256)
        .max_by(|a, b| {
            dot(vein_dir(*a), want)
                .abs()
                .total_cmp(&dot(vein_dir(*b), want).abs())
        })
        .unwrap_or(0) as u8
}

/// `n` directions spread evenly over the unit sphere (a Fibonacci spiral).
fn spread(n: u32) -> Vec<[f32; 3]> {
    (0..n)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let a = i as f32 * 2.399_963;
            [r * a.cos(), y, r * a.sin()]
        })
        .collect()
}

/// A rock's fracture planes (unit normal, distance) and their flakes.
struct Cuts {
    planes: Vec<([f32; 3], f32)>,
    ledges: Vec<Ledge>,
}

/// The block's form and each fracture face's radius along unit direction
/// `d` (stepped at its flakes), unsoftened: `f(r)` for each.
fn faces(d: [f32; 3], k: &Kind, cuts: &Cuts, mut f: impl FnMut(f32)) {
    let p = k.boxy;
    f((d[0].abs().powf(p) + d[1].abs().powf(p) + d[2].abs().powf(p)).powf(-1.0 / p));
    for (i, (n, off)) in cuts.planes.iter().enumerate() {
        let c = dot(*n, d);
        if c > 0.05 {
            let step: f32 = cuts
                .ledges
                .iter()
                .filter(|l| l.plane == i)
                .map(|l| l.depth * smoothstep(-0.008, 0.008, l.past(d)))
                .sum();
            f((off - step) / c);
        }
    }
}

/// The face the form shows along `d` (flakes aside): which plane (None:
/// the rounded block between them), its outward normal and radius.
fn face_at(d: [f32; 3], k: &Kind, cuts: &Cuts) -> (Option<usize>, [f32; 3], f32) {
    let p = k.boxy;
    let r = (d[0].abs().powf(p) + d[1].abs().powf(p) + d[2].abs().powf(p)).powf(-1.0 / p);
    let g = |x: f32| x.signum() * x.abs().powf(p - 1.0);
    let mut best = (None, geo::normalize([g(d[0]), g(d[1]), g(d[2])]), r);
    for (i, (n, off)) in cuts.planes.iter().enumerate() {
        let c = dot(*n, d);
        if c > 0.05 && off / c < best.2 {
            best = (Some(i), *n, off / c);
        }
    }
    best
}

/// The two nearest face radii along `d` (a crease where they meet).
fn nearest_two(d: [f32; 3], k: &Kind, cuts: &Cuts) -> (f32, f32) {
    let (mut a, mut b) = (f32::MAX, f32::MAX);
    faces(d, k, cuts, |x| {
        if x < a {
            b = a;
            a = x;
        } else if x < b {
            b = x;
        }
    });
    (a, b)
}

/// Normals split where faces meet at more than the angle whose cosine is
/// `cos_limit` (a fresh break's crease and a flake's riser stay crisp in the
/// light), smooth across gentler bends: each corner of each triangle takes
/// the area-weighted normals of the triangles round its vertex that face
/// within that angle of its own; corners whose normals agree share one
/// vertex.
fn sharp_normals(m: &mut Mesh, cos_limit: f32) {
    let nv = m.vertices.len();
    let tris: Vec<[u32; 3]> = m.indices.as_chunks::<3>().0.to_vec();
    let pos = |m: &Mesh, i: u32| -> [f32; 3] {
        let v = m.vertices[i as usize];
        [v[0], v[1], v[2]]
    };
    let fnorm: Vec<[f32; 3]> = tris
        .iter()
        .map(|t| {
            let (a, b, c) = (pos(m, t[0]), pos(m, t[1]), pos(m, t[2]));
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ]
        })
        .collect();
    let unit: Vec<[f32; 3]> = fnorm.iter().map(|n| geo::normalize(*n)).collect();
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); nv];
    for (ti, t) in tris.iter().enumerate() {
        for &i in t {
            around[i as usize].push(ti as u32);
        }
    }
    let old = std::mem::take(&mut m.vertices);
    let mut made: std::collections::HashMap<(u32, [i32; 3]), u32> =
        std::collections::HashMap::new();
    let mut idx = Vec::with_capacity(m.indices.len());
    for (ti, t) in tris.iter().enumerate() {
        for &i in t {
            let mut n = [0.0f32; 3];
            for &u in &around[i as usize] {
                if dot(unit[u as usize], unit[ti]) > cos_limit {
                    let f = fnorm[u as usize];
                    n = [n[0] + f[0], n[1] + f[1], n[2] + f[2]];
                }
            }
            let n = geo::normalize(n);
            let key = (
                i,
                [
                    (n[0] * 64.0).round() as i32,
                    (n[1] * 64.0).round() as i32,
                    (n[2] * 64.0).round() as i32,
                ],
            );
            let j = *made.entry(key).or_insert_with(|| {
                let v = old[i as usize];
                m.vertices.push([v[0], v[1], v[2], n[0], n[1], n[2]]);
                (m.vertices.len() - 1) as u32
            });
            idx.push(j);
        }
    }
    m.indices = idx;
}

/// The rock's radius along unit direction `d` (before its half extents).
fn shape(d: [f32; 3], k: &Kind, seed: u32, cuts: &Cuts, rough: f32) -> f32 {
    let mut r = f32::MAX;
    faces(d, k, cuts, |x| {
        r = if r == f32::MAX { x } else { smin(r, x, k.soft) }
    });
    let q = |s: f32| [d[0] * s, d[1] * s, d[2] * s];
    // Fracture faces are never quite flat: a broad wave, a finer roughness.
    r * (1.0
        + rough
            * (k.wave * noise::fbm3(q(1.3), seed, 3)
                + k.rough * noise::fbm3(q(4.2), seed ^ 0x9e37, 3)
                + 0.4 * k.rough * noise::fbm3(q(11.0), seed ^ 0x51ed, 2)))
}

/// The broken relief: connected step fractures (round 6, replacing round
/// 5's mosaic; its review: "repeated triangular shards and densely split
/// facets read as low-poly tessellation; the reference has connected
/// irregular geological breaks at several scales". The cause: a mosaic of
/// equal cells, each its own depth, with vertices snapped exactly onto the
/// cell borders, where either cell's depth could win, so sliver triangles
/// flipped between the two as spikes, and normals split at 14 degrees shaded
/// every triangle flat). Here each fracture face steps down across a few
/// long ragged lines that run roughly one way (each face its own way; a
/// layered rock's along its bedding), wander, merge and fade out (the
/// contour lines of a warped field), at two sizes: broad plates and, in
/// patches, smaller ones. Each plate (the band between two lines) is set
/// its own depth under the face and dips a little its own way, smooth
/// inside, with a crisp riser where it meets the next; the relief fades out
/// at the big breaks, so their edges stay clean.
struct Steps {
    /// Per face (the fracture planes, then the rounded block between them)
    /// and size: the lines' general direction across (stretched direction
    /// space).
    across: Vec<[[f32; 3]; 2]>,
    /// Per size: the lines' spacing, how far they wander, the plates'
    /// depth, the seed.
    spacing: [f32; 2],
    wander: [f32; 2],
    depth: [f32; 2],
    seed: [u32; 2],
    /// How far each plate dips (a share of its depth across the plate).
    tilt: f32,
    /// The direction space's stretch (bedding, foliation).
    k: [f32; 3],
    /// The patches each size shows in.
    patch: u32,
}

impl Steps {
    fn new(kind: &Kind, seed: u32, wear: f32, cuts: &Cuts) -> Self {
        let r = |i: u32| sh::rnd(seed, i, 0x57e9);
        let along = |i: u32, n: [f32; 3]| {
            let a = [r(i) - 0.5, (r(i + 1) - 0.5) * 0.7, r(i + 2) - 0.5];
            let c = dot(a, n);
            let t = [a[0] - c * n[0], a[1] - c * n[1], a[2] - c * n[2]];
            if dot(t, t) < 1e-4 {
                [0.0, 1.0, 0.0]
            } else {
                geo::normalize(t)
            }
        };
        let faces = cuts.planes.len() as u32 + 1;
        let across = (0..faces)
            .map(|f| {
                let n = cuts.planes.get(f as usize).map_or([0.0; 3], |p| p.0);
                // Layered rock steps along its bedding (the lines run along
                // it); massive rock each face its own way.
                let big = if kind.layers > 0.0 {
                    [0.0, 1.0, 0.0]
                } else {
                    along(10 + 7 * f, n)
                };
                [big, along(13 + 7 * f, n)]
            })
            .collect();
        let w = wear.min(1.5);
        // Lines never closer than about two mesh edges at High (closer, the
        // steps alias into the triangles again), along the stretch too.
        let g = kind.grain[0].max(kind.grain[1]).max(kind.grain[2]);
        Steps {
            across,
            spacing: [
                if kind.layers > 0.0 {
                    (kind.facet * 2.0).max(0.3 * g)
                } else {
                    (kind.facet * 4.0).max(0.35 * g)
                },
                (kind.facet * 1.2).max(0.2 * g),
            ],
            wander: [0.32, 0.22],
            depth: [kind.facet_step * 3.0 * w, kind.facet_step * 1.6 * w],
            seed: [seed ^ 0x0057_e9a1, seed ^ 0x0057_e9b2],
            tilt: kind.facet_tilt * 5.0,
            k: kind.grain,
            patch: seed ^ 0x0a7c_4e55,
        }
    }

    fn key(&self, face: Option<usize>) -> usize {
        let last = self.across.len().saturating_sub(1);
        face.unwrap_or(last).min(last)
    }

    /// Size `j`'s field along `d` on face `face`: its lines are where it
    /// crosses a whole number.
    fn field(&self, j: usize, d: [f32; 3], face: Option<usize>) -> f32 {
        let q = [d[0] * self.k[0], d[1] * self.k[1], d[2] * self.k[2]];
        let f = 2.2 / self.spacing[j].max(0.05).sqrt();
        let warp = noise::fbm3([q[0] * f, q[1] * f, q[2] * f], self.seed[j], 3);
        let a = self.across.get(self.key(face)).map_or([0.0, 1.0, 0.0], |x| x[j]);
        (dot(q, a) + self.wander[j] * warp) / self.spacing[j].max(1e-3)
    }

    /// Plate `i` of size `j` on face `face`: its depth at `f` (0 its one
    /// line .. 1 the next).
    fn plate(&self, j: usize, face: Option<usize>, i: i32, f: f32) -> f32 {
        let s = self.seed[j] ^ (self.key(face) as u32).wrapping_mul(0x9e37_79b9);
        let r = |c: u32| sh::rnd(s, i as u32, c);
        let dip = self.tilt * (2.0 * r(2) - 1.0) * (f - 0.5);
        // Neighbouring plates always a clear step apart (a golden-ratio
        // walk, jittered): a share of 0.3 to 0.6 of the depth.
        let h = (i as f32 * 0.618 + 0.2 * r(1)).rem_euclid(1.0);
        (self.depth[j] * (h + dip)).max(0.0)
    }

    /// Where size `j` shows (0 none .. 1), in patches: the broad steps over
    /// most of the rock, the small ones over about half.
    fn patches(&self, j: usize, d: [f32; 3]) -> f32 {
        let f = if j == 0 { 2.4 } else { 3.6 };
        let n = noise::fbm3([d[0] * f, d[1] * f, d[2] * f], self.patch ^ j as u32, 2);
        if j == 0 {
            smoothstep(-0.12, 0.08, n)
        } else {
            smoothstep(0.08, 0.24, n)
        }
    }

    /// The field of size `j` on face `face` at `d`, its nearest whole
    /// number and its slope over the sphere (the radial part removed).
    fn slope(&self, j: usize, d: [f32; 3], face: Option<usize>) -> (f32, f32, [f32; 3]) {
        let g = self.field(j, d, face);
        let e = 1e-3;
        let mut gv = [0.0f32; 3];
        for (a, x) in gv.iter_mut().enumerate() {
            let (mut p, mut n) = (d, d);
            p[a] += e;
            n[a] -= e;
            *x = (self.field(j, p, face) - self.field(j, n, face)) / (2.0 * e);
        }
        let rad = dot(gv, d);
        (g, g.round(), [gv[0] - rad * d[0], gv[1] - rad * d[1], gv[2] - rad * d[2]])
    }

    /// How far `d` lies from the nearest step line of face `face` showing
    /// there (direction space; `f32::MAX` none).
    fn line_dist(&self, d: [f32; 3], face: Option<usize>) -> f32 {
        (0..2)
            .filter(|&j| self.patches(j, d) >= 0.05)
            .map(|j| {
                let (g, m, gv) = self.slope(j, d, face);
                let g2 = dot(gv, gv);
                if g2 < 1e-6 { f32::MAX } else { (g - m).abs() / g2.sqrt() }
            })
            .fold(f32::MAX, f32::min)
    }

    /// How far under the face the relief along `d` lies (unit radii), on
    /// face `face`; `on` the line (size, number) a vertex was moved onto (it
    /// takes the plate standing further out, so the riser falls on the
    /// lower side).
    fn recess(&self, d: [f32; 3], face: Option<usize>, on: Option<(usize, i32)>) -> f32 {
        (0..2)
            .map(|j| {
                let v = match on {
                    Some((l, m)) if l == j => self
                        .plate(j, face, m - 1, 1.0)
                        .min(self.plate(j, face, m, 0.0)),
                    _ => {
                        let g = self.field(j, d, face);
                        self.plate(j, face, g.floor() as i32, g - g.floor())
                    }
                };
                v * self.patches(j, d)
            })
            .sum()
    }

    /// `d` moved onto the nearest step line of face `face` if one lies
    /// within `reach` (direction space), with that line's size and number.
    fn snap(
        &self,
        d: [f32; 3],
        face: Option<usize>,
        reach: f32,
    ) -> Option<([f32; 3], (usize, i32))> {
        let mut best: Option<([f32; 3], (usize, i32), f32)> = None;
        for j in 0..2 {
            if self.patches(j, d) < 0.05 {
                continue;
            }
            let (g, m, gv) = self.slope(j, d, face);
            let g2 = dot(gv, gv);
            if g2 < 1e-6 {
                continue;
            }
            let dist = (g - m).abs() / g2.sqrt();
            if dist < reach && best.as_ref().is_none_or(|b| dist < b.2) {
                let t = (g - m) / g2;
                let to = geo::normalize([d[0] - t * gv[0], d[1] - t * gv[1], d[2] - t * gv[2]]);
                best = Some((to, (j, m as i32), dist));
            }
        }
        best.map(|(to, on, _)| (to, on))
    }
}

/// One rock `len` long (x), its type `k`, seed `s`; on the ground round the
/// origin. `rough` scales its faces' unevenness, `wear` its breaks and
/// flakes; `density` the tier's.
fn rock(len: f32, k: &Kind, s: u32, rough: f32, wear: f32, density: f32) -> Mesh {
    let h = |i: u32| sh::rnd(s, i, 77);
    let half = [
        len * 0.5,
        len * 0.5 * k.flat * (0.94 + 0.12 * h(1)),
        len * 0.5 * k.wide * (0.94 + 0.12 * h(2)),
    ];
    let mut planes: Vec<([f32; 3], f32)> = (0..k.planes)
        .map(|i| {
            let n = geo::normalize([h(10 + i) - 0.5, (h(20 + i) - 0.4) * 0.9, h(30 + i) - 0.5]);
            (n, k.cut + 0.18 * h(40 + i))
        })
        .collect();
    // The bed it lies on, and a slab's top.
    planes.push(([0.0, -1.0, 0.0], 0.78));
    if k.top > 0.0 {
        planes.push((geo::normalize([-k.slope, 1.0, 0.0]), k.top));
    }
    let mut cuts = Cuts {
        planes,
        ledges: Vec::new(),
    };
    // Round 4, the breaks (the plateau's change of method: round 3's flake
    // scars, shell hollows and chips read as "smooth bowl-like dents and
    // triangular gouges", sculpted rather than broken): further fracture
    // planes, each set to cut a set depth off the rock where it stands
    // furthest out along the plane's normal (a corner or an edge, found
    // over evenly spread directions), the first quarter large, the next
    // third middling, the rest small, so the larger faces end at many
    // unequal crisp planes, as broken stone does. Mostly on the sides the
    // camera sees; none under the bed. A break is kept only if it meets
    // every face it cuts at 40 degrees or more: cutting corners off at
    // shallower angles, over and over, rounds a rock as a river does (round
    // 4's first try: the five rocks came out as smooth lumps).
    let dirs = spread(1000);
    let n_chop = (k.chops as f32 * wear.clamp(0.0, 1.5)).round() as u32;
    let mut made = 0u32;
    for t in 0..n_chop * 8 {
        if made >= n_chop {
            break;
        }
        let u = |c: u32| sh::rnd(s, 500 + t * 11 + c, 83);
        let n = if u(0) < 0.75 {
            geo::normalize([u(1) - 0.5, u(2) * 1.2 - 0.3, u(3) - 0.2])
        } else {
            geo::normalize([u(1) - 0.5, u(2) - 0.4, u(3) - 0.5])
        };
        if n[1] < -0.3 || cuts.planes.iter().any(|(m, _)| dot(*m, n) > 0.96) {
            continue;
        }
        let level = made as f32 / n_chop.max(1) as f32;
        let size = if level < 0.25 {
            1.0
        } else if level < 0.6 {
            0.55
        } else {
            0.3
        };
        let depth = k.chop * size * (0.6 + 0.8 * u(4));
        // (Against the fracture planes only: the rounded block between them
        // always holds a point facing the cut.)
        let pts: Vec<([f32; 3], [f32; 3], bool)> = dirs
            .iter()
            .map(|d| {
                let (i, nf, r) = face_at(*d, k, &cuts);
                ([d[0] * r, d[1] * r, d[2] * r], nf, i.is_some())
            })
            .collect();
        let out = pts.iter().map(|(x, _, _)| dot(n, *x)).fold(f32::MIN, f32::max);
        let off = out - depth;
        let mut cut = pts.iter().filter(|(x, _, _)| dot(n, *x) > off).peekable();
        if cut.peek().is_none() || cut.any(|(_, nf, plane)| *plane && dot(*nf, n) > 0.77) {
            continue;
        }
        cuts.planes.push((n, off));
        made += 1;
    }
    // Flakes on the broadest faces that look up and towards the camera
    // (+z): each face stepped down past a ragged line through its middle.
    let vis = |n: [f32; 3]| n[1] + 0.7 * n[2];
    let mut area = vec![(0u32, [0.0f32; 3]); cuts.planes.len()];
    for d in &dirs {
        if let (Some(i), _, _) = face_at(*d, k, &cuts) {
            let a = &mut area[i];
            a.0 += 1;
            a.1 = [a.1[0] + d[0], a.1[1] + d[1], a.1[2] + d[2]];
        }
    }
    let mut seen: Vec<usize> = (0..cuts.planes.len())
        .filter(|&i| vis(cuts.planes[i].0) > 0.2 && area[i].0 >= 4)
        .collect();
    seen.sort_by(|&a, &b| {
        (area[b].0 as f32 * (0.5 + vis(cuts.planes[b].0)))
            .total_cmp(&(area[a].0 as f32 * (0.5 + vis(cuts.planes[a].0))))
    });
    let ledges: Vec<Ledge> = (0..k.ledges)
        .filter_map(|j| {
            let i = *seen.get((j as usize) % seen.len().max(1))?;
            let n = cuts.planes[i].0;
            let mid = geo::normalize(area[i].1);
            let a = h(60 + j) * sh::TAU;
            let t = [a.cos(), 0.4 * a.sin(), a.sin()];
            let c = dot(t, n);
            let along = geo::normalize([t[0] - c * n[0], t[1] - c * n[1], t[2] - c * n[2]]);
            Some(Ledge {
                plane: i,
                along,
                at: dot(mid, along) + 0.16 * (h(70 + j) - 0.5),
                depth: (0.03 + 0.04 * h(80 + j)) * wear.min(1.5),
                seed: s ^ (j + 1).wrapping_mul(0x9e37_79b9),
            })
        })
        .collect();
    cuts.ledges = ledges;
    let cuts = cuts;
    // Bedding: layers up the height, each stepped back or out by its own
    // amount, across the layers' wavy boundaries.
    let fol = geo::normalize([-k.slope / half[0], 1.0 / half[1], 0.0]);
    let spacing = if k.layers > 0.0 {
        2.0 * half[1] / k.layers
    } else {
        1.0
    };
    let layer = |p: [f32; 3]| -> f32 {
        dot(p, fol) / spacing
            + 0.35
                * noise::fbm3(
                    [p[0] * 6.0 / len, p[1] * 6.0 / len, p[2] * 6.0 / len],
                    s ^ 0x7a11,
                    2,
                )
    };
    let place = |d: [f32; 3], r: f32| -> [f32; 3] {
        let t = 1.0 - k.taper * d[1];
        // The wedge's lean lifts the top only (round 4: leaning the bed
        // too stood each rock on one low corner, the rest of its foot in
        // the air).
        let lean = 1.0 + k.lean * d[0] * smoothstep(-0.3, 0.5, d[1]);
        [
            d[0] * r * half[0] * t,
            d[1] * r * half[1] * lean,
            d[2] * r * half[2] * t,
        ]
    };
    // At High the broken relief's step lines, on a finer mesh (round 5:
    // level 4 everywhere; round 6: about level 4 above the bed, finer along
    // the step lines).
    let fine = density >= 0.6 && k.facet > 0.0;
    let steps = Steps::new(k, s, wear, &cuts);
    let mut m = sh::icosphere(3);
    if fine {
        // Round 6: level 4's size (about 0.065) only above the bed (the
        // underside never shows), leaving triangles for the step lines.
        detail::refine_near(&mut m, 0.085, 2, |c, _| geo::normalize(c)[1] > -0.4);
    }
    // Mesh detail where it shows (unit-sphere edge lengths; the base level
    // 3 is about 0.13, some 3 cm on a 0.5 m rock, enough for the flat
    // fracture faces): finer along the creases (crisp breaks), the flakes'
    // risers and the bedding's, inside the group's 40k triangles at High.
    // Round 4: the breaks' creases finer at High (0.045, was 0.06): the
    // removed hollows and chips left the triangles for it.
    // Round 5: with the finer mesh (its creases snapped straight below),
    // 0.06 along them.
    let (crease_e, riser_e) = if density < 0.6 {
        (0.08, 0.1)
    } else if fine {
        (0.085, 0.08)
    } else {
        (0.045, 0.08)
    };
    detail::refine_near(&mut m, crease_e, 8, |c, e| {
        let d = geo::normalize(c);
        if d[1] < -0.5 {
            return false;
        }
        let (a, b) = nearest_two(d, k, &cuts);
        if b - a < 0.25 * e
            || cuts.ledges.iter().any(|l| {
                l.past(d).abs() < 0.01 + 0.5 * e && face_at(d, k, &cuts).0 == Some(l.plane)
            })
        {
            return true;
        }
        if k.layers > 0.0 && k.step > 0.0 && !fine && e > riser_e {
            let u = layer(place(d, shape(d, k, s, &cuts, rough)));
            let f = u - u.floor();
            return f > 0.67 - e * 0.7 || f < 0.01 + e * 0.3;
        }
        false
    });
    // Round 6: a fine band (about 0.032, under a centimetre) along each step
    // line, so a riser is drawn by small triangles along the line, not one
    // slanted triangle across it (round 6's first tries: deeper steps on
    // the plain mesh came out as saw-teeth).
    let line_e = 0.045;
    if fine {
        detail::refine_near(&mut m, line_e, 3, |c, e| {
            let d = geo::normalize(c);
            if d[1] < -0.5 {
                return false;
            }
            let (a, b) = nearest_two(d, k, &cuts);
            b - a >= 0.06 && steps.line_dist(d, face_at(d, k, &cuts).0) < 0.35 * e + 0.003
        });
    }
    // Round 4: each vertex within half an edge of a crease between two
    // fracture planes moved onto it (the crease is a great circle of
    // directions), so the break runs straight along the mesh's edges: across
    // the triangles it drew saw-teeth in the light. Corners, where a third
    // plane is as near, are left alone.
    let po = k.boxy;
    // Round 6 (takeover): where each vertex stood before the creases and
    // step lines pulled it on, to undo a pull that folds a triangle over.
    let before: Vec<[f32; 3]> = m.vertices.iter().map(|v| [v[0], v[1], v[2]]).collect();
    for v in &mut m.vertices {
        let d = geo::normalize([v[0], v[1], v[2]]);
        let mut near = [(f32::MAX, usize::MAX); 3];
        for (i, (n, off)) in cuts.planes.iter().enumerate() {
            let c = dot(*n, d);
            if c > 0.05 {
                let r = off / c;
                let at = near.iter().position(|x| r < x.0).unwrap_or(3);
                if at < 3 {
                    near[at..].rotate_right(1);
                    near[at] = (r, i);
                }
            }
        }
        let block = (d[0].abs().powf(po) + d[1].abs().powf(po) + d[2].abs().powf(po)).powf(-1.0 / po);
        let ([(_, i), (r2, j), (r3, _)], true) = (near, near[1].1 != usize::MAX) else {
            continue;
        };
        if block < r2 || r3 < r2 + 0.5 * crease_e {
            continue;
        }
        let ((n1, o1), (n2, o2)) = (cuts.planes[i], cuts.planes[j]);
        let g = [
            o1 * n2[0] - o2 * n1[0],
            o1 * n2[1] - o2 * n1[1],
            o1 * n2[2] - o2 * n1[2],
        ];
        let t = dot(g, d) / dot(g, g).max(1e-9);
        let e = geo::normalize([d[0] - t * g[0], d[1] - t * g[1], d[2] - t * g[2]]);
        let moved = [e[0] - d[0], e[1] - d[1], e[2] - d[2]];
        if dot(moved, moved) < (0.5 * crease_e).powi(2) {
            v[0] = e[0];
            v[1] = e[1];
            v[2] = e[2];
        }
    }
    // Round 6: each vertex within half an edge of a step line moved onto
    // it (away from the big breaks), so the step runs along the mesh's
    // edges; it remembers the line, so it takes the plate standing out (round
    // 5's border vertices took either cell's depth: the spikes).
    let mut on: Vec<Option<(usize, i32)>> = vec![None; m.vertices.len()];
    if fine {
        for (v, o) in m.vertices.iter_mut().zip(on.iter_mut()) {
            let d = geo::normalize([v[0], v[1], v[2]]);
            if d[1] < -0.5 {
                continue;
            }
            let (a, b) = nearest_two(d, k, &cuts);
            if b - a < 0.06 {
                continue;
            }
            let face = face_at(d, k, &cuts).0;
            // Kept on its own face: a vertex moved across a crease would read
            // the next face's plates (a spike).
            if let Some((e, line)) = steps
                .snap(d, face, 0.6 * line_e)
                .filter(|(e, _)| face_at(*e, k, &cuts).0 == face)
            {
                v[0] = e[0];
                v[1] = e[1];
                v[2] = e[2];
                *o = Some(line);
            }
        }
    }
    // Round 6 (takeover): the pulls onto creases and step lines reach
    // further than the fine band's edges, so some moved a vertex past its
    // neighbour and folded a triangle over (the clusters of small shards
    // left at the crests). Each pull that folds a triangle over is undone
    // (a few passes, as undoing one can fold another); a triangle squeezed
    // thin along a crease is kept (it keeps the crease straight).
    let tris: Vec<[u32; 3]> = m.indices.as_chunks::<3>().0.to_vec();
    if fine {
        let side = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            dot(
                [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]],
                [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]],
            )
        };
        for _ in 0..4 {
            let mut undone = false;
            for t in &tris {
                let [a, b, c] = t.map(|i| i as usize);
                let was = side(before[a], before[b], before[c]);
                let p = |i: usize| [m.vertices[i][0], m.vertices[i][1], m.vertices[i][2]];
                let now = side(p(a), p(b), p(c));
                if now * was.signum() > 0.0 {
                    continue;
                }
                for i in [a, b, c] {
                    let v = &mut m.vertices[i];
                    let q = before[i];
                    let e = [v[0] - q[0], v[1] - q[1], v[2] - q[2]];
                    if dot(e, e) > 0.0 {
                        v[..3].copy_from_slice(&before[i]);
                        on[i] = None;
                        undone = true;
                    }
                }
            }
            if !undone {
                break;
            }
        }
    }
    let mut relief: Vec<f32> = m
        .vertices
        .iter()
        .zip(on.iter())
        .map(|(v, o)| {
            let d = geo::normalize([v[0], v[1], v[2]]);
            // The relief: off under the bed, fading out at the big breaks
            // (their edges stay one clean crease).
            if k.facet > 0.0 {
                let (a, b) = nearest_two(d, k, &cuts);
                steps.recess(d, face_at(d, k, &cuts).0, *o)
                    * smoothstep(0.02, k.clear, b - a)
                    * smoothstep(-0.75, -0.45, d[1])
            } else {
                0.0
            }
        })
        .collect();
    // Round 6 (takeover): no lone spike or pit: a vertex whose depth lies
    // outside all its neighbours' (where two step lines cross, or a line
    // fades out between two vertices) takes the nearest of theirs, so every
    // step is a riser between two plates, never a single raised point.
    if fine {
        let mut lo = vec![f32::MAX; relief.len()];
        let mut hi = vec![f32::MIN; relief.len()];
        for t in &tris {
            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (x, y) = (x as usize, y as usize);
                lo[x] = lo[x].min(relief[y]);
                hi[x] = hi[x].max(relief[y]);
                lo[y] = lo[y].min(relief[x]);
                hi[y] = hi[y].max(relief[x]);
            }
        }
        for ((r, l), h) in relief.iter_mut().zip(lo).zip(hi) {
            if l <= h {
                *r = r.clamp(l, h);
            }
        }
    }
    for (v, r) in m.vertices.iter_mut().zip(relief) {
        let d = geo::normalize([v[0], v[1], v[2]]);
        let p = place(d, shape(d, k, s, &cuts, rough) - r);
        *v = [p[0], p[1], p[2], 0.0, 1.0, 0.0];
    }
    geo::smooth_normals(&mut m);
    // Round 6: at High the step lines run along the bedding in their place
    // (round 5's review: the recessed layers read as "a stack of sharp
    // triangular slices"); Low keeps them.
    if k.layers > 0.0 && k.step > 0.0 && !fine {
        // Each layer recessed by its own amount, a short riser where the
        // next begins (round 4: over a third of the layer, was a seventh,
        // finer than the mesh, so each riser broke into spikes at the
        // rock's rim); the bedding face itself (the top) left whole.
        let depth = k.step * len * 0.5;
        let rec = |i: f32| sh::rnd(s, (i as i32 + 1000) as u32, 333);
        for v in m.vertices.iter_mut() {
            let p = [v[0], v[1], v[2]];
            let side = ((1.0 - dot([v[3], v[4], v[5]], fol).abs()) * 1.6).clamp(0.0, 1.0);
            if side <= 0.0 {
                continue;
            }
            let u = layer(p);
            let li = u.floor();
            let f = depth
                * side
                * (rec(li) + (rec(li + 1.0) - rec(li)) * smoothstep(0.65, 1.0, u - li));
            v[0] -= v[3] * f;
            v[1] -= v[4] * f;
            v[2] -= v[5] * f;
        }
    }
    // Round 4 (review: "lower silhouettes suspended above diffuse floor
    // shadows"): the foot pressed flat, so each rock rests on a broad bed
    // rather than on its lowest bump.
    let (lo, hi) = geo::bounds(&m);
    let bed = lo[1] + 0.035 * (hi[1] - lo[1]);
    for v in &mut m.vertices {
        v[1] = v[1].max(bed);
    }
    // Crisp creases in the light (round 1's smooth normals rounded every
    // break): split where faces meet at more than about 38 degrees; at High
    // (round 6) at 32 degrees, so the steps' risers and the breaks stay
    // crisp while each plate shades smooth (round 5 split at 14 degrees:
    // every triangle of its relief shaded flat, "low-poly tessellation").
    sharp_normals(&mut m, if fine { 0.85 } else { 0.79 });
    sh::to_ground(&mut m);
    m
}

// One rock of the group: length, rock type, and a fixed place and yaw if
/// the reference has one.
type Placed = (f32, usize, Option<([f32; 2], f32)>);

/// The group: `count` rocks of typical length `size` (m) round the origin,
/// each rock type one surfaced part; `mix` 0 makes every rock the grey
/// basalt-like stone in `colour`, `rough` scales the faces' unevenness,
/// `wear` the breaks and flakes.
#[allow(clippy::too_many_arguments)]
pub fn group(
    count: u32,
    size: f32,
    colour: [f32; 3],
    rough: f32,
    mix: f32,
    wear: f32,
    seed: u32,
    density: f32,
) -> Vec<evani_procedural::Part> {
    let ks = kinds();
    let n = count.max(1);
    let scale = size / 0.4;
    let rocks: Vec<Placed> = (0..n)
        .map(|i| {
            let (len, kind, at) = match GROUP.get(i as usize) {
                Some(&(l, x, z, yaw)) => (
                    l * scale,
                    i as usize,
                    Some(([x * scale, z * scale], yaw.to_radians())),
                ),
                None => (
                    size * sh::range(seed, i, 9, 0.7, 1.4),
                    (sh::rnd(seed, i, 8) * 5.0) as usize % 5,
                    None,
                ),
            };
            let kind = if sh::rnd(seed, i, 7) < mix { kind } else { 2 };
            (len, kind, at)
        })
        .collect();
    // Past a dozen rocks each is drawn at the next tier's detail.
    let density = if n > 12 { density.min(0.5) } else { density };
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    let mut parts: Vec<Mesh> = vec![Mesh::default(); ks.len()];
    let mut yaws: [Option<f32>; 5] = [None; 5];
    for (i, (len, kind, at)) in rocks.iter().enumerate() {
        let i = i as u32;
        let s = seed.wrapping_mul(0x9e37_79b9) ^ i.wrapping_mul(0x85eb_ca6b);
        let m = rock(*len, &ks[*kind], s, rough / 0.6, wear, density);
        let (lo, hi) = geo::bounds(&m);
        let foot = 0.5 * (hi[0] - lo[0]).max(hi[2] - lo[2]);
        let (p, yaw) = match at {
            Some((p, yaw)) => (*p, *yaw),
            None => {
                // As near the middle as it fits.
                let mut best = ([0.0f32, 0.0], f32::MAX);
                for t in 0..64u32 {
                    let a = sh::rnd(seed, i * 64 + t, 11) * sh::TAU;
                    let r =
                        size * 2.5 * sh::rnd(seed, i * 64 + t, 12).sqrt() * (n as f32 / 5.0).sqrt();
                    let p = [a.cos() * r, a.sin() * r];
                    let over: f32 = placed
                        .iter()
                        .map(|(q, f)| {
                            ((foot + f) * 0.85
                                - ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt())
                            .max(0.0)
                        })
                        .sum();
                    let cost = over * 40.0 + r;
                    if cost < best.1 {
                        best = (p, cost);
                    }
                }
                (best.0, sh::rnd(seed, i, 13) * sh::TAU)
            }
        };
        placed.push((p, foot));
        if yaws[*kind].is_none() {
            yaws[*kind] = Some(yaw);
        }
        geo::merge(
            &mut parts[*kind],
            &sh::place(&m, 1.0, yaw, 0.0, [p[0], 0.0, p[1]]),
        );
    }
    let tint = (0..3).any(|c| (colour[c] - COLOR[c]).abs() > 1e-3);
    parts
        .into_iter()
        .zip(ks.iter())
        .enumerate()
        .filter(|(_, (m, _))| !m.indices.is_empty())
        .map(|(i, (m, k))| {
            let mut sf = k.surface.seed(seed.wrapping_add(i as u32 * 0x2f6b));
            if dot(k.vein, k.vein) > 0.0 {
                // The paint's veins and streaks along the rock's own form:
                // its direction turned by the rock's heading.
                let y = yaws[i].unwrap_or(0.0);
                let (sn, cs) = y.sin_cos();
                let v = k.vein;
                sf.block[23] = vein_seed([v[0] * cs + v[2] * sn, v[1], -v[0] * sn + v[2] * cs]);
            }
            if tint {
                let a = sf.colour(0);
                sf = sf.tint([
                    a[0] * colour[0] / COLOR[0],
                    a[1] * colour[1] / COLOR[1],
                    a[2] * colour[2] / COLOR[2],
                ]);
            }
            evani_procedural::Part::surfaced(m, sf)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(p: &[evani_procedural::Part]) -> usize {
        p.iter().map(|x| x.mesh.indices.len() / 3).sum()
    }

    #[test]
    fn the_group_is_five_rocks_on_the_ground_inside_the_budget() {
        let g = group(5, 0.4, COLOR, 0.6, 1.0, 1.0, 1, 1.0);
        assert_eq!(g.len(), 5, "one part per rock type");
        for p in &g {
            let (lo, hi) = geo::bounds(&p.mesh);
            assert!(lo[1].abs() < 1e-3, "on the ground: {lo:?}");
            assert!(
                hi[1] > 0.08 && hi[1] < 0.65,
                "a medium rock's height: {hi:?}"
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite()))
            );
        }
        for (i, p) in g.iter().enumerate() {
            println!("rock {i}: {} triangles", p.mesh.indices.len() / 3);
        }
        let (high, low) = (tris(&g), tris(&group(5, 0.4, COLOR, 0.6, 1.0, 1.0, 1, 0.5)));
        println!("medium rocks: {high} triangles at High, {low} at Low");
        assert!(high < 40_000 && low <= high, "{high} / {low}");
        assert!(tris(&group(40, 0.4, COLOR, 0.6, 1.0, 1.0, 3, 1.0)) < 200_000);
    }

    /// Round 6's blocker ("repeated triangular shards ... read as low-poly
    /// tessellation"), counted on one rock's mesh (its split vertices
    /// welded back by position): lone spikes (a vertex standing off the
    /// mean of its neighbours by more than 0.6 of their mean distance, and
    /// out of the range of their distances from the rock's middle) and
    /// folds (triangles facing into the rock).
    fn shards(m: &Mesh) -> (usize, (usize, usize)) {
        let mut weld: std::collections::HashMap<[i32; 3], usize> = std::collections::HashMap::new();
        let mut pos: Vec<[f32; 3]> = Vec::new();
        let id: Vec<usize> = m
            .vertices
            .iter()
            .map(|v| {
                let key = [
                    (v[0] * 2e4).round() as i32,
                    (v[1] * 2e4).round() as i32,
                    (v[2] * 2e4).round() as i32,
                ];
                *weld.entry(key).or_insert_with(|| {
                    pos.push([v[0], v[1], v[2]]);
                    pos.len() - 1
                })
            })
            .collect();
        let (lo, hi) = geo::bounds(m);
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let mut nb: Vec<Vec<usize>> = vec![Vec::new(); pos.len()];
        let mut folds = (0, 0);
        for t in m.indices.as_chunks::<3>().0 {
            let [a, b, cc] = t.map(|i| id[i as usize]);
            for (x, y) in [(a, b), (b, cc), (cc, a)] {
                if !nb[x].contains(&y) {
                    nb[x].push(y);
                }
                if !nb[y].contains(&x) {
                    nb[y].push(x);
                }
            }
            let (pa, pb, pc) = (pos[a], pos[b], pos[cc]);
            let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
            let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let o = [
                (pa[0] + pb[0] + pc[0]) / 3.0 - c[0],
                (pa[1] + pb[1] + pc[1]) / 3.0 - c[1],
                (pa[2] + pb[2] + pc[2]) / 3.0 - c[2],
            ];
            // The bed (flat underneath) is left out.
            if pa[1].min(pb[1]).min(pc[1]) > lo[1] + 1e-3 {
                let f = dot(geo::normalize(n), geo::normalize(o));
                folds.0 += usize::from(f < 0.0);
                folds.1 += usize::from(f < -0.25);
            }
        }
        let r = |p: [f32; 3]| dot([p[0] - c[0], p[1] - c[1], p[2] - c[2]], [p[0] - c[0], p[1] - c[1], p[2] - c[2]]).sqrt();
        let spikes = (0..pos.len())
            .filter(|&i| nb[i].len() >= 3 && pos[i][1] > lo[1] + 1e-3)
            .filter(|&i| {
                let k = nb[i].len() as f32;
                let mut m = [0.0f32; 3];
                let mut e = 0.0;
                let (mut rl, mut rh) = (f32::MAX, f32::MIN);
                for &j in &nb[i] {
                    let q = pos[j];
                    m = [m[0] + q[0] / k, m[1] + q[1] / k, m[2] + q[2] / k];
                    let d = [q[0] - pos[i][0], q[1] - pos[i][1], q[2] - pos[i][2]];
                    e += dot(d, d).sqrt() / k;
                    rl = rl.min(r(q));
                    rh = rh.max(r(q));
                }
                let d = [pos[i][0] - m[0], pos[i][1] - m[1], pos[i][2] - m[2]];
                let ri = r(pos[i]);
                dot(d, d).sqrt() > 0.6 * e && (ri > rh || ri < rl)
            })
            .count();
        (spikes, folds)
    }

    #[test]
    fn the_relief_has_few_lone_spikes_or_folds() {
        let g = group(5, 0.4, COLOR, 0.6, 1.0, 1.0, 1, 1.0);
        let mut all = (0, 0, 0, 0);
        for (i, p) in g.iter().enumerate() {
            let (s, f) = shards(&p.mesh);
            let t = p.mesh.indices.len() / 3;
            println!("rock {i}: {s} lone spikes, {} facing in ({} clearly) of {t} triangles", f.0, f.1);
            all = (all.0 + s, all.1 + f.0, all.2 + f.1, all.3 + t);
        }
        println!(
            "medium rocks: {} lone spikes, {} facing in ({} clearly) of {} triangles",
            all.0, all.1, all.2, all.3
        );
        // Round 6 (takeover) measured 150 lone spikes and 1,998 triangles
        // facing in before its fold guard and spike clamp (83 and 112 after).
        assert!(all.0 < 100, "lone spikes: {}", all.0);
        assert!(all.1 < 300, "triangles facing in: {}", all.1);
    }

    #[test]
    fn the_vein_seed_lines_the_paint_up_with_the_form() {
        for want in [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.7, 0.0, 0.7]] {
            let d = vein_dir(vein_seed(want) as u32);
            assert!(dot(d, geo::normalize(want)).abs() > 0.95, "{want:?}: {d:?}");
        }
    }
}
