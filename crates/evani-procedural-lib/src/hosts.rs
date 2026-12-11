//! Which engine module draws an asset, and installing it the way a game does.
//!
//! Most library assets are CPU meshes a host places. Some are drawn by an
//! engine module instead: the wrapped entries ([`crate::wrapped`], path
//! `Gpu { host, .. }`: the sky dome, grass, wheat, water, glass) and the parts
//! of a module that the registry carries only a CPU stand-in for (the sun and
//! moon discs, which the sky dome's `sky-discs` part draws; their registry
//! mesh is the library's old placeholder). A viewer or render service that
//! only places CPU meshes draws nothing for the first kind and the
//! placeholder for the second (2026-11-13, Evani.commons' server check of
//! the sun and moon discs: two flat brown discs instead of the golden-hour
//! sky the round was scored on). [`module_drawn`] names them for a build;
//! [`install`] installs the modules this crate can install for a host
//! (feature `host-sky` today), started with the asset's own photoreal recipe.
//!
//! [`RENDERABLE_HOSTS`] is the list of hosts the Evani.commons render app can
//! draw at this engine version: `cargo xtask commons export` reads it at a
//! round's engine commit and refuses a module-drawn asset whose host isn't
//! in it, so a package is never judged on a placeholder.

use evani_procedural::{Path, Registry};

/// The hosts an Evani.commons render app built from this engine draws (the
/// `host` of a wrapped asset's `Path::Gpu`, or of a [`MODULE_PARTS`] entry).
/// Keep it on one line: `cargo xtask commons export` reads it from the
/// engine commit's source.
pub const RENDERABLE_HOSTS: &[&str] = &["sky"];

/// The hosts whose module the render app leaves out of its picture without
/// the asset (`kit.proc_field.subject_off` 1), as if it weren't installed:
/// the server finds the asset by what that picture lacks (2026-11-14: the
/// sky was in both pictures and every sky round was refused). Keep it on one
/// line: `cargo xtask commons export` reads it from the engine commit's
/// source and refuses a module-drawn asset whose host isn't in it.
pub const LEFT_OUT_HOSTS: &[&str] = &["sky"];

/// The engine modules a scene's fly build installs for the module-drawn
/// blocks it compiles in: the sky dome ([`install`]), evani-grass and the
/// nature pass (hosted by [`crate::module`]). `cargo xtask commons fly`
/// refuses a scene with a block drawn by any other module
/// (`fly-module-undrawn`). Keep it on one line: xtask reads it from this file.
pub const FLY_HOSTS: &[&str] = &["sky", "grass", "nature"];

/// The module-drawn blocks a scene's field (a load plan's build, a fly
/// build) hands to their module where they stand ([`hand`]; the sky dome is
/// the installed sky module's). A module-drawn block that isn't here, and
/// isn't a cover in [`GRASS_COVERS`], shows nothing in a flown scene:
/// `cargo xtask commons fly` says so loudly (its `undrawn` list), and the
/// page logs it. Keep it on one line: xtask reads it from this file.
pub const FLY_HANDED: &[&str] = &["sky-dynamic-sky-dome", "vegetation-short-grass", "vegetation-long-grass", "agriculture-wheat-plants", "water-oceans", "water-ocean-waves", "water-lakes", "water-ponds"];

/// The grass covers [`lay_grass`] lays on a ground's own surface: `(ground,
/// the cover's block, the library feature its grass call needs besides the
/// two, "" for none)`. `cargo xtask commons fly` turns that feature on for a
/// scene that has both, and says loudly which grass covers grow on a ground
/// not listed (no grass call yet). Keep it on one line: xtask reads it.
pub const GRASS_COVERS: &[(&str, &str, &str)] = &[("terrain-rolling-hills", "vegetation-short-grass", ""), ("terrain-flat-terrain", "vegetation-short-grass", "flat-grass")];

/// The grass covers the library's ground grass call ([`lay_cover_on`]) lays
/// on any ground's own surface, as the scene draws it (2026-12-08: the
/// mountains', lakes' and rivers' grass showed nothing in a flown scene):
/// the short grass's lawn and the long grass's meadow, each in its folded
/// recipe for the scene's style, on the ground's up-facing triangles inside
/// the cover's slope band, kept out of the water. A ground in
/// [`GRASS_COVERS`] keeps its own call. Keep it on one line: xtask reads it.
pub const GROUND_COVERS: &[&str] = &["vegetation-short-grass", "vegetation-long-grass"];

/// How far the flat terrain's fine short grass reaches each way of its
/// middle when [`lay_grass`] lays it (m; its open plain's own scene, column 80).
pub const FLAT_GRASS_NEAR: f32 = 39.0;

/// Assets the registry carries as a CPU stand-in whose real look an engine
/// module part draws: `(feature, host)`.
pub const MODULE_PARTS: &[(&str, &str)] = &[("sky-sun-and-moon-discs", "sky")];

/// The module host that draws `feature` (`path` its registry path), if any.
pub fn host_of(feature: &str, path: Path) -> Option<&'static str> {
    if let Path::Gpu { host, .. } = path {
        return Some(host);
    }
    MODULE_PARTS.iter().find(|(f, _)| *f == feature).map(|(_, h)| *h)
}

/// Whether `feature` is a CPU stand-in for a module part (never place it
/// where the module is installed).
pub fn is_stand_in(feature: &str) -> bool {
    MODULE_PARTS.iter().any(|(f, _)| *f == feature)
}

/// The module-drawn assets in `registry`: `(feature, host)`.
pub fn module_drawn(registry: &Registry) -> Vec<(String, &'static str)> {
    registry
        .assets()
        .filter_map(|a| {
            let f = a.info().feature();
            host_of(&f, a.info().path).map(|h| (f, h))
        })
        .collect()
}

/// What [`install`] installed for a build.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Installed {
    /// The hosts installed (a subset of [`RENDERABLE_HOSTS`]).
    pub hosts: Vec<&'static str>,
    /// Module-drawn assets this build has but no host here could install.
    pub missing: Vec<(String, &'static str)>,
    /// The asset whose recipe started the sky dome, when it was installed.
    pub sky_recipe: Option<String>,
}

/// The sky recipe for this build: the sun and moon discs' (their golden
/// hour sky and discs) when they are compiled in, else the dome's own.
#[cfg(feature = "host-sky")]
pub fn sky_world(features: &[String]) -> Result<(evani_material_proc::ProcWorld, Option<String>), String> {
    #[allow(unused_mut)]
    let mut pw = evani_material_proc::ProcWorld::sky_only()?;
    #[allow(unused_mut)]
    let mut recipe: Option<String> = None;
    let has = |f: &str| features.iter().any(|x| x == f);
    #[cfg(feature = "sky-dynamic-sky-dome")]
    if has("sky-dynamic-sky-dome") {
        pw.sky = crate::skydome::photoreal();
        recipe = Some("sky-dynamic-sky-dome".into());
    }
    #[cfg(feature = "sky-sun-and-moon-discs")]
    if has("sky-sun-and-moon-discs") {
        pw.sky = crate::sunmoon::photoreal_sky();
        pw.discs = crate::sunmoon::photoreal();
        recipe = Some("sky-sun-and-moon-discs".into());
    }
    let _ = has;
    Ok((pw, recipe))
}

