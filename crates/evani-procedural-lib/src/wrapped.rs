//! The engine's existing procedural modules as library entries, as they
//! are (Chris, 2026-11-03: "Yes, plug them in as they are"). A wrapped entry
//! names the module, its own live params and its evani.toml line; the
//! module itself is unchanged and draws as before. The library only adds
//! the entry's on/off switch (`procedural.<category>.<asset>.on`), which the
//! host (the game or the viewer) reads before handing the module a surface.
//!
//! - Storm sea and ocean: evani-material-nature's part `spectral-sea`.
//! - Lakes, ponds and glass: evani-material-nature's nature pass (the rivers
//!   are a CPU valley, crate::river, whose water is that pass's).
//! - Sky dome: evani-material-proc's part `sky` (installed by the kit).
//! - Short grass, long grass and wheat: evani-grass.

use evani_procedural::{AssetInfo, Output, ParamSpec, ProcAsset, Registry, Values};

/// A wrapped engine module's entry.
pub struct Wrapped(pub AssetInfo);

impl ProcAsset for Wrapped {
    fn info(&self) -> &AssetInfo {
        &self.0
    }

    fn params(&self) -> &[ParamSpec] {
        &[]
    }

    fn generate(&self, _v: &Values, _seed: u64, _style: &str) -> Output {
        Output::Module
    }
}

/// A wrapped engine module's entry that the module draws in more than one
/// art style (its own recipe per style, [`short_grass_recipe`]): the short
/// grass in Realism and Voxel. The module still draws it ([`Output::Module`]).
pub struct WrappedStyled(pub AssetInfo, pub &'static [&'static str]);

impl ProcAsset for WrappedStyled {
    fn info(&self) -> &AssetInfo {
        &self.0
    }

    fn params(&self) -> &[ParamSpec] {
        &[]
    }

    fn styles(&self) -> &[&'static str] {
        self.1
    }

    fn generate(&self, _v: &Values, _seed: u64, _style: &str) -> Output {
        Output::Module
    }
}

/// The art styles the short grass has a recipe for: Cinematic Realism (the
/// pasture), Voxel (`WK08`, [`short_grass_voxel`]) and Gothic Hand-Drawn
/// (`WK16`, [`short_grass_gothic`]).
pub const SHORT_GRASS_STYLES: &[&str] = &[evani_procedural::style::REALISM, VOXEL, SHORT_GRASS_GOTHIC];

/// The Voxel art style's id (kits/evani-kit-material-view/data/styles.json).
pub const VOXEL: &str = "WK08";

/// The Gothic Hand-Drawn art style's id (kits/evani-kit-material-view/data/styles.json).
pub const GOTHIC: &str = "WK16";

/// The art styles the long grass has a recipe for: Cinematic Realism (the
/// summer meadow) and Gothic Hand-Drawn (`WK16`, [`long_grass_gothic`]).
pub const LONG_GRASS_STYLES: &[&str] = &[evani_procedural::style::REALISM, GOTHIC];

/// The Gothic Hand-Drawn art style's id, as the short grass names it
/// (kits/evani-kit-material-view/data/styles.json).
pub const SHORT_GRASS_GOTHIC: &str = "WK16";

/// The wrapped module's params' prefixes.
pub const WATER: &str = "material.nature.water";
pub const GLASS: &str = "material.nature.glass";
pub const SKY: &str = "sky";
pub const GRASS: &str = "material.grass";

/// Every wrapped entry this build carries.
pub fn register(_r: &mut Registry) {
    #[cfg(feature = "water-oceans")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("water", "oceans", "Oceans", "nature", WATER))));
    #[cfg(feature = "water-ocean-waves")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("water", "ocean-waves", "Ocean waves (storm sea)", "nature", WATER))));
    #[cfg(feature = "water-lakes")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("water", "lakes", "Lakes", "nature", WATER))));
    #[cfg(feature = "water-ponds")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("water", "ponds", "Ponds", "nature", WATER))));
    #[cfg(feature = "textures-glass")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("textures", "glass", "Glass", "nature", GLASS))));
    #[cfg(feature = "sky-dynamic-sky-dome")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("sky", "dynamic-sky-dome", "Dynamic sky dome", "sky", SKY))));
    #[cfg(feature = "vegetation-short-grass")]
    _r.add(Box::new(WrappedStyled(AssetInfo::gpu("vegetation", "short-grass", "Short grass", "grass", GRASS), SHORT_GRASS_STYLES)));
    #[cfg(feature = "vegetation-long-grass")]
    _r.add(Box::new(WrappedStyled(AssetInfo::gpu("vegetation", "long-grass", "Long grass", "grass", GRASS), LONG_GRASS_STYLES)));
    #[cfg(feature = "agriculture-wheat-plants")]
    _r.add(Box::new(Wrapped(AssetInfo::gpu("agriculture", "wheat-plants", "Wheat plants", "grass", GRASS))));
}

/// The grass kind a wrapped grass entry shows (`vegetation-long-grass` →
/// meadow); `None` for any other entry.
#[cfg(feature = "host-grass")]
pub fn grass_kind(feature: &str) -> Option<evani_grass::Kind> {
    match feature {
        "vegetation-short-grass" => Some(evani_grass::Kind::Lawn),
        "vegetation-long-grass" => Some(evani_grass::Kind::Meadow),
        "agriculture-wheat-plants" => Some(evani_grass::Kind::Wheat),
        _ => None,
    }
}

