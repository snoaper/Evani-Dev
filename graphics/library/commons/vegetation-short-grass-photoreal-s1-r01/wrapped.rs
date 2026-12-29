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
/// pasture) and Voxel (`WK08`, [`short_grass_voxel`]).
pub const SHORT_GRASS_STYLES: &[&str] = &[evani_procedural::style::REALISM, VOXEL];

/// The Voxel art style's id (kits/evani-kit-material-view/data/styles.json).
pub const VOXEL: &str = "WK08";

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
    _r.add(Box::new(Wrapped(AssetInfo::gpu("vegetation", "long-grass", "Long grass", "grass", GRASS))));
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

/// The short grass's photoreal recipe (Evani.commons column 100, after
/// Asset Studio column 68's grazed pasture): the lawn kind's own live params
/// (`material.grass.lawn.*`) and the field-wide ones it needs, by name. A
/// level field of short, fine grass and nothing else, as its locked reference
/// shows it (subject-only framing: no weeds, flowers, seed heads or bare
/// soil): thin blades a hand high, dense and a little clumped, leaning and
/// arching every way, a fresh vivid yellow-green with lighter lit tips and
/// shade at their feet, in soft lighter and darker patches; near the eye
/// single blades, in the middle distance fine tufts, far off one even green
/// lit lighter at the low angle. The blades are evani-grass's plain ones
/// (`fine` 0: the fine sward's carpet, its tussocks, weeds and straw are
/// off), over the module's carpet in the sward's own green, out to the
/// tier's whole distance. A game sets them once in its param registry
/// (after any studio preset of its own, which may set the reach and the
/// carpet) and hands evani-grass [`short_grass_patch`]; the mown lawn is the
/// kind's defaults, untouched. The name is kept from the pasture it replaced,
/// as every caller (the Voxel recipe, `linked::recipe`) uses it.
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_pasture() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Bool, Color, F32};
    vec![
        // Thin blades a hand high, of uneven height, leaning and arching
        // every way, springy.
        ("material.grass.lawn.height", F32(0.09)),
        ("material.grass.lawn.height_var", F32(0.4)),
        ("material.grass.lawn.width", F32(0.005)),
        ("material.grass.lawn.density", F32(3000.0)),
        ("material.grass.lawn.lean", F32(0.5)),
        ("material.grass.lawn.curl", F32(0.6)),
        ("material.grass.lawn.stiffness", F32(0.5)),
        // A fresh, vivid yellow-green (the reference's hue, about 83
        // degrees), deeper at the foot; hardly any dry blades.
        ("material.grass.lawn.root", Color([0.05, 0.12, 0.018])),
        ("material.grass.lawn.tip", Color([0.15, 0.29, 0.04])),
        ("material.grass.lawn.dry", Color([0.2, 0.26, 0.06])),
        ("material.grass.lawn.dryness", F32(0.04)),
        ("material.grass.lawn.variation", F32(0.35)),
        ("material.grass.lawn.clump", F32(0.5)),
        // An even sward: no tussocks, no open soil, no mud, no seed heads.
        ("material.grass.lawn.tuft", F32(0.0)),
        ("material.grass.lawn.bare", F32(0.0)),
        ("material.grass.lawn.soil", Color([0.15, 0.105, 0.07])),
        ("material.grass.lawn.mud", F32(0.0)),
        ("material.grass.lawn.heads", F32(0.0)),
        ("material.grass.lawn.droop", F32(0.1)),
        // The plain blades and carpet (the fine sward's tillers, matted
        // undergrowth and straw are off).
        ("material.grass.lawn.fine", F32(0.0)),
        // Far off, lit lighter at the low angle and as green as near.
        ("material.grass.lawn.sheen", F32(0.7)),
        ("material.grass.lawn.pale", F32(0.0)),
        // Each blade half its own root-to-tip green, half the ground's, its
        // lit tip lighter; no straw tips.
        ("material.grass.lawn.blend", F32(0.5)),
        ("material.grass.lawn.tip_light", F32(0.35)),
        ("material.grass.lawn.dry_tips", F32(0.0)),
        ("material.grass.lawn.weed", Color([0.55, 0.62, 0.7])),
        // Soft lighter and darker patches, clump by clump (no blotches).
        ("material.grass.lawn.mottle", F32(0.0)),
        ("material.grass.lawn.patch_light", F32(0.35)),
        ("material.grass.lawn.patch_sat", F32(0.25)),
        ("material.grass.lawn.patch_hue", F32(0.1)),
        ("material.grass.lawn.clump_tone", F32(0.5)),
        ("material.grass.lawn.lee", F32(0.9)),
        // Sun through the blades, shade at their feet, a light occlusion
        // (the carpet between them stays the sward's green, not a dark gap).
        ("material.grass.lawn.glow", F32(0.9)),
        ("material.grass.lawn.root_dark", F32(0.4)),
        ("material.grass.lawn.soft", F32(0.2)),
        ("material.grass.ao", F32(0.3)),
        // Density and coverage: the blades run to the tier's whole distance
        // (62 m at High: past the top of a standing player's view 20 degrees
        // down), shrinking away over its second half. Each distance band is
        // planned a little under full (`fill` 0.85), so no band runs out of
        // blades and leaves a tile bare. 0.83 of the tier's blades, a near
        // blade two segments and a middle or far one a single one: at most
        // 498,000 triangles at High, from any camera.
        ("material.grass.lawn.reach", F32(1.0)),
        ("material.grass.lawn.fade", F32(0.5)),
        ("material.grass.fill", F32(0.85)),
        ("material.grass.distance", F32(1.0)),
        ("material.grass.density", F32(1.0)),
        ("material.grass.blades", F32(0.83)),
        ("material.grass.segments", F32(0.25)),
        // No weeds or tall plants; height and lean a little uneven in
        // patches; the far sward's grain calmed.
        ("material.grass.lawn.weeds", F32(0.0)),
        ("material.grass.lawn.tall", F32(0.0)),
        ("material.grass.lawn.uneven", F32(0.2)),
        ("material.grass.lawn.calm", F32(0.25)),
        // The fine sward's tangle, leaf shade, low weeds, overgrown soil,
        // weed plants and dead straw: all off.
        ("material.grass.lawn.tangle", F32(0.0)),
        ("material.grass.lawn.shade", F32(0.0)),
        ("material.grass.lawn.low", F32(0.0)),
        ("material.grass.lawn.overgrow", F32(0.0)),
        ("material.grass.lawn.plants", F32(0.0)),
        ("material.grass.lawn.mixed", F32(0.0)),
        // The carpet under the blades and past their reach.
        ("material.grass.ground", Bool(true)),
        ("material.grass.soil", Color([0.13, 0.095, 0.07])),
        // Plain bent blades (the field's own default; the voxel recipe sets it).
        ("material.grass.voxel", F32(0.0)),
    ]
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
            "material.grass.lawn.height" => F32(0.17),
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

/// The short grass's recipe for art style `style`: Voxel's ([`VOXEL`]) or
/// else the pasture (Realism, and the fallback for every other style).
#[cfg(feature = "vegetation-short-grass")]
pub fn short_grass_recipe(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    if style == VOXEL { short_grass_voxel() } else { short_grass_pasture() }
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