/// Light the scene as the installed sky recipe's own was lit when it was
/// fitted (the sun and moon discs' golden hour: its grade, its crescent, the
/// low sun's warm weak light, the dusk ambient and haze; no other sky recipe
/// sets one), so a render of the asset alone shows the recipe's look, not
/// the studio's daylight under its sky. Returns whether a recipe scene was
/// applied.
pub fn apply_sky_recipe(reg: &mut evani_core::params::ParamRegistry) -> bool {
    #[cfg(feature = "sky-sun-and-moon-discs")]
    {
        let _ = crate::sunmoon::apply_photoreal_scene(reg);
        true
    }
    #[cfg(not(feature = "sky-sun-and-moon-discs"))]
    {
        let _ = reg;
        false
    }
}

/// Every param [`apply_sky_recipe`] sets beyond the sky's own (the discs'
/// grade, light, ambient, haze and crescent; none for another recipe). A
/// render that leaves the asset out (the Evani.commons render app's picture
/// without it) puts these back, so that picture is the scene as it would be
/// without the asset's module: no dome, no discs and none of their light.
pub fn sky_recipe_params() -> Vec<&'static str> {
    #[cfg(feature = "sky-sun-and-moon-discs")]
    return crate::sunmoon::photoreal_scene_params().collect();
    #[cfg(not(feature = "sky-sun-and-moon-discs"))]
    Vec::new()
}