/// The short grass as a grazed pasture, its photoreal recipe (Asset Studio
/// column 68): the lawn kind's own live params (`material.grass.lawn.*`) and
/// the field-wide ones the pasture needs, by name. A dense, uneven sward a
/// hand high, a tangle of crossing leaves in the ground's own fresh
/// yellow-green, each a little its own green and in its neighbours' shade,
/// a little lighter and lusher in patches, with clusters of low green broadleaf weeds
/// (a few in mounds), a few seed stalks and a few worn patches of dark soil the
/// sward grows raggedly over; the blades run to
/// the tier's distance and fade into the module's carpet, which carries the
/// sward on to the horizon. A game sets them once in its param registry and
/// hands evani-grass [`short_grass_patch`]; the mown lawn is the kind's
/// defaults, untouched.
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_pasture() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Bool, Color, F32};
    vec![
        ("material.grass.lawn.height", F32(0.1)),
        ("material.grass.lawn.height_var", F32(0.5)),
        // Broader leaves than a lawn's, arching over (round 2: twice as broad
        // again and a little shorter, so near the eye the sward is leaves,
        // not hairs, with the shade between them).
        ("material.grass.lawn.width", F32(0.016)),
        ("material.grass.lawn.density", F32(3000.0)),
        ("material.grass.lawn.lean", F32(0.8)),
        ("material.grass.lawn.curl", F32(1.3)),
        ("material.grass.lawn.stiffness", F32(0.4)),
        // Ground colour (the owner's step 1, 2026-11-11): a fresh
        // yellow-green, the reference photo's hue leaning to the green side.
        ("material.grass.lawn.root", Color([0.15, 0.22, 0.06])),
        ("material.grass.lawn.tip", Color([0.34, 0.45, 0.115])),
        ("material.grass.lawn.dry", Color([0.44, 0.38, 0.18])),
        ("material.grass.lawn.dryness", F32(0.12)),
        ("material.grass.lawn.variation", F32(0.35)),
        ("material.grass.lawn.clump", F32(0.8)),
        // Grazed into tussocks of every size; the soil open in a few small
        // irregular patches, a dark crumbed brown.
        ("material.grass.lawn.tuft", F32(0.65)),
        ("material.grass.lawn.bare", F32(0.1)),
        ("material.grass.lawn.soil", Color([0.15, 0.105, 0.07])),
        ("material.grass.lawn.mud", F32(0.1)),
        ("material.grass.lawn.heads", F32(0.03)),
        ("material.grass.lawn.ear_width", F32(0.0)),
        ("material.grass.lawn.head_form", F32(0.0)),
        ("material.grass.lawn.droop", F32(0.25)),
        // A fine sward: tillers of thin leaves over matted undergrowth.
        ("material.grass.lawn.fine", F32(1.0)),
        // The far sward: lighter at a low angle and a little paler, the
        // same green as the near grass (no turn to mustard).
        ("material.grass.lawn.sheen", F32(0.4)),
        ("material.grass.lawn.pale", F32(0.3)),
        // Blade colour (step 2): the ground's green from foot to tip, a
        // touch lighter at the tip, no straw tips, a quarter of each blade's
        // own age and dryness kept (olive, fresh and dry leaves among the
        // rest); the weeds the grass's own warm green, a little deeper.
        ("material.grass.lawn.blend", F32(0.75)),
        ("material.grass.lawn.tip_light", F32(0.12)),
        ("material.grass.lawn.dry_tips", F32(0.0)),
        ("material.grass.lawn.weed", Color([0.55, 0.62, 0.7])),
        // Colour variation (step 3): the same grass lighter, lusher and a
        // little yellower in patches of every size, clump by clump, in
        // place of the dark blotches (`mottle` off, the tufts' lee halved).
        // (Round 2: the patches fainter, so no grey or lime band crosses the
        // field.)
        ("material.grass.lawn.mottle", F32(0.0)),
        ("material.grass.lawn.patch_light", F32(0.3)),
        ("material.grass.lawn.patch_sat", F32(0.25)),
        ("material.grass.lawn.patch_hue", F32(0.1)),
        ("material.grass.lawn.clump_tone", F32(1.0)),
        ("material.grass.lawn.lee", F32(0.9)),
        // Blade shading (step 4): the sun glowing through the leaves, dark
        // feet, and the field lit as one soft surface. (Round 2: each of
        // the three lower, so tufts no longer glow as even soft masses; the
        // leaves' own shade is `shade`, below.)
        ("material.grass.lawn.glow", F32(0.9)),
        ("material.grass.lawn.root_dark", F32(0.2)),
        ("material.grass.lawn.soft", F32(0.2)),
        ("material.grass.ao", F32(0.35)),
        // Density and coverage (step 5): the blades run to the whole of the
        // distance below (37 m at High, from 18 m), shrinking away over its
        // second half, and each distance band is planned by the blades in
        // view, so the near grass keeps twice the blades. Under half the
        // tier's blades, three segments along a near one: at most 498,400
        // triangles at High, from any camera.
        ("material.grass.lawn.reach", F32(1.0)),
        ("material.grass.lawn.fade", F32(0.5)),
        ("material.grass.fill", F32(1.3)),
        // The sun's highlight on the blades: the field's own default (the
        // Gothic recipe dims it).
        ("material.grass.specular", F32(1.0)),
        ("material.grass.distance", F32(0.6)),
        ("material.grass.density", F32(1.0)),
        ("material.grass.blades", F32(0.445)),
        ("material.grass.segments", F32(0.4)),
        // Ground cover (step 6): weeds in crowded clusters, a share of them
        // tall plants in stem; height and lean uneven in patches; the far
        // sward's grain calmed.
        ("material.grass.lawn.weeds", F32(0.45)),
        ("material.grass.lawn.tall", F32(0.4)),
        ("material.grass.lawn.uneven", F32(0.25)),
        ("material.grass.lawn.calm", F32(0.25)),
        // A tangled sward (round 2): each tiller a few broader leaves of
        // unequal length that cross, every tuft leaning its own way, in
        // place of even fans; each leaf in its neighbours' shade, a tall
        // tuft dark inside; the weeds low mounds and rosettes in the grass;
        // the sward thin, ragged and in clumps over the soil's edges.
        ("material.grass.lawn.tangle", F32(1.0)),
        ("material.grass.lawn.shade", F32(0.8)),
        ("material.grass.lawn.low", F32(1.0)),
        ("material.grass.lawn.overgrow", F32(1.0)),
        // Plants and a mixed sward (round 3): the weeds grow as plants, big
        // crowns of overlapping leaves of every size that lift out of the
        // grass and bend back into it, in crowded clusters, each its own
        // muted green, in sight on into the middle distance; the grass is
        // thin tapered leaves among the broad ones with thin stems over
        // them, and small patches of matted dead straw. With them (above):
        // fewer weed plots, each a bigger plant, more of them in stem; a
        // little more open soil; each clump of grass its own lightness;
        // brighter lit tips, the near field as light as the reference.
        ("material.grass.lawn.plants", F32(1.0)),
        ("material.grass.lawn.mixed", F32(0.25)),
        // The carpet under the blades and past their reach.
        ("material.grass.ground", Bool(true)),
        ("material.grass.soil", Color([0.13, 0.095, 0.07])),
        // Plain bent blades (the field's own default; the voxel recipe sets it).
        ("material.grass.voxel", F32(0.0)),
    ]
}

