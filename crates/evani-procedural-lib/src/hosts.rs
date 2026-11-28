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
pub fn lay_grass(world: &evani_core::ecs::World, feature: &str, at: [f32; 3], turn: f32, scale: f32) -> Result<usize, String> {
    #[cfg(feature = "host-grass")]
    {
        let Some(grass) = world.try_res::<evani_grass::Grass>() else {
            return Err("this build's grass module (evani-grass) isn't installed".into());
        };
        // Read only by a ground with a grass call compiled in.
        let _ = (at, turn, scale);
        match feature {
            #[cfg(feature = "terrain-rolling-hills")]
            "terrain-rolling-hills" => {
                if !(scale.is_finite() && scale > 0.0 && turn.is_finite()) {
                    return Err(format!("the hills are placed at scale {scale} and turn {turn}: their grass needs a positive scale"));
                }
                let reg = world.res::<evani_core::params::ParamRegistry>();
                let (patch, n, h) = crate::wrapped::hills_grass_placed(&reg, at, turn, scale);
                let full = grass.patches().len() >= evani_grass::plan::MAX_PATCHES;
                grass.add_patch_on(patch, n, &h).map(|_| 1).ok_or_else(|| {
                    if full { format!("evani-grass holds no more patches (it takes {})", evani_grass::plan::MAX_PATCHES) } else { "evani-grass refused the hills' ground grid".to_string() }
                })
            }
            _ => Err(format!("{feature} has no grass call in the library yet (the rolling hills have one), so its grass cover is left off")),
        }
    }
    #[cfg(not(feature = "host-grass"))]
    {
        let _ = (world, at, turn, scale);
        Err(format!("this build has no grass module (evani-grass), so {feature}'s grass cover is left off"))
    }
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
        assert!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 0.0, 1.0).is_err_and(|e| e.contains("isn't installed")));
        assert!(!drawn_here(&w, "grass"));
        let grass = evani_grass::Grass::default();
        w.insert_resource(grass.clone());
        assert!(drawn_here(&w, "grass") && !drawn_here(&w, "nature"));
        w.insert_resource(evani_core::params::ParamRegistry::default());
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [10.0, 0.0, -5.0], 0.0, 1.0), Ok(1));
        let ps = grass.patches();
        assert_eq!(ps.len(), 1);
        assert!(ps[0].relief > 0.1, "the blades follow the hills, not a flat patch: relief {}", ps[0].relief);
        let side = ps[0].max[0] - ps[0].min[0];
        // Turned a quarter: the whole plot again. Turned 30 degrees and
        // doubled: the square on the plot, 2 / (sin 30 + cos 30) as wide,
        // and the hills (so their relief) twice as tall.
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 90.0, 1.0), Ok(1));
        assert_eq!(lay_grass(&w, "terrain-rolling-hills", [0.0, 2.0, 0.0], 30.0, 2.0), Ok(1));
        let ps = grass.patches();
        assert!((ps[1].max[0] - ps[1].min[0] - side).abs() < 1e-3, "{:?}", ps[1]);
        let k = 2.0 / (0.5 + 0.75f32.sqrt());
        assert!((ps[2].max[0] - ps[2].min[0] - side * k).abs() < 1e-2 && (ps[2].max[1] - ps[2].min[1] - side * k).abs() < 1e-2, "{:?}", ps[2]);
        assert!(ps[2].relief > ps[0].relief * 1.2, "scaled hills, taller grass ground: {} vs {}", ps[2].relief, ps[0].relief);
        assert!(lay_grass(&w, "terrain-rolling-hills", [0.0; 3], 0.0, 0.0).is_err_and(|e| e.contains("positive scale")));
        assert!(lay_grass(&w, "terrain-canyons", [0.0; 3], 0.0, 1.0).is_err_and(|e| e.contains("no grass call")));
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