/// The plain reason a build can't show `missing` (module-drawn assets whose
/// module this build couldn't install, [`Installed::missing`]): `None` when
/// there are none. The render app logs it and reports it at render time, so a
/// hand-made package is refused with this reason, not an empty picture.
pub fn undrawable_reason(missing: &[(String, &'static str)]) -> Option<String> {
    let (f, h) = missing.first()?;
    let more = if missing.len() > 1 { format!(" (and {} more)", missing.len() - 1) } else { String::new() };
    Some(format!("{f}{more} is drawn by the engine's `{h}` module, which the Evani.commons render app can't draw at this engine version (it draws: {}), so its pictures would show nothing of it", RENDERABLE_HOSTS.join(", ")))
}

/// The colour of the land under the installed sky recipe, if it has one
/// (the sun and moon discs: dark dusk fields), for a render whose ground is
/// a plain plane: without it the studio's light stone floor reads as a grey
/// table under a dusk sky.
pub fn recipe_land() -> Option<[f32; 3]> {
    #[cfg(feature = "sky-sun-and-moon-discs")]
    return Some(crate::sunmoon::PHOTOREAL_LAND);
    #[cfg(not(feature = "sky-sun-and-moon-discs"))]
    None
}

/// The sun elevation (degrees) the installed sky recipe was fitted at, if
/// it has one (the sun and moon discs: their reference's low sun). A render
/// of the asset stands the sun there, at its own bearing: the recipe's
/// colours are measured against that sun and wash out under a higher one.
pub fn recipe_sun_elevation() -> Option<f32> {
    #[cfg(feature = "sky-sun-and-moon-discs")]
    return Some(crate::sunmoon::PHOTOREAL_SUN_ELEVATION);
    #[cfg(not(feature = "sky-sun-and-moon-discs"))]
    None
}

/// Whether this build's look must carry a `sky` material for its asset to
/// draw (a sky-drawn asset): the render app then uses the photoreal
/// daylight look, as the sky's own Asset Studio scenes do.
pub fn needs_sky_look(registry: &Registry) -> bool {
    cfg!(feature = "host-sky") && module_drawn(registry).iter().any(|(_, h)| *h == "sky")
}

/// Whether `world` already draws `host`'s assets through a module the
/// procedural module hosts ([`crate::module`]: evani-grass, whose `Grass`
/// resource is then in the world). A community scene's build draws its grass
/// so, though [`install`] can't (the Evani.commons server check, which also
/// needs to leave the module out of a picture, still can't use it).
pub fn drawn_here(world: &evani_core::ecs::World, host: &str) -> bool {
    match host {
        #[cfg(feature = "host-grass")]
        "grass" => world.try_res::<evani_grass::Grass>().is_some(),
        // The nature pass (the spectral sea, lakes and ponds): a community
        // scene hands its water over ([`hand`]).
        #[cfg(feature = "host-nature")]
        "nature" => world.try_res::<evani_material_nature::NatureSurfaces>().is_some(),
        _ => {
            let _ = world;
            false
        }
    }
}

/// The sky dome's own clear daytime recipe as `(param, value)` pairs (Asset
/// Studio column 78, fitted to a sun high in a clear sky), for a scene lit
/// by day under a dome whose installed recipe is the sun and moon discs'
/// golden hour (its sky is tuned to a sun 1.9 degrees up and washes out to
/// white under a high one). Empty when the dome isn't compiled in.
pub fn day_sky_params() -> Vec<(&'static str, evani_core::params::ParamValue)> {
    #[cfg(feature = "sky-dynamic-sky-dome")]
    return crate::skydome::photoreal_params();
    #[cfg(not(feature = "sky-dynamic-sky-dome"))]
    Vec::new()
}

/// The sky dome's daytime recipe in art style `style`: the Gothic dome's
/// own (Evani.commons column 202's slate sky) for Gothic Hand-Drawn, else
/// [`day_sky_params`]. A flown scene lit by day sets it over the installed
/// recipe. Empty when the dome isn't compiled in.
pub fn styled_day_sky_params(style: &str) -> Vec<(&'static str, evani_core::params::ParamValue)> {
    #[cfg(feature = "sky-dynamic-sky-dome")]
    if style == crate::skydome::GOTHIC {
        return crate::skydome::gothic_params();
    }
    let _ = style;
    day_sky_params()
}

/// Lay the evani-grass blades a placed library ground wears when its
/// assembly has a grass cover (a community scene's terrain, placed at `at`,
/// turned `turn` degrees and scaled `scale`), with the same library call a
/// game and the Material library make: the rolling hills' lawn on their own
/// height grid ([`crate::wrapped::hills_grass_placed`]), so the blades stand
/// on the slopes, turned and scaled with the hills: all of the plot at a
/// quarter turn, the largest square on it square to the world otherwise
/// (evani-grass lays unturned patches). `Ok(patches laid)`, or the plain
/// reason it can't: this build has no grass module, the ground has no grass
/// call in the library yet, the scale isn't a positive number, or the grass
/// module refused the patch. Nothing is laid in place of what can't be.
///
/// `style` is the scene's art style: the short grass is set to its folded
/// recipe for it (the Gothic short grass's ink-dark sward in Gothic
/// Hand-Drawn), and the hills in Gothic Hand-Drawn, placed unturned at scale
/// 1 (a load plan's field, a fly build), wear their round's own lawn
/// ([`crate::hills_gothic::lawn`]: the whole square in tiles, the worn scars
/// left bare), as the Gothic hills' scene lays it.
pub fn lay_grass(world: &evani_core::ecs::World, feature: &str, at: [f32; 3], turn: f32, scale: f32, style: &str) -> Result<usize, String> {
    #[cfg(feature = "host-grass")]
    {
        let Some(grass) = world.try_res::<evani_grass::Grass>().map(|g| g.clone()) else {
            return Err("this build's grass module (evani-grass) isn't installed".into());
        };
        // Read only by a ground with a grass call compiled in.
        let _ = (&grass, at, turn, scale, style);
        // The cover's own folded recipe for the scene's style.
        #[cfg(feature = "vegetation-short-grass")]
        let _ = set_params(world, crate::wrapped::short_grass_recipe(style));
        match feature {
            #[cfg(feature = "terrain-rolling-hills")]
            "terrain-rolling-hills" => {
                if !(scale.is_finite() && scale > 0.0 && turn.is_finite()) {
                    return Err(format!("the hills are placed at scale {scale} and turn {turn}: their grass needs a positive scale"));
                }
                #[cfg(feature = "vegetation-short-grass")]
                if style == crate::hills_gothic::STYLE && scale == 1.0 && turn.rem_euclid(360.0) == 0.0 {
                    return lay_gothic_lawn(world, &grass, at);
                }
                let reg = world.res::<evani_core::params::ParamRegistry>();
                let (patch, n, h) = crate::wrapped::hills_grass_placed(&reg, at, turn, scale);
                let full = grass.patches().len() >= evani_grass::plan::MAX_PATCHES;
                grass.add_patch_on(patch, n, &h).map(|_| 1).ok_or_else(|| {
                    if full { format!("evani-grass holds no more patches (it takes {})", evani_grass::plan::MAX_PATCHES) } else { "evani-grass refused the hills' ground grid".to_string() }
                })
            }
            // The flat terrain's open plain: its fine short grass round the
            // middle and the carpet out to its edge, on the land as the
            // style draws it (the Gothic plain's worn paths left bare).
            #[cfg(feature = "flat-grass")]
            "terrain-flat-terrain" => {
                if !(scale == 1.0 && turn.rem_euclid(360.0) == 0.0) {
                    return Err(format!("the flat terrain is placed at scale {scale} and turn {turn}: its grass is laid unturned at scale 1 only"));
                }
                let (v, seed) = {
                    let (Some(r), reg) = (world.try_res::<Registry>(), world.res::<evani_core::params::ParamRegistry>()) else {
                        return Err("this build has no library registry".into());
                    };
                    r.values(&reg, feature).ok_or("the flat terrain's params aren't in this build")?
                };
                let list = crate::flat::Flat::styled(&v, seed as u32, style).cover(FLAT_GRASS_NEAR, 3, at);
                let max = evani_grass::plan::MAX_PATCHES;
                if grass.patches().len() + list.len() > max {
                    return Err(format!("evani-grass holds no more patches (it takes {max})"));
                }
                let laid = list.into_iter().filter(|(p, n, h)| grass.add_patch_on(*p, *n, h).is_some()).count();
                if laid == 0 { Err("evani-grass refused the flat terrain's ground grid".into()) } else { Ok(laid) }
            }
            _ => Err(format!("{feature} has no grass call in the library yet (GRASS_COVERS lists the grounds that have one), so its grass cover is left off")),
        }
    }
    #[cfg(not(feature = "host-grass"))]
    {
        let _ = (world, at, turn, scale, style);
        Err(format!("this build has no grass module (evani-grass), so {feature}'s grass cover is left off"))
    }
}

/// Where a grass cover may grow on its ground: the cover link's slope band
/// (degrees) and, when it keeps out of the water, the water's level (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverBand {
    pub slope: [f32; 2],
    pub water: Option<f32>,
}

impl Default for CoverBand {
    fn default() -> Self {
        Self { slope: [0.0, 40.0], water: None }
    }
}

/// Lay grass cover `cover` (one of [`GROUND_COVERS`]) on a ground's own
/// surface: `tris`, its up-facing triangles where the scene draws them
/// (world space), in its folded recipe for `style`, inside `band`; the
/// ground's box in as many square tiles as evani-grass has room for, `share`
/// of its free patches (a scene with two covers gives each half). `Ok(patches
/// laid)`, or the plain reason it can't (no grass module, a cover the call
/// doesn't lay, no ground, no room). Nothing is laid in place of what can't be.
pub fn lay_cover_on(world: &evani_core::ecs::World, cover: &str, tris: &[crate::ground_grass::Tri], band: CoverBand, style: &str, share: f32) -> Result<usize, String> {
    #[cfg(feature = "host-grass")]
    {
        let grass = world.try_res::<evani_grass::Grass>().map(|g| g.clone()).ok_or("this build's grass module (evani-grass) isn't installed")?;
        if !GROUND_COVERS.contains(&cover) {
            return Err(format!("{cover} isn't a cover the library's ground grass call lays (it lays {})", GROUND_COVERS.join(", ")));
        }
        let kind = crate::wrapped::grass_kind(cover).ok_or_else(|| format!("{cover} has no grass kind in the library"))?;
        let index = crate::ground_grass::Index::new(tris.to_vec());
        let (lo, hi) = index.bounds().ok_or("its ground has no up-facing surface in this scene")?;
        let held = grass.patches().len();
        let room = evani_grass::plan::MAX_PATCHES.saturating_sub(held);
        let k = crate::ground_grass::tiles_for((room as f32 * share.clamp(0.0, 1.0)).floor() as usize);
        if k == 0 {
            return Err(format!("evani-grass holds no more patches (it takes {})", evani_grass::plan::MAX_PATCHES));
        }
        // The cover's own folded recipe for the scene's style (the long
        // grass's field-wide params only when it is the field's first grass).
        #[allow(unused_mut)]
        let mut recipe: Vec<(&'static str, evani_core::params::ParamValue)> = Vec::new();
        #[cfg(feature = "vegetation-short-grass")]
        if cover == "vegetation-short-grass" {
            recipe = crate::wrapped::short_grass_recipe(style);
        }
        #[cfg(feature = "vegetation-long-grass")]
        if cover == "vegetation-long-grass" {
            recipe = if held == 0 { crate::wrapped::long_grass_recipe(style) } else { crate::wrapped::long_grass_kind(style) };
        }
        let _ = (set_params(world, recipe), style);
        let mut laid = 0;
        for (min, max) in crate::ground_grass::tiles(lo, hi, k) {
            let (h, grassy) = index.grid(min, max, crate::wrapped::GRASS_GRID_MAX, band.slope, band.water);
            if grassy == 0 {
                continue;
            }
            let patch = evani_grass::Patch::new(kind, min, max).feather(0.02);
            if grass.add_patch_on(patch, crate::wrapped::GRASS_GRID_MAX, &h).is_some() {
                laid += 1;
            }
        }
        if laid == 0 { Err(format!("nothing of its ground lies inside {cover}'s slope band ({:.0} to {:.0} degrees) out of the water", band.slope[0], band.slope[1])) } else { Ok(laid) }
    }
    #[cfg(not(feature = "host-grass"))]
    {
        let _ = (world, tris, band, style, share);
        Err(format!("this build has no grass module (evani-grass), so {cover}'s cover is left off"))
    }
}

/// The Gothic hills' lawn over their whole square, in as many tiles as
/// evani-grass has room for (4 by 4 in an empty field, its most), each on the
/// hills' own ground with the worn scars left bare.
#[cfg(all(feature = "host-grass", feature = "terrain-rolling-hills", feature = "vegetation-short-grass"))]
fn lay_gothic_lawn(world: &evani_core::ecs::World, grass: &evani_grass::Grass, at: [f32; 3]) -> Result<usize, String> {
    let max = evani_grass::plan::MAX_PATCHES;
    let room = max.saturating_sub(grass.patches().len());
    let tiles = (1..=4usize).rev().find(|k| k * k <= room).ok_or_else(|| format!("evani-grass holds no more patches (it takes {max})"))?;
    let (v, seed) = {
        let (Some(r), reg) = (world.try_res::<Registry>(), world.res::<evani_core::params::ParamRegistry>()) else {
            return Err("this build has no library registry".into());
        };
        r.values(&reg, "terrain-rolling-hills").ok_or("the hills' params aren't in this build")?
    };
    let size = v.f("size");
    let tile = size / tiles as f32;
    let mut laid = 0;
    for j in 0..tiles {
        for i in 0..tiles {
            let min = [-size * 0.5 + i as f32 * tile, -size * 0.5 + j as f32 * tile];
            let (patch, n, h) = crate::hills_gothic::lawn(&v, seed, min, [min[0] + tile, min[1] + tile], at, crate::wrapped::GRASS_GRID_MAX);
            if grass.add_patch_on(patch, n, &h).is_some() {
                laid += 1;
            }
        }
    }
    if laid == 0 { Err("evani-grass refused every tile of the hills' ground grid".into()) } else { Ok(laid) }
}

/// How many patches evani-grass holds (0 without the grass module): the
/// engine's own count of the grass it draws.
pub fn grass_patches(world: &evani_core::ecs::World) -> usize {
    #[cfg(feature = "host-grass")]
    if let Some(g) = world.try_res::<evani_grass::Grass>() {
        return g.patches().len();
    }
    let _ = world;
    0
}

/// Take every grass patch out of the field (a field that places its scene
/// again lays its grass again). False when this build has no grass module.
pub fn clear_grass(world: &evani_core::ecs::World) -> bool {
    #[cfg(feature = "host-grass")]
    if let Some(g) = world.try_res::<evani_grass::Grass>() {
        g.clear_patches();
        return true;
    }
    let _ = world;
    false
}

/// Install the engine module of every module-drawn asset `registry` holds
/// that this build can install (the sky dome, with its recipe), as a game
/// does: the world resource with its params registered, and its draw system.
pub fn install(ctx: &mut evani_core::plugin::PluginContext, registry: &Registry) -> Result<Installed, String> {
    let drawn = module_drawn(registry);
    let mut out = Installed::default();
    #[cfg(feature = "host-sky")]
    if drawn.iter().any(|(_, h)| *h == "sky") {
        let features: Vec<String> = drawn.iter().map(|(f, _)| f.clone()).collect();
        let (mut pw, recipe) = sky_world(&features)?;
        {
            let mut reg = ctx.world.res_mut::<evani_core::params::ParamRegistry>();
            pw.register_params(&mut reg).map_err(|e| e.to_string())?;
        }
        ctx.resource(pw);
        ctx.system(evani_material_proc::system());
        out.hosts.push("sky");
        out.sky_recipe = recipe;
    }
    #[cfg(not(feature = "host-sky"))]
    let _ = &ctx;
    out.missing = drawn.into_iter().filter(|(_, h)| !out.hosts.contains(h)).collect();
    Ok(out)
}

// ---- A module-drawn block placed in a scene, handed to its module ----
//
// A CPU block is drawn by the procedural module wherever it is placed. A
// block an engine module draws ([`module_drawn`]) is drawn only once its
// host hands the module something to draw: the spectral sea its sea, the
// nature pass its water surface, evani-grass a patch (2026-11-28: a
// community scene with Oceans placed it and handed the sea nothing, so a
// yacht stood on the field's plain floor). [`hand`] is that hand-over for a
// block placed at a point, turned and scaled, as a game hands it: the
// block's own folded recipe, nothing restyled; [`drawing`] says whether the
// module now draws something for it.

/// The spectral sea's reach (m each way of its middle) for a sea block placed
/// at scale 1: the ocean waves' and Oceans' own scenes' (columns 144, 145).
pub const SEA_REACH: f32 = 3000.0;
/// How far out to sea from Oceans' waterline its sea's middle lies (m at
/// scale 1): the sea reaches [`SEA_REACH`] less this behind the waterline,
/// under the beach (the sea's own `beach_distance`, at most 2000 m).
pub const OCEANS_OUT: f32 = 1800.0;
/// The open sea's floor under Oceans: this deep under the water (m), this
/// dark (linear) and this wide (m a side), as its column's own staging lays
/// it (kit oceans.rs `FLOOR_DEPTH`, `FLOOR` drawn at twice its value): every
/// pixel of the sea has a ground behind it, so the distance fog reads the
/// sea's distance and the clear shallows show a bed.
pub const SEA_FLOOR_DEPTH: f32 = 3.0;
pub const SEA_FLOOR: [f32; 3] = [0.07, 0.1, 0.11];
pub const SEA_FLOOR_SIZE: f32 = 60_000.0;
/// A grass block placed on its own: a patch this many metres each way of
/// its point at scale 1 (unturned: evani-grass lays square patches).
pub const GRASS_HALF: f32 = 25.0;
/// A lake and a pond placed on their own: their water's half size (m, along
/// x and z before the turn) at scale 1; the pond is the Material library's
/// lake staging.
pub const LAKE_HALF: [f32; 2] = [60.0, 40.0];
pub const POND_HALF: [f32; 2] = [8.0, 5.5];

/// A plane the host draws under a block it handed over (Oceans' beach and
/// the open sea's floor): a `PLANE` mesh `size` metres a side, its middle,
/// its tilt (a unit quaternion `[x, y, z, w]`) and its colour (linear), in
/// the look's `stone` material, as the block's column draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub centre: [f32; 3],
    pub rotation: [f32; 4],
    pub size: f32,
    pub color: [f32; 3],
}

/// A CPU part the host places for a handed-over block, where the block's
/// own layout puts it (Oceans' wave foam on its bed under the shallows, its
/// distance fog's floor under the water). `yaw` in radians.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub feature: &'static str,
    pub at: [f32; 3],
    pub yaw: f32,
    pub normal: [f32; 3],
}