/// A regularly cut, irrigated lawn for [`short_grass_patch`]. Short upright
/// shoots, fine blades and subtle differences between neighbouring clumps.
/// The cut removes the tall seed stems, weeds and dry thatch of a pasture.
/// The parameter list is interchangeable with [`short_grass_pasture`].
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_mown() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let mut recipe = short_grass_pasture();
    for (name, value) in &mut recipe {
        *value = match *name {
            // A close cut keeps the tips near one plane, even in a breeze.
            "material.grass.lawn.height" => F32(0.06),
            "material.grass.lawn.height_var" => F32(0.12),
            "material.grass.lawn.width" => F32(0.008),
            "material.grass.lawn.lean" => F32(0.28),
            "material.grass.lawn.curl" => F32(0.33),
            "material.grass.lawn.stiffness" => F32(0.74),
            "material.grass.lawn.clump" => F32(0.38),
            "material.grass.lawn.tuft" => F32(0.08),
            "material.grass.lawn.uneven" => F32(0.04),
            "material.grass.lawn.tangle" => F32(0.35),
            "material.grass.lawn.bare" | "material.grass.lawn.mud"
            | "material.grass.lawn.heads" | "material.grass.lawn.weeds"
            | "material.grass.lawn.tall" | "material.grass.lawn.mixed" => F32(0.0),
            // Keep the change in colour with distance gentle. A clipped
            // lawn still has young growth and older, shaded blades.
            "material.grass.lawn.root" => Color([0.075, 0.175, 0.059]),
            "material.grass.lawn.tip" => Color([0.208, 0.377, 0.143]),
            "material.grass.lawn.dryness" => F32(0.008),
            "material.grass.lawn.variation" => F32(0.18),
            "material.grass.lawn.patch_light" => F32(0.08),
            "material.grass.lawn.patch_sat" => F32(0.12),
            "material.grass.lawn.patch_hue" => F32(0.05),
            "material.grass.lawn.clump_tone" => F32(0.42),
            "material.grass.lawn.calm" => F32(0.62),
            "material.grass.lawn.pale" => F32(0.14),
            "material.grass.lawn.lee" => F32(0.32),
            // No gaps to compensate for. Concentrate the blade budget
            // close to the camera where the individual cuts are visible.
            "material.grass.fill" => F32(1.0),
            "material.grass.distance" => F32(0.45),
            _ => continue,
        };
    }
    recipe
}

/// An uncut lawn with broadleaf plants rising through the grass, seed
/// stems and patches of older growth. Even under the weed crowns the
/// ground stays covered. Apply to [`short_grass_patch`] like [`short_grass_mown`].
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_overgrown() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let mut recipe = short_grass_pasture();
    for (name, value) in &mut recipe {
        *value = match *name {
            "material.grass.lawn.bare" | "material.grass.lawn.mud" => F32(0.0),
            "material.grass.lawn.height" => F32(0.25),
            "material.grass.lawn.height_var" => F32(0.48),
            "material.grass.lawn.width" => F32(0.013),
            "material.grass.lawn.tuft" => F32(0.52),
            "material.grass.lawn.uneven" => F32(0.65),
            "material.grass.lawn.heads" => F32(0.14),
            "material.grass.lawn.dryness" => F32(0.085),
            "material.grass.lawn.mixed" => F32(0.16),
            "material.grass.lawn.glow" => F32(0.61),
            "material.grass.lawn.root" => Color([0.066, 0.171, 0.058]),
            "material.grass.lawn.tip" => Color([0.197, 0.39, 0.134]),
            // A mix of low rosettes and upright, cooler green crowns.
            "material.grass.lawn.weeds" => F32(0.81),
            "material.grass.lawn.tall" => F32(0.53),
            "material.grass.lawn.low" => F32(0.34),
            "material.grass.lawn.plants" => F32(0.78),
            "material.grass.lawn.weed" => Color([0.74, 0.81, 0.49]),
            "material.grass.fill" => F32(1.0),
            _ => continue,
        };
    }
    recipe
}