/// A module-drawn block handed to its module ([`hand`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Handed {
    /// Its module's host (`sky`, `grass`, `nature`).
    pub host: &'static str,
    /// What the module now draws for it, in plain words.
    pub what: String,
    /// The CPU parts to place, and the planes to draw every frame.
    pub parts: Vec<Part>,
    pub grounds: Vec<Ground>,
    /// It lays water over the ground round it (a sea): a scene drops its
    /// plain floor then, unless told to keep it (a floor a hair under the
    /// water reads as a puddle's bed).
    pub covers_ground: bool,
    /// Plain lines about what of it this build lacks (a block under it, a
    /// param of its recipe): logged, never stood in for.
    pub missing: Vec<String>,
}

/// Set `list` in the registry by name; the names it could not set (not in
/// this build, or another kind of value). (Used by the sea and the short and
/// long grass hand-overs only.)
#[cfg_attr(not(any(feature = "vegetation-short-grass", feature = "vegetation-long-grass", feature = "water-oceans", feature = "water-ocean-waves")), allow(dead_code))]
fn set_params<'a>(world: &evani_core::ecs::World, list: impl IntoIterator<Item = (&'a str, evani_core::params::ParamValue)>) -> Vec<String> {
    let mut reg = world.res_mut::<evani_core::params::ParamRegistry>();
    let mut lost = Vec::new();
    for (name, v) in list {
        let ok = match reg.id(name) {
            Some(id) => reg.set(id, v).is_ok(),
            None => false,
        };
        if !ok {
            lost.push(name.to_string());
        }
    }
    lost
}

/// One plain line for the recipe params `feature`'s module didn't take.
#[cfg(any(feature = "water-oceans", feature = "water-ocean-waves"))]
fn lost_line(feature: &str, lost: &[String]) -> Vec<String> {
    if lost.is_empty() { Vec::new() } else { vec![format!("{feature}: {} of its recipe params aren't in this build ({})", lost.len(), lost.join(", "))] }
}