/// The short grass in the Voxel art style (`WK08`, Asset Studio column 82):
/// the same lawn patch, every blade a straight square column with a flat top
/// on a 4 cm voxel grid (evani-grass's `voxel`), a hand to a span high in
/// whole half-voxel steps, mostly short and medium blocks round fewer tall
/// stems in fuller tufts, the dark green sward showing between them; light yellow-green tops over deeper green sides, each column
/// its own shade and lighter and deeper patches clump by clump; the columns
/// thin out with distance into the module's carpet, one even green on to the
/// horizon. Every name the pasture sets is set again here (and back by the
/// pasture), so a game switches styles by setting the other list. At most
/// 2,016,000 x 0.24 triangles at High (a near or middle column is 7, a far
/// one 2): under 500,000 from any camera.
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_voxel() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Bool, Color, F32};
    let voxel = |name: &str| -> Option<evani_core::params::ParamValue> {
        Some(match name {
            "material.grass.voxel" => F32(0.04),
            "material.grass.lawn.height" => F32(0.22),
            "material.grass.lawn.height_var" => F32(0.6),
            "material.grass.lawn.width" => F32(0.04),
            "material.grass.lawn.density" => F32(300.0),
            "material.grass.lawn.lean" => F32(0.0),
            "material.grass.lawn.curl" => F32(0.0),
            "material.grass.lawn.stiffness" => F32(1.0),
            // Light yellow-green tops, deeper green feet, a dark green sward
            // between the columns.
            "material.grass.lawn.root" => Color([0.045, 0.13, 0.014]),
            "material.grass.lawn.tip" => Color([0.15, 0.34, 0.021]),
            "material.grass.lawn.dry" => Color([0.36, 0.44, 0.06]),
            "material.grass.lawn.dryness" => F32(0.05),
            "material.grass.lawn.variation" => F32(0.55),
            "material.grass.lawn.clump" => F32(0.9),
            "material.grass.lawn.tuft" => F32(0.0),
            "material.grass.lawn.bare" => F32(0.0),
            "material.grass.lawn.soil" => Color([0.02, 0.052, 0.009]),
            "material.grass.lawn.mud" => F32(0.0),
            "material.grass.lawn.heads" => F32(0.0),
            "material.grass.lawn.droop" => F32(0.0),
            "material.grass.lawn.fine" => F32(0.0),
            "material.grass.lawn.sheen" => F32(0.0),
            "material.grass.lawn.pale" => F32(0.0),
            "material.grass.lawn.blend" => F32(0.0),
            "material.grass.lawn.tip_light" => F32(0.0),
            "material.grass.lawn.dry_tips" => F32(0.0),
            "material.grass.lawn.mottle" => F32(0.0),
            // Lighter and deeper patches, clump by clump.
            "material.grass.lawn.patch_light" => F32(0.5),
            "material.grass.lawn.patch_sat" => F32(0.2),
            "material.grass.lawn.patch_hue" => F32(0.1),
            "material.grass.lawn.clump_tone" => F32(1.0),
            "material.grass.lawn.lee" => F32(0.0),
            "material.grass.lawn.glow" => F32(0.0),
            "material.grass.lawn.root_dark" => F32(0.0),
            "material.grass.lawn.soft" => F32(0.0),
            "material.grass.ao" => F32(0.55),
            "material.grass.lawn.reach" => F32(1.0),
            "material.grass.lawn.fade" => F32(0.5),
            "material.grass.fill" => F32(1.3),
            "material.grass.distance" => F32(1.25),
            "material.grass.density" => F32(1.0),
            // A column is 7 triangles in the 9 vertices of a near or middle
            // bucket's strip, so every segment is kept and the blades cut.
            "material.grass.blades" => F32(0.24),
            "material.grass.segments" => F32(1.0),
            "material.grass.lawn.weeds" => F32(0.0),
            "material.grass.lawn.tall" => F32(0.0),
            "material.grass.lawn.uneven" => F32(0.3),
            "material.grass.lawn.calm" => F32(0.0),
            "material.grass.lawn.tangle" => F32(0.0),
            "material.grass.lawn.shade" => F32(0.0),
            "material.grass.lawn.low" => F32(0.0),
            "material.grass.lawn.overgrow" => F32(0.0),
            "material.grass.lawn.plants" => F32(0.0),
            "material.grass.lawn.mixed" => F32(0.0),
            "material.grass.ground" => Bool(true),
            "material.grass.soil" => Color([0.02, 0.052, 0.009]),
            _ => return None,
        })
    };
    short_grass_pasture().into_iter().map(|(name, v)| (name, voxel(name).unwrap_or(v))).collect()
}

/// The short grass in the Gothic Hand-Drawn art style (`WK16`, Evani.commons
/// column 182): the same lawn patch drawn in ink and wash. A level field of
/// short grass in one cold slate blue-grey, no green at all: broad,
/// strap-like leaves a span high that sweep up out of small tufts and arch
/// over, each tuft leaning its own way, a near-black blue in the sward's
/// depths and a pale slate on the lit curve of each leaf; the same grass
/// lighter and darker in soft swathes a few strides across, as brush washes,
/// and clump against clump; on into the distance it thins into the module's
/// carpet in the same slate, one even streaked grey. No weeds, no seed
/// heads, no bare soil, no straw and no glow through a leaf (a drawing's
/// leaves are opaque). Every name the pasture sets is set again here, so a
/// game switches styles by setting the other list. The same blade budget as
/// the pasture (three segments along a near blade): at most 498,400
/// triangles at High from any camera, drawn on the GPU by evani-grass.
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_gothic() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Bool, Color, F32};
    let gothic = |name: &str| -> Option<evani_core::params::ParamValue> {
        Some(match name {
            // Broad leaves a pen draws as straps, a span high and of uneven
            // height, rising out of tufts and arching over at the tip.
            "material.grass.lawn.height" => F32(0.17),
            "material.grass.lawn.height_var" => F32(0.5),
            "material.grass.lawn.width" => F32(0.024),
            "material.grass.lawn.density" => F32(1100.0),
            "material.grass.lawn.lean" => F32(0.55),
            "material.grass.lawn.curl" => F32(1.6),
            "material.grass.lawn.stiffness" => F32(0.45),
            "material.grass.lawn.droop" => F32(0.45),
            "material.grass.lawn.clump" => F32(0.85),
            "material.grass.lawn.tuft" => F32(0.45),
            "material.grass.lawn.uneven" => F32(0.45),
            // Ink and wash: a near-black blue foot, a slate leaf, a paler
            // cold slate where the light catches it; the soil under the
            // sward the depths' own dark slate (never brown).
            "material.grass.lawn.root" => Color([0.075, 0.082, 0.094]),
            "material.grass.lawn.tip" => Color([0.17, 0.185, 0.2]),
            "material.grass.lawn.dry" => Color([0.22, 0.235, 0.25]),
            "material.grass.lawn.dryness" => F32(0.08),
            "material.grass.lawn.soil" => Color([0.08, 0.088, 0.1]),
            "material.grass.lawn.bare" => F32(0.0),
            "material.grass.lawn.mud" => F32(0.0),
            "material.grass.lawn.heads" => F32(0.0),
            "material.grass.lawn.fine" => F32(0.0),
            // Lightness changes only, never hue: no green, no straw; the far
            // sward lighter and softer at its low angle, as a wash fades.
            "material.grass.lawn.variation" => F32(0.2),
            "material.grass.lawn.sheen" => F32(0.45),
            "material.grass.lawn.pale" => F32(0.0),
            "material.grass.lawn.blend" => F32(0.0),
            "material.grass.lawn.tip_light" => F32(0.0),
            "material.grass.lawn.dry_tips" => F32(0.0),
            "material.grass.lawn.weed" => Color([1.0, 1.0, 1.0]),
            "material.grass.lawn.mottle" => F32(0.0),
            // Soft lighter and darker swathes, as brush washes, and clump
            // against clump.
            "material.grass.lawn.patch_light" => F32(0.75),
            "material.grass.lawn.patch_sat" => F32(0.0),
            "material.grass.lawn.patch_hue" => F32(0.0),
            "material.grass.lawn.clump_tone" => F32(0.8),
            "material.grass.lawn.lee" => F32(0.6),
            // A drawing's shade: opaque leaves (no glow), a dark foot, each
            // leaf its own light.
            "material.grass.lawn.glow" => F32(0.0),
            "material.grass.lawn.root_dark" => F32(0.35),
            "material.grass.lawn.soft" => F32(0.1),
            "material.grass.ao" => F32(0.5),
            // The far field calm: one even streaked grey, no shimmer. The
            // blades run on to 0.85 of the tier's distance (about 53 m at
            // High: past the top of the cover view) at full size nearly to
            // the end, each distance band planned exactly full (over full,
            // the far bands ran out of blades and left bare rings and
            // patches); the sun's highlight dimmed to a pale sheen.
            "material.grass.lawn.calm" => F32(0.8),
            "material.grass.lawn.reach" => F32(1.0),
            "material.grass.lawn.fade" => F32(0.95),
            "material.grass.distance" => F32(0.85),
            "material.grass.fill" => F32(1.0),
            "material.grass.specular" => F32(0.4),
            "material.grass.lawn.weeds" => F32(0.0),
            "material.grass.lawn.tall" => F32(0.0),
            "material.grass.lawn.tangle" => F32(0.0),
            "material.grass.lawn.shade" => F32(0.0),
            "material.grass.lawn.low" => F32(0.0),
            "material.grass.lawn.overgrow" => F32(0.0),
            "material.grass.lawn.plants" => F32(0.0),
            "material.grass.lawn.mixed" => F32(0.0),
            "material.grass.ground" => Bool(true),
            "material.grass.soil" => Color([0.085, 0.095, 0.11]),
            _ => return None,
        })
    };
    short_grass_pasture().into_iter().map(|(name, v)| (name, gothic(name).unwrap_or(v))).collect()
}

/// The short grass's recipe for art style `style`: Voxel's ([`VOXEL`]),
/// Gothic Hand-Drawn's ([`SHORT_GRASS_GOTHIC`]) or else the pasture
/// (Realism, and the fallback for every other style).
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_recipe(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    match style {
        VOXEL => short_grass_voxel(),
        SHORT_GRASS_GOTHIC => short_grass_gothic(),
        _ => short_grass_pasture(),
    }
}

/// The short grass's patch for evani-grass: a square of the lawn kind `half`
/// metres each way round `centre` (plan x, z) on level ground at `ground_y`,
/// thinning out to bare ground over its outer twentieth. A game hands it to
/// `Grass::add_patch`; with [`short_grass_pasture`] set it is the pasture.
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_patch(centre: [f32; 2], half: f32, ground_y: f32) -> evani_grass::Patch {
    let h = half.max(1.0);
    evani_grass::Patch::new(evani_grass::Kind::Lawn, [centre[0] - h, centre[1] - h], [centre[0] + h, centre[1] + h]).at(ground_y).feather((h * 0.05).clamp(0.5, 8.0))
}

/// The long grass as an uncut summer meadow, its photoreal recipe
/// (Evani.commons column 152): the meadow kind's own live params
/// (`material.grass.meadow.*`), by name. A dense stand of knee-high grass:
/// long, fairly broad leaves that lean and arc over, clump by clump, standing
/// taller and leaning one way in swathes a few strides across with shorter
/// growth between them; a fresh mid green, deep and dark at the foot, lighter
/// and yellower at the lit tips, the same grass a little lighter and darker
/// swathe by swathe, in broad lit swathes with darker lanes between them
/// lying across the wind and receding in bands (round 2); about one stalk in
/// ten stands over the leaves carrying a loose, nodding, straw-green panicle
/// that catches the sun (not a wheat-like ear); hardly a dry leaf, no weeds,
/// no flowers and no bare soil. The blades run to the whole of the field's
/// reach and shrink away over its last half into the module's carpet. A game sets them once in its param registry and hands
/// evani-grass [`long_grass_patch`]; the kind's defaults are untouched.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_meadow() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    vec![
        // Knee-high, of every height, broad enough to read as leaves from a
        // standing eye, dense.
        ("material.grass.meadow.height", F32(0.55)),
        ("material.grass.meadow.height_var", F32(0.5)),
        ("material.grass.meadow.width", F32(0.02)),
        ("material.grass.meadow.density", F32(650.0)),
        // Leaning and arcing over, the long leaves sagging at the tip, each
        // clump one way.
        ("material.grass.meadow.lean", F32(0.45)),
        ("material.grass.meadow.curl", F32(1.1)),
        ("material.grass.meadow.droop", F32(0.55)),
        ("material.grass.meadow.clump", F32(0.8)),
        // Swathes: taller here, shorter there, each leaning its own way.
        ("material.grass.meadow.uneven", F32(0.9)),
        // A fresh mid green from a deep foot to a lighter tip; the dry colour
        // is the seed heads' pale straw gold (hardly a leaf is dry).
        ("material.grass.meadow.root", Color([0.02, 0.045, 0.016])),
        ("material.grass.meadow.tip", Color([0.135, 0.23, 0.08])),
        ("material.grass.meadow.dry", Color([0.62, 0.52, 0.22])),
        ("material.grass.meadow.dryness", F32(0.05)),
        ("material.grass.meadow.variation", F32(0.6)),
        // The same grass lighter and darker swathe by swathe and clump by
        // clump.
        ("material.grass.meadow.patch_light", F32(1.0)),
        ("material.grass.meadow.clump_tone", F32(0.6)),
        // Broad lit swathes with darker lanes between them, lying across
        // the wind a few strides apart, receding in bands.
        ("material.grass.meadow.swathe", F32(1.0)),
        ("material.grass.meadow.swathe_size", F32(3.5)),
        // Seed heads on about one stalk in ten, spread evenly: loose nodding
        // panicles three centimetres across (the ear width with no ear
        // length), not wheat-like ears.
        ("material.grass.meadow.heads", F32(0.1)),
        ("material.grass.meadow.ear_width", F32(0.03)),
        // Light: a darker foot, a little less of the sun glowing through
        // (so the lit leaves stay green, not lime), a faint lighter far field.
        ("material.grass.meadow.root_dark", F32(0.2)),
        ("material.grass.meadow.glow", F32(0.9)),
        ("material.grass.meadow.sheen", F32(0.05)),
        ("material.grass.meadow.pale", F32(0.1)),
        // The blades run to the field's whole reach and shrink away over its
        // last two fifths.
        ("material.grass.meadow.reach", F32(1.0)),
        ("material.grass.meadow.fade", F32(0.45)),
        // The far field one soft, streaked surface.
        ("material.grass.meadow.calm", F32(0.7)),
        ("material.grass.meadow.soft", F32(0.3)),
    ]
}