/// Hand `feature` (a module-drawn block, [`module_drawn`]) placed at `at`,
/// turned `turn` degrees about up and scaled `scale`, to the engine module
/// that draws it, as a game does: the sky dome is drawn by the installed sky
/// module ([`install`]); a grass block becomes an evani-grass patch round its
/// point; a sea (the ocean waves, Oceans) becomes the spectral sea in the
/// block's folded recipe (Oceans with its own beach, foam and fog, its
/// waterline through its point and the land behind it, along +z before the
/// turn); a lake or pond a nature-pass water surface. `Err` with the plain
/// reason when its module isn't installed here or a scene has no hand-over
/// for it: then nothing of it shows, and the caller must say so loudly.
pub fn hand(world: &evani_core::ecs::World, feature: &str, at: [f32; 3], turn: f32, scale: f32, style: &str) -> Result<Handed, String> {
    let path = world.try_res::<Registry>().and_then(|r| r.get(feature).map(|a| a.info().path)).ok_or_else(|| format!("{feature} isn't in this build"))?;
    let host = host_of(feature, path).ok_or_else(|| format!("{feature} isn't drawn by an engine module"))?;
    if !(at.iter().all(|v| v.is_finite()) && turn.is_finite() && scale.is_finite() && scale > 0.0) {
        return Err(format!("{feature} is placed at {at:?}, turn {turn}, scale {scale}: its module needs finite numbers and a positive scale"));
    }
    match host {
        "sky" => hand_sky(world, feature),
        "grass" => hand_grass(world, feature, at, scale, style),
        "nature" => hand_nature(world, feature, at, turn, scale, style),
        other => Err(format!("{feature} is drawn by the engine's `{other}` module, which a scene has no hand-over for yet")),
    }
}

fn hand_sky(world: &evani_core::ecs::World, feature: &str) -> Result<Handed, String> {
    #[cfg(feature = "host-sky")]
    if world.try_res::<evani_material_proc::ProcWorld>().is_some() {
        return Ok(Handed { host: "sky", what: format!("the sky module draws {feature} (installed with this build's sky recipe)"), ..Handed::default() });
    }
    let _ = world;
    Err(format!("{feature} is drawn by the engine's sky module (evani-material-proc), which this build hasn't installed"))
}

fn hand_grass(world: &evani_core::ecs::World, feature: &str, at: [f32; 3], scale: f32, style: &str) -> Result<Handed, String> {
    #[cfg(feature = "host-grass")]
    {
        let grass = world.try_res::<evani_grass::Grass>().map(|g| g.clone()).ok_or_else(|| format!("{feature} is drawn by the grass module (evani-grass), which this build hasn't installed"))?;
        let kind = crate::wrapped::grass_kind(feature).ok_or_else(|| format!("{feature} has no grass kind in the library"))?;
        let h = GRASS_HALF * scale;
        let patch = evani_grass::Patch::new(kind, [at[0] - h, at[2] - h], [at[0] + h, at[2] + h]).at(at[1]).feather((h * 0.05).clamp(0.5, 8.0));
        let held = grass.patches().len();
        let full = held >= evani_grass::plan::MAX_PATCHES;
        grass.add_patch(patch).ok_or_else(|| if full { format!("evani-grass holds no more patches (it takes {})", evani_grass::plan::MAX_PATCHES) } else { format!("evani-grass refused {feature}'s patch") })?;
        #[allow(unused_mut)]
        let mut missing = Vec::new();
        // The short grass's folded recipe for the scene's style.
        #[cfg(feature = "vegetation-short-grass")]
        if feature == "vegetation-short-grass" {
            let lost = set_params(world, crate::wrapped::short_grass_recipe(style));
            if !lost.is_empty() {
                missing.push(format!("{feature}: {} of its recipe params aren't in this build", lost.len()));
            }
        }
        // The long grass's folded recipe: the meadow kind's own params, and
        // the field-wide ones too when it is the field's first grass (they
        // are every kind's, so a field another grass already set keeps its).
        #[cfg(feature = "vegetation-long-grass")]
        if feature == "vegetation-long-grass" {
            let list = if held == 0 { crate::wrapped::long_grass_recipe(style) } else { crate::wrapped::long_grass_kind(style) };
            let lost = set_params(world, list);
            if !lost.is_empty() {
                missing.push(format!("{feature}: {} of its recipe params aren't in this build", lost.len()));
            }
        }
        let _ = (style, held);
        Ok(Handed { host: "grass", what: format!("evani-grass lays it {:.0} m square round its point", 2.0 * h), missing, ..Handed::default() })
    }
    #[cfg(not(feature = "host-grass"))]
    {
        let _ = (world, at, scale, style);
        Err(format!("{feature} is drawn by the grass module (evani-grass), which this build doesn't carry"))
    }
}

/// The spectral sea, free for one sea block (it draws one sea).
#[cfg(any(feature = "water-oceans", feature = "water-ocean-waves"))]
fn take_sea(world: &evani_core::ecs::World, feature: &str) -> Result<evani_material_nature::sea::SeaSurfaces, String> {
    let sea = world.try_res::<evani_material_nature::sea::SeaSurfaces>().map(|s| s.clone()).ok_or_else(|| format!("{feature} is drawn by the spectral sea (evani-material-nature), which this build hasn't installed"))?;
    if sea.get().is_some() {
        return Err(format!("{feature}: the spectral sea draws one sea, and another block in the scene already holds it"));
    }
    Ok(sea)
}

fn hand_nature(world: &evani_core::ecs::World, feature: &str, at: [f32; 3], turn: f32, scale: f32, style: &str) -> Result<Handed, String> {
    #[cfg(feature = "host-nature")]
    match feature {
        #[cfg(feature = "water-oceans")]
        "water-oceans" => return hand_oceans(world, at, turn, scale, style),
        #[cfg(feature = "water-ocean-waves")]
        "water-ocean-waves" => {
            let sea = take_sea(world, feature)?;
            let lost = set_params(world, crate::wrapped::ocean_waves_photoreal());
            let reach = SEA_REACH * scale;
            sea.set(crate::wrapped::ocean_waves_sea(at[1], [at[0], at[2]], reach));
            return Ok(Handed { host: "nature", what: format!("the spectral sea draws the open sea {reach:.0} m each way of its point"), covers_ground: true, missing: lost_line(feature, &lost), ..Handed::default() });
        }
        "water-lakes" | "water-ponds" => {
            let ns = world.try_res::<evani_material_nature::NatureSurfaces>().map(|n| n.clone()).ok_or_else(|| format!("{feature} is drawn by the nature pass (evani-material-nature), which this build hasn't installed"))?;
            let h = if feature == "water-lakes" { LAKE_HALF } else { POND_HALF };
            let mut list = ns.list();
            list.push(evani_material_nature::Surface::new(evani_material_nature::Kind::WaterEllipse, at, [h[0] * scale, 0.0, h[1] * scale]).with_yaw(turn.to_radians()));
            ns.set(&list);
            return Ok(Handed { host: "nature", what: format!("the nature pass draws its water {:.0} by {:.0} m round its point", 2.0 * h[0] * scale, 2.0 * h[1] * scale), ..Handed::default() });
        }
        _ => {}
    }
    let _ = (world, at, turn, scale, style);
    Err(format!("{feature} is drawn by the engine's nature module, which has no hand-over for it in a scene (a material such as glass dresses another block's panes; it doesn't stand alone)"))
}