/// The field-wide grass params the long grass's recipe needs
/// (`material.grass.*`, shared by every kind in a field): the blades drawn to
/// 0.85 of the tier's distance (53 m at High, the near band to 11 m), each
/// distance band planned full by the blades in view, 0.36 of the tier's
/// blades with half its segments (four along a near blade, two and one
/// further off): at most 489,600 triangles at High, from any camera; deep
/// shade in the sward; the carpet under the blades and past their reach.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_field() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Bool, F32};
    vec![
        ("material.grass.distance", F32(0.85)),
        ("material.grass.density", F32(1.0)),
        ("material.grass.blades", F32(0.36)),
        ("material.grass.segments", F32(0.5)),
        ("material.grass.fill", F32(1.0)),
        ("material.grass.ao", F32(0.4)),
        // Glossy long leaves catching the sun.
        ("material.grass.specular", F32(1.6)),
        // Gust waves rolling away from the eye.
        ("material.grass.wind.direction", F32(265.0)),
        ("material.grass.wind.gust", F32(1.6)),
        ("material.grass.wind.gust_scale", F32(9.0)),
        ("material.grass.ground", Bool(true)),
        // Plain bent blades (the field's own default; a voxel recipe sets it).
        ("material.grass.voxel", F32(0.0)),
    ]
}

/// The long grass in the Gothic Hand-Drawn art style (`WK16`, Evani.commons
/// column 191): the meadow kind's own live params, by name. The same uncut
/// field drawn in ink and wash: a cold blue-grey from a near-black foot to a
/// pale slate edge, no green at all; long, broad, strap-like leaves that
/// sweep up and arc over, clump by clump, leaning one way in streaked
/// swathes; nearly half the stalks standing clear of the leaves with a long,
/// pale, almost white seed head that catches the light. Lighter and darker
/// swathes run across the field as brush strokes; the far field is one
/// soft, streaked grey. No weeds, flowers or soil. A game sets them once and
/// hands evani-grass [`long_grass_patch`]; the kind's defaults are untouched.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_gothic() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    vec![
        // Knee-high and of every height; broad leaves a pen draws as
        // straps, a little less dense so each reads on its own.
        ("material.grass.meadow.height", F32(0.62)),
        ("material.grass.meadow.height_var", F32(0.45)),
        ("material.grass.meadow.width", F32(0.04)),
        ("material.grass.meadow.density", F32(340.0)),
        // Sweeping up and arcing over, sagging at the tip; each clump leans
        // its own way and the swathes lean together.
        ("material.grass.meadow.lean", F32(0.5)),
        ("material.grass.meadow.curl", F32(1.25)),
        ("material.grass.meadow.droop", F32(0.6)),
        ("material.grass.meadow.stiffness", F32(0.3)),
        ("material.grass.meadow.clump", F32(0.85)),
        ("material.grass.meadow.uneven", F32(0.85)),
        // Ink and wash: a near-black blue foot, a slate leaf, the seed heads
        // (the dry colour) a pale cold white. Hardly a dry leaf.
        ("material.grass.meadow.root", Color([0.035, 0.04, 0.05])),
        ("material.grass.meadow.tip", Color([0.09, 0.1, 0.12])),
        ("material.grass.meadow.dry", Color([0.46, 0.49, 0.54])),
        ("material.grass.meadow.soil", Color([0.05, 0.055, 0.065])),
        ("material.grass.meadow.dryness", F32(0.03)),
        ("material.grass.meadow.dry_tips", F32(0.0)),
        // Lightness changes only, never hue: no green, no straw.
        ("material.grass.meadow.variation", F32(0.35)),
        ("material.grass.meadow.patch_sat", F32(0.0)),
        ("material.grass.meadow.patch_hue", F32(0.0)),
        ("material.grass.meadow.mottle", F32(0.0)),
        // Swathes of the same grass lighter and darker, as brush strokes,
        // and clump against clump.
        ("material.grass.meadow.patch_light", F32(0.8)),
        ("material.grass.meadow.clump_tone", F32(0.6)),
        // Long pale seed heads on nearly half the stalks.
        ("material.grass.meadow.heads", F32(0.3)),
        // A wash drawing's shade: the sward's depths a dark slate, never black
        // (the field-wide occlusion is lighter too, [`long_grass_field_for`]);
        // no glow through a leaf (a drawing's leaves are opaque, and the
        // module's glow is green); the far field calm, one soft grey.
        ("material.grass.meadow.root_dark", F32(0.1)),
        ("material.grass.meadow.glow", F32(0.0)),
        ("material.grass.meadow.sheen", F32(0.1)),
        ("material.grass.meadow.pale", F32(0.0)),
        ("material.grass.meadow.calm", F32(0.6)),
        // The blades run to the field's whole reach and shrink away over its
        // last two fifths into the carpet.
        ("material.grass.meadow.reach", F32(1.0)),
        ("material.grass.meadow.fade", F32(0.6)),
    ]
}