/// Oceans: the spectral sea in its own recipe (the ocean waves' merged in,
/// its edge's breakers, shore foam and clarity), its straight beach through
/// its point with the land behind it (+z before the turn), the sea opening
/// out the other way; its wave foam on the bed under the shallows and its
/// distance fog's floor under the water, as its column lays them; the bed
/// and the open sea's floor as planes for the host to draw. The sky dome
/// under it is the installed sky module's, lit by the scene's own sky
/// recipe and time of day (the dome's daytime recipe would fight them).
#[cfg(all(feature = "water-oceans", any(test, feature = "compose")))]
fn hand_oceans(world: &evani_core::ecs::World, at: [f32; 3], turn: f32, scale: f32, style: &str) -> Result<Handed, String> {
    use crate::oceans::{self, Edge};
    use evani_core::params::{ParamRegistry, ParamValue};
    const KEY: &str = "water-oceans";
    let sea = take_sea(world, KEY)?;
    let e = Edge::new([at[0], at[2]], -turn, oceans::SLOPE);
    let reach = SEA_REACH * scale;
    let out = (OCEANS_OUT * scale).min(1900.0);
    let centre = [at[0] - e.land[0] * out, at[2] - e.land[1] * out];
    let a = {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else {
            return Err(format!("{KEY}: this build has no library registry"));
        };
        crate::linked::assemble(&r, &reg, KEY, evani_procedural::Output::Module, style, &evani_procedural::compose::Options { max_instances: 0, ..evani_procedural::compose::Options::default() })
    };
    let mut missing: Vec<String> = a.missing.iter().map(|m| format!("{KEY}: {m}")).collect();
    let mut list: Vec<(String, ParamValue)> = Vec::new();
    for b in a.modules.iter().chain(a.parts.iter()) {
        if *b == "sky-dynamic-sky-dome" {
            continue;
        }
        if let Some(r) = crate::linked::recipe(b, style) {
            list.extend(r);
        }
    }
    list.extend(e.sea_params(centre).into_iter().chain(oceans::sea_edge()).chain(oceans::foam_link()).map(|(n, v)| (n.to_string(), v)));
    if a.parts.contains(&"sky-distance-fog") {
        list.extend(oceans::FOG.iter().map(|(n, x)| (n.to_string(), ParamValue::F32(*x))));
    }
    let lost = set_params(world, list.iter().map(|(n, v)| (n.as_str(), *v)));
    missing.extend(lost_line(KEY, &lost));
    let module_part = |p: &str| world.try_res::<Registry>().is_some_and(|r| r.get(p).is_some_and(|x| x.info().path != Path::Cpu));
    let mut parts = Vec::new();
    for &p in &a.parts {
        match p {
            "water-wave-foam" => {
                let (pos, yaw, normal) = e.foam([at[0], at[2]], oceans::FOAM_FRONT, oceans::FOAM_SIZE, oceans::FOAM_SINK);
                parts.push(Part { feature: p, at: [pos[0], pos[1] + at[1], pos[2]], yaw, normal });
            }
            "sky-distance-fog" => parts.push(Part { feature: p, at: [at[0], at[1] + oceans::FOG_FLOOR, at[2]], yaw: 0.0, normal: [0.0, 1.0, 0.0] }),
            // The sky dome: the installed sky module's, never a CPU part.
            q if module_part(q) => {}
            _ => parts.push(Part { feature: p, at, yaw: turn.to_radians(), normal: [0.0, 1.0, 0.0] }),
        }
    }
    // The bed reaches as far behind the waterline as the sea does (so no
    // water shows past its far edge), the sea's floor out past the horizon.
    let bed = 2.0 * (reach - out).max(0.0) + 200.0 * scale;
    let grounds = vec![
        Ground { centre: at, rotation: e.bed_rotation(), size: bed, color: oceans::BED },
        Ground { centre: [at[0], at[1] - SEA_FLOOR_DEPTH, at[2]], rotation: [0.0, 0.0, 0.0, 1.0], size: SEA_FLOOR_SIZE, color: SEA_FLOOR },
    ];
    sea.set(evani_material_nature::sea::Sea::new(at[1], centre, reach));
    Ok(Handed { host: "nature", what: format!("the spectral sea draws it {reach:.0} m each way, its beach through its point"), parts, grounds, covers_ground: true, missing })
}

/// Oceans without the composition: its blocks can't be laid.
#[cfg(all(feature = "water-oceans", not(any(test, feature = "compose"))))]
fn hand_oceans(world: &evani_core::ecs::World, at: [f32; 3], turn: f32, scale: f32, style: &str) -> Result<Handed, String> {
    let _ = (world, at, turn, scale, style);
    Err("water-oceans is built from its blocks, and this build has no composition (the library's `compose` feature)".into())
}

/// Set the installed sky dome's radius (m): the dome is drawn round the eye
/// and depth-tested, so it hides everything farther out than its radius (the
/// sky module's default is 500 m). A scene that sees farther sets it inside
/// its far plane, as the round scenes set theirs (mountains.rs 65 km). The
/// radius set, `None` without a sky module.
pub fn set_sky_radius(world: &mut evani_core::ecs::World, radius: f32) -> Option<f32> {
    #[cfg(feature = "host-sky")]
    if let Some(mut pw) = world.try_res_mut::<evani_material_proc::ProcWorld>() {
        let r = if radius.is_finite() { radius.max(1.0) } else { pw.sky_radius };
        if (pw.sky_radius - r).abs() > 0.5 {
            pw.sky_radius = r;
        }
        return Some(r);
    }
    let _ = (world, radius);
    None
}

/// Whether `world`'s modules draw something for `feature` now (the sky
/// module installed; the spectral sea holding a sea; the nature pass a water
/// surface; evani-grass a patch). `false` for a CPU block and for a module
/// this build lacks.
pub fn drawing(world: &evani_core::ecs::World, feature: &str) -> bool {
    let Some(path) = world.try_res::<Registry>().and_then(|r| r.get(feature).map(|a| a.info().path)) else { return false };
    let host = host_of(feature, path);
    #[cfg(feature = "host-sky")]
    if host == Some("sky") {
        return world.try_res::<evani_material_proc::ProcWorld>().is_some();
    }
    #[cfg(feature = "host-grass")]
    if host == Some("grass") {
        return world.try_res::<evani_grass::Grass>().is_some_and(|g| !g.patches().is_empty());
    }
    #[cfg(feature = "host-nature")]
    if host == Some("nature") {
        #[cfg(any(feature = "water-oceans", feature = "water-ocean-waves"))]
        if matches!(feature, "water-oceans" | "water-ocean-waves") {
            return world.try_res::<evani_material_nature::sea::SeaSurfaces>().is_some_and(|s| s.get().is_some());
        }
        return world.try_res::<evani_material_nature::NatureSurfaces>().is_some_and(|n| !n.list().is_empty());
    }
    let _ = (world, host);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every wrapped asset and every module part is named by its host; a
    /// CPU asset that isn't a module part has none.
    #[test]
    fn hosts_name_the_module_drawn_assets() {
        assert_eq!(host_of("sky-dynamic-sky-dome", Path::Gpu { host: "sky", params: "sky" }), Some("sky"));
        assert_eq!(host_of("vegetation-short-grass", Path::Gpu { host: "grass", params: "material.grass" }), Some("grass"));
        assert_eq!(host_of("sky-sun-and-moon-discs", Path::Cpu), Some("sky"));
        assert_eq!(host_of("rocks-pebbles", Path::Cpu), None);
        assert!(is_stand_in("sky-sun-and-moon-discs"));
        assert!(!is_stand_in("sky-dynamic-sky-dome"));
        // Every module part's host is one the render app draws (else its
        // packages would always be refused).
        for (_, h) in MODULE_PARTS {
            assert!(RENDERABLE_HOSTS.contains(h), "{h}");
        }
        // Every module the render app draws, it can also leave out of the
        // picture without the asset (else that asset can never pass).
        for h in RENDERABLE_HOSTS {
            assert!(LEFT_OUT_HOSTS.contains(h), "{h}");
        }
    }

    /// Module-drawn blocks a scene can't hand over because they don't stand
    /// alone (a material that dresses another block's panes).
    const NOT_STANDING_ALONE: &[&str] = &["textures-glass"];

    /// A test app with the render module and the procedural module (its
    /// hosted modules: the nature pass, evani-grass), and the sky module as
    /// the render app installs it for `feature`.
    fn app_for(feature: &str) -> evani_core::App {
        #[allow(unused_mut)]
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        #[cfg(feature = "host-sky")]
        if let Ok((pw, _)) = sky_world(&[feature.to_string()]) {
            a.world.insert_resource(pw);
        }
        let _ = feature;
        a.start();
        a
    }

    /// The guard (2026-11-28: Oceans placed in a community scene, its sea
    /// handed nothing, the field's plain floor where the water should be):
    /// every module-drawn block this build compiles in, placed with its
    /// module installed, is handed to that module and drawn there. Only a
    /// block that doesn't stand alone is refused, in plain words; nothing is
    /// placed silently with nothing to show. One app per block: the
    /// spectral sea draws one sea.
    #[test]
    fn every_module_drawn_block_a_scene_places_is_drawn() {
        for (f, h) in module_drawn(&crate::registry()) {
            let a = app_for(&f);
            if h != "sky" {
                assert!(!drawing(&a.world, &f), "{f}: drawn before it was handed over");
            }
            match hand(&a.world, &f, [5.0, 0.0, -10.0], 30.0, 1.0, evani_procedural::REALISM) {
                Ok(got) => {
                    assert_eq!(got.host, h, "{f}");
                    assert!(drawing(&a.world, &f), "{f} was handed to the `{h}` module, which draws nothing for it");
                }
                Err(why) => assert!(NOT_STANDING_ALONE.contains(&f.as_str()) && !why.is_empty(), "{f} (drawn by the `{h}` module) is placed in a scene but handed to nothing: {why}"),
            }
        }
        // A CPU block is no module's, and an unknown one isn't in the build.
        let a = app_for("");
        assert!(hand(&a.world, "no-such-block", [0.0; 3], 0.0, 1.0, "").is_err_and(|e| e.contains("isn't in this build")));
    }

    /// Oceans placed at a point: the spectral sea in its own recipe, its
    /// waterline through the point and the land behind it (+z before the
    /// turn), the sea opening out the other way; its foam on the bed under
    /// the shallows, its fog's floor under the water, its bed and the open
    /// sea's floor to draw, the plain floor to drop. A second sea is refused
    /// (the spectral sea draws one).
    #[cfg(all(feature = "water-oceans", feature = "water-ocean-waves", feature = "water-wave-foam", feature = "sky-distance-fog"))]
    #[test]
    fn oceans_are_handed_to_the_spectral_sea_with_their_own_edge() {
        use evani_material_nature::sea::SeaSurfaces;
        let a = app_for("water-oceans");
        let got = hand(&a.world, "water-oceans", [0.0, 0.0, 300.0], 0.0, 1.0, evani_procedural::REALISM).unwrap_or_else(|e| panic!("{e}"));
        assert!(got.covers_ground && got.missing.is_empty(), "{got:?}");
        let sea = a.world.res::<SeaSurfaces>().get().unwrap_or_else(|| panic!("no sea"));
        assert_eq!(sea.level, 0.0);
        assert!((sea.centre[0]).abs() < 1e-3 && (sea.centre[1] - (300.0 - OCEANS_OUT)).abs() < 1e-2, "{sea:?}");
        assert_eq!(sea.half, [SEA_REACH, SEA_REACH]);
        let reg = a.world.res::<evani_core::params::ParamRegistry>();
        let f = |n: &str| reg.id(n).and_then(|id| reg.value(id));
        assert_eq!(f("material.nature.water.beach_distance"), Some(evani_core::params::ParamValue::F32(OCEANS_OUT)));
        assert_eq!(f("material.nature.water.beach_slope"), Some(evani_core::params::ParamValue::F32(crate::oceans::SLOPE)), "its edge, over the ocean waves' open sea");
        assert_eq!(f("material.nature.water.wind_speed"), Some(evani_core::params::ParamValue::F32(12.0)), "the ocean waves' folded recipe");
        drop(reg);
        let foam = got.parts.iter().find(|p| p.feature == "water-wave-foam").unwrap_or_else(|| panic!("{:?}", got.parts));
        assert!(foam.at[2] < 300.0 && foam.at[1] < 0.0, "the foam lies out to sea, under the water: {foam:?}");
        assert!(got.parts.iter().any(|p| p.feature == "sky-distance-fog" && p.at[1] == crate::oceans::FOG_FLOOR));
        assert!(!got.parts.iter().any(|p| p.feature == "sky-dynamic-sky-dome"), "the dome is the sky module's");
        assert_eq!(got.grounds.len(), 2);
        assert!(hand(&a.world, "water-oceans", [0.0; 3], 0.0, 1.0, "").is_err_and(|e| e.contains("one sea")));
        // Turned a quarter: the land lies along +x, the sea out along -x.
        let b = app_for("water-oceans");
        assert!(hand(&b.world, "water-oceans", [0.0, 0.0, 300.0], 90.0, 1.0, evani_procedural::REALISM).is_ok());
        let s = b.world.res::<SeaSurfaces>().get().unwrap_or_else(|| panic!("no sea"));
        assert!((s.centre[0] + OCEANS_OUT).abs() < 1e-2 && (s.centre[1] - 300.0).abs() < 1e-2, "{s:?}");
    }

    /// The fly lists name only what has its call here (`commons fly` trusts
    /// them): each `GRASS_COVERS` ground has its `lay_grass` arm, each
    /// `FLY_HANDED` block a hand-over (the sky dome by its host, a grass
    /// block by its grass kind, a water block by its nature arm), and each
    /// host is one `hand` knows. Each is on one line, as xtask reads it.
    #[test]
    fn the_fly_lists_name_only_what_has_its_call() {
        let src = include_str!("hosts.rs");
        for name in ["FLY_HOSTS", "FLY_HANDED", "GRASS_COVERS"] {
            assert!(src.lines().any(|l| l.starts_with(&format!("pub const {name}:")) && l.trim_end().ends_with("];")), "{name} is on one line");
        }
        for (ground, cover, _) in GRASS_COVERS {
            assert!(src.contains(&format!("\"{ground}\" => {{")), "{ground} has a lay_grass arm");
            assert_eq!(*cover, "vegetation-short-grass", "lay_grass lays the short grass's lawn");
        }
        for f in FLY_HANDED {
            let ok = *f == "sky-dynamic-sky-dome" || include_str!("wrapped.rs").contains(&format!("\"{f}\" => Some(evani_grass::Kind")) || src.contains(&format!("\"{f}\" =>")) || src.contains(&format!("\"{f}\" |")) || src.contains(&format!("| \"{f}\""));
            assert!(ok, "{f} has a hand-over");
        }
        for h in FLY_HOSTS {
            assert!(src.contains(&format!("\"{h}\" => hand_")), "hand knows the `{h}` host");
        }
    }

    /// The reason names the asset, its module and what the app can draw;
    /// nothing missing, no reason.
    #[test]
    fn an_undrawable_asset_has_a_plain_reason() {
        assert_eq!(undrawable_reason(&[]), None);
        let r = undrawable_reason(&[("vegetation-short-grass".into(), "grass"), ("water-lakes".into(), "nature")]).unwrap_or_default();
        assert!(r.starts_with("vegetation-short-grass (and 1 more) is drawn by the engine's `grass` module"), "{r}");
        assert!(r.contains("it draws: sky"), "{r}");
    }

    /// The build's registry: every module-drawn asset compiled in is listed
    /// with its host.
    #[test]
    fn module_drawn_lists_this_builds_assets() {
        let r = crate::registry();
        for (f, h) in module_drawn(&r) {
            assert!(!f.is_empty() && !h.is_empty());
        }
        #[cfg(feature = "sky-sun-and-moon-discs")]
        assert!(module_drawn(&r).iter().any(|(f, h)| f == "sky-sun-and-moon-discs" && *h == "sky"));
    }

    /// A community scene's rolling hills get their lawn on their own height
    /// grid, turned and scaled with them; a ground with no grass call, a
    /// scale that isn't positive and a world without the grass module each
    /// get a plain reason and no patch.
    #[cfg(all(feature = "host-grass", feature = "terrain-rolling-hills"))]
    #[test]
    fn the_hills_grass_is_laid_on_their_own_ground_or_refused_plainly() {
        let mut w = evani_core::ecs::World::new();
        assert!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 0.0, 1.0, evani_procedural::REALISM).is_err_and(|e| e.contains("isn't installed")));
        assert!(!drawn_here(&w, "grass"));
        let grass = evani_grass::Grass::default();
        w.insert_resource(grass.clone());
        assert!(drawn_here(&w, "grass") && !drawn_here(&w, "nature"));
        w.insert_resource(evani_core::params::ParamRegistry::default());
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [10.0, 0.0, -5.0], 0.0, 1.0, evani_procedural::REALISM), Ok(1));
        let ps = grass.patches();
        assert_eq!(ps.len(), 1);
        assert!(ps[0].relief > 0.1, "the blades follow the hills, not a flat patch: relief {}", ps[0].relief);
        let side = ps[0].max[0] - ps[0].min[0];
        // Turned a quarter: the whole plot again. Turned 30 degrees and
        // doubled: the square on the plot, 2 / (sin 30 + cos 30) as wide,
        // and the hills (so their relief) twice as tall.
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 90.0, 1.0, evani_procedural::REALISM), Ok(1));
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [0.0, 2.0, 0.0], 30.0, 2.0, evani_procedural::REALISM), Ok(1));
        let ps = grass.patches();
        assert!((ps[1].max[0] - ps[1].min[0] - side).abs() < 1e-3, "{:?}", ps[1]);
        let k = 2.0 / (0.5 + 0.75f32.sqrt());
        assert!((ps[2].max[0] - ps[2].min[0] - side * k).abs() < 1e-2 && (ps[2].max[1] - ps[2].min[1] - side * k).abs() < 1e-2, "{:?}", ps[2]);
        assert!(ps[2].relief > ps[0].relief * 1.2, "scaled hills, taller grass ground: {} vs {}", ps[2].relief, ps[0].relief);
        assert!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 0.0, 0.0, evani_procedural::REALISM).is_err_and(|e| e.contains("positive scale")));
        assert!(lay_grass(&w, "terrain-canyons", [0.0; 3], 0.0, 1.0, evani_procedural::REALISM).is_err_and(|e| e.contains("no grass call")));
        assert_eq!(grass.patches().len(), 3, "nothing laid in place of what can't be");
    }

    /// The turned, scaled hills' grass ground is the drawn ground: unturned
    /// it is the plot's own grid; turned a quarter, each world point holds
    /// the plot point the turn brings there (`Ry(90)`: (x, z) lands at
    /// (z, -x), as the community scene turns its blocks); at 45 degrees the
    /// square on the plot is 1/sqrt 2 as wide; scaled, the square and the
    /// heights grow with it; a coarser grid keeps the plot's corners.
    #[cfg(feature = "terrain-rolling-hills")]
    #[test]
    fn turned_and_scaled_hills_ground_is_the_drawn_ground() {
        use evani_procedural::ProcAsset;
        let a = crate::terrain::RollingHills;
        let specs = evani_procedural::Registry::specs(&a);
        let v = evani_procedural::Values::read(&evani_core::params::ParamRegistry::default(), &a.info().prefix(), &specs);
        let seed = v.f("seed").max(0.0) as u64;
        let (size, n, h) = crate::terrain::hills_ground(&v, seed);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        let (side, n0, h0) = crate::terrain::hills_placed_ground(&v, seed, 0.0, 1.0, 129);
        assert!(near(side, size) && n0 == n, "{side} {n0}");
        assert!(h.iter().zip(&h0).all(|(a, b)| near(*a, *b)));
        let (side, n9, h9) = crate::terrain::hills_placed_ground(&v, seed, 90.0, 1.0, 129);
        assert!(near(side, size) && n9 == n);
        for j in 0..n {
            for i in 0..n {
                assert!(near(h9[j * n + i], h[i * n + (n - 1 - j)]), "at {i},{j}: {} vs {}", h9[j * n + i], h[i * n + (n - 1 - j)]);
            }
        }
        let (s45, _, _) = crate::terrain::hills_placed_ground(&v, seed, 45.0, 1.0, 129);
        assert!(near(s45, size / 2f32.sqrt()), "{s45}");
        let (s2, n2, h2) = crate::terrain::hills_placed_ground(&v, seed, 0.0, 2.0, 129);
        assert!(near(s2, size * 2.0) && n2 == n);
        assert!(h.iter().zip(&h2).all(|(a, b)| near(*a * 2.0, *b)));
        let (_, n33, h33) = crate::terrain::hills_placed_ground(&v, seed, 0.0, 1.0, 33);
        assert!(n33 == 33 && near(h33[0], h[0]) && near(h33[33 * 33 - 1], h[n * n - 1]));
    }

    /// The discs' build starts the dome with their recipe: the discs on,
    /// the golden-hour sky (not the dome's default).
    #[cfg(feature = "sky-sun-and-moon-discs")]
    #[test]
    fn the_discs_start_the_dome_with_their_recipe() {
        let Ok((pw, recipe)) = sky_world(&["sky-sun-and-moon-discs".to_string()]) else { panic!("sky_world") };
        assert_eq!(recipe.as_deref(), Some("sky-sun-and-moon-discs"));
        assert_eq!(pw.sky, crate::sunmoon::photoreal_sky());
        assert_eq!(pw.discs, crate::sunmoon::photoreal());
        assert!(pw.discs.on && pw.discs.moon);
        // A render stands the sun where the recipe was fitted.
        assert_eq!(recipe_sun_elevation(), Some(crate::sunmoon::PHOTOREAL_SUN_ELEVATION));
        // ...over its own dark land, darker than a mid grey.
        assert!(recipe_land().is_some_and(|c| c.iter().all(|v| *v < 0.5)));
        // What a picture without the asset puts back: the grade and the
        // scene's light, ambient and haze.
        let back = sky_recipe_params();
        for p in ["look.photoreal.grade.saturation", "render.light.color", "render.light.intensity", "render.ambient", "render.clear_color"] {
            assert!(back.contains(&p), "{p}: {back:?}");
        }
    }
}