/// The meadow kind's own params for art style `style`: Gothic Hand-Drawn's
/// ([`long_grass_gothic`]) or Cinematic Realism's ([`long_grass_meadow`]),
/// which every other style falls back to.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_kind(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    if style == GOTHIC { long_grass_gothic() } else { long_grass_meadow() }
}

/// The field-wide grass params the long grass needs in art style `style`:
/// [`long_grass_field`], with Gothic Hand-Drawn's lighter occlusion deep in
/// the sward (a wash drawing's shade is slate, not black), its matt leaves
/// (the module's own sun highlight, not the photoreal meadow's gloss) and the
/// module's own wind (the photoreal meadow's round-2 gusts are its own).
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_field_for(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    let mut f = long_grass_field();
    if style == GOTHIC {
        let own = [("material.grass.ao", 0.25), ("material.grass.specular", 1.0), ("material.grass.wind.direction", 35.0), ("material.grass.wind.gust", 0.9), ("material.grass.wind.gust_scale", 16.0)];
        for (n, v) in &mut f {
            if let Some((_, x)) = own.iter().find(|(m, _)| m == n) {
                *v = evani_core::params::ParamValue::F32(*x);
            }
        }
    }
    f
}

/// The long grass's recipe for art style `style`: the meadow's own params
/// ([`long_grass_kind`]) and then the field-wide ones
/// ([`long_grass_field_for`]). Gothic Hand-Drawn has its own kind params; every
/// other style falls back to Cinematic Realism's.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_recipe(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    let mut r = long_grass_kind(style);
    r.extend(long_grass_field_for(style));
    r
}

/// The long grass's patch for evani-grass: a square of the meadow kind
/// `half` metres each way round `centre` (plan x, z) on level ground at
/// `ground_y`, thinning out to bare ground over its outer twentieth. A game
/// hands it to `Grass::add_patch`; with [`long_grass_recipe`] set it is the
/// uncut meadow.
#[cfg(feature = "vegetation-long-grass")]
pub fn long_grass_patch(centre: [f32; 2], half: f32, ground_y: f32) -> evani_grass::Patch {
    let h = half.max(1.0);
    evani_grass::Patch::new(evani_grass::Kind::Meadow, [centre[0] - h, centre[1] - h], [centre[0] + h, centre[1] + h]).at(ground_y).feather((h * 0.05).clamp(0.5, 8.0))
}

/// The evani-grass blades a library terrain wears over its turf (procedural
/// realism round 8: real blades from the existing grass module, no new
/// grass shader): for the flat field (`terrain-flat-terrain`), a lawn patch
/// over the whole top of a plot `size` metres square placed at `at`, its
/// ground the turf's middle height (the soil depth `edge`, half the gentle
/// `bumps` and the fine lumps), so most blades stand clear of the turf (a
/// few sink into a bump, a few stand a little proud in a hollow), ending at
/// the plot's edge, at a third of the lawn's density, so the turf's dry and
/// worn patches show between the blades (at full density the blades hid
/// them and read as a golf green).
/// A game adds it to evani-grass's `Grass` resource beside the placed field;
/// the Material library does the same. `None` for any other asset (the
/// rolling hills wait for blades that follow the ground: CORE_REQUESTS
/// `grass-heightfield`).
/// The evani-grass blades the rolling hills wear (round 9, CORE_REQUESTS
/// `grass-heightfield`): a lawn patch over the plot placed at `at`, its
/// ground the hills' own top surface from their live params in `reg`
/// (`procedural.terrain.rolling_hills.*`), so the blades stand on the
/// slopes. A game adds it with `Grass::add_patch_on(patch, n, &heights)`
/// beside the placed hills; the Material library does the same.
#[cfg(all(feature = "host-grass", feature = "terrain-rolling-hills"))]
pub fn hills_grass(reg: &evani_core::params::ParamRegistry, at: [f32; 3]) -> (evani_grass::Patch, usize, Vec<f32>) {
    hills_grass_placed(reg, at, 0.0, 1.0)
}

/// [`hills_grass`] for hills placed turned `turn` degrees about y and scaled
/// `scale` (a community scene's block): the lawn on the largest square,
/// square to the world axes, that lies on the turned plot (all of it at a
/// quarter turn; [`crate::terrain::hills_placed_ground`]), its ground the
/// drawn hills under each point. The grid is the plot's own, at most
/// evani-grass's 129 a side (a finer plot's ground is sampled at 129).
#[cfg(all(feature = "host-grass", feature = "terrain-rolling-hills"))]
pub fn hills_grass_placed(reg: &evani_core::params::ParamRegistry, at: [f32; 3], turn: f32, scale: f32) -> (evani_grass::Patch, usize, Vec<f32>) {
    let a = crate::terrain::RollingHills;
    let specs = evani_procedural::Registry::specs(&a);
    let v = Values::read(reg, &a.info().prefix(), &specs);
    let (side, n, h) = crate::terrain::hills_placed_ground(&v, v.f("seed").max(0.0) as u64, turn, scale, GRASS_GRID_MAX);
    let half = side * 0.5;
    let patch = evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] - half, at[2] - half], [at[0] + half, at[2] + half]).feather(0.06).density(0.6);
    (patch, n, h.iter().map(|y| y + at[1] + 0.02).collect())
}

/// The finest height grid evani-grass takes (`Grass::add_patch_on`).
pub const GRASS_GRID_MAX: usize = 129;

#[cfg(feature = "host-grass")]
pub fn turf_grass(feature: &str, size: f32, edge: f32, bumps: f32, at: [f32; 3]) -> Option<evani_grass::Patch> {
    let h = size.max(0.1) * 0.5;
    match feature {
        "terrain-flat-terrain" => Some(evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] - h, at[2] - h], [at[0] + h, at[2] + h]).at(at[1] + edge.max(0.0) + bumps.max(0.0) * 0.5 + 0.03).feather(0.06).density(0.8)),
        _ => None,
    }
}

/// The ocean waves' photoreal recipe (Evani.commons column 144): the
/// spectral sea as open ocean under a clear mid-morning sky, not the storm.
/// A young, moderate wind sea (a fresh breeze over a short fetch: crests some
/// 10-30 m apart, sharp, short-crested) crossing a smaller swell at an angle,
/// with fine ripples riding on both, drawn by the field sea's wave textures;
/// no whitecaps, foam, streaks, spray or breaking crests; deep, clear
/// blue-teal water that is darkest in the troughs and glows a little
/// green-teal where the light comes through a crest; sun glints and far
/// glitter on the crests' sun side, a clear sky (bright at the horizon, deep
/// blue overhead) mirrored in every slope, so the ripples read. The sea's own
/// live params (`material.nature.water.*`) and its sky's
/// (`material.nature.sky.*`), by name; a game sets them once in its param
/// registry and hands the sea its [`ocean_waves_sea`]. The storm preset (the
/// Material library's Storm sea) is untouched.
#[cfg(feature = "water-ocean-waves")]
pub fn ocean_waves_photoreal() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    vec![
        // The waves: a young wind sea crossing a smaller swell at an angle,
        // crests squeezed sharp on the field sea's mesh.
        ("material.nature.water.wave_field", F32(1.0)),
        ("material.nature.water.wind_speed", F32(12.0)),
        // (The wind sea and the swell within about 20 degrees of each other:
        // further apart they crossed in diagonal streaks, not rows of waves.)
        ("material.nature.water.wind_direction", F32(84.0)),
        ("material.nature.water.fetch", F32(8.0)),
        ("material.nature.water.wave_height", F32(1.0)),
        ("material.nature.water.sea_swell", F32(0.45)),
        ("material.nature.water.sea_swell_direction", F32(104.0)),
        ("material.nature.water.mid_waves", F32(1.2)),
        // (1 is the choppiness param's top; the 1.2 set before was clamped
        // to it.)
        ("material.nature.water.choppiness", F32(1.0)),
        ("material.nature.water.sea_depth", F32(200.0)),
        ("material.nature.water.wave_speed", F32(1.0)),
        // No white water: no whitecaps, foam, streaks, spindrift or breaking.
        ("material.nature.water.whitecap_amount", F32(0.0)),
        ("material.nature.water.whitecap_threshold", F32(1.0)),
        ("material.nature.water.foam", F32(0.0)),
        ("material.nature.water.foam_linger", F32(0.0)),
        ("material.nature.water.foam_streaks", F32(0.0)),
        ("material.nature.water.spindrift", F32(0.0)),
        ("material.nature.water.breaking", F32(0.0)),
        ("material.nature.water.spray", F32(0.0)),
        ("material.nature.water.beach_slope", F32(0.0)),
        // The water: deep and clear, a deep dark teal body, a green-teal glow
        // through crests.
        ("material.nature.water.deep_color", Color([0.5, 0.85, 0.8])),
        ("material.nature.water.clarity", F32(1.0)),
        // (A blue-teal body, a little lighter: with the sky now showing as
        // thin bright ripple lines, not broad pale patches, the water between
        // them is the body's own colour.)
        ("material.nature.water.scatter_color", Color([0.004, 0.025, 0.021])),
        ("material.nature.water.sss_color", Color([0.05, 0.6, 0.5])),
        ("material.nature.water.sss_strength", F32(1.3)),
        ("material.nature.water.caustics", F32(1.0)),
        // The surface: glassy, sharp glints, far glitter, a strong reflection
        // of a deep blue clear sky.
        ("material.nature.water.roughness", F32(0.02)),
        ("material.nature.water.reflection", F32(0.7)),
        ("material.nature.water.glint", F32(1.0)),
        ("material.nature.water.glitter", F32(0.8)),
        ("material.nature.water.refraction", F32(1.0)),
        // Hard capillary ripple edges with pinpoint glints along them, and
        // the light net showing through the near water.
        ("material.nature.water.fine_ripples", F32(1.0)),
        // The clear sky it reflects, as given (not the game's background).
        ("material.nature.sky.match_background", F32(0.0)),
        ("material.nature.sky.horizon", Color([0.38, 0.59, 0.9])),
        ("material.nature.sky.zenith", Color([0.06, 0.16, 0.42])),
    ]
}

/// Set [`ocean_waves_photoreal`] in `reg`; the names it could not set (a
/// param this build doesn't register, or one of another kind).
#[cfg(feature = "water-ocean-waves")]
pub fn apply_ocean_waves_photoreal(reg: &mut evani_core::params::ParamRegistry) -> Vec<&'static str> {
    let mut missing = Vec::new();
    for (name, v) in ocean_waves_photoreal() {
        let ok = reg.id(name).is_some_and(|id| reg.set(id, v).is_ok());
        if !ok {
            missing.push(name);
        }
    }
    missing
}

/// The ocean waves' sea for the spectral sea's pass: open water at `level`,
/// `half` metres each way round `centre` (plan x, z). A game puts it in the
/// `SeaSurfaces` resource.
#[cfg(feature = "water-ocean-waves")]
pub fn ocean_waves_sea(level: f32, centre: [f32; 2], half: f32) -> evani_material_nature::sea::Sea {
    evani_material_nature::sea::Sea::new(level, centre, half.max(1.0))
}

#[cfg(feature = "vegetation-short-grass")]
#[path = "lawns.rs"]
mod lawns;
#[cfg(feature = "vegetation-short-grass")]
pub use lawns::{LAWN_COUNT, lawn_camera_lift, lawn_name, lawn_recipe};

#[cfg(all(test, feature = "vegetation-short-grass"))]
#[path = "lawn_tests.rs"]
mod lawn_tests;
