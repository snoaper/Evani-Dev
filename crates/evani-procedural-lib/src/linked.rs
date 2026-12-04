//! An asset assembled from its linked library blocks, each in its folded
//! version (feature `compose`; docs/PROCEDURAL.md "A scene that draws its
//! own asset"). The owner's rule: the library must work in real games, so a
//! block looks in a game exactly as it does in the library.
//!
//! [`assemble`] runs [`evani_procedural::compose::assemble_in`] against this
//! build: every linked block is checked, one that isn't compiled in is
//! reported in [`Assembly::missing`] and left out (never a stand-in), a
//! scatter of a module-drawn block (the Turf mix's short grass) is a cover
//! for its module, and a material surface link takes the material's folded
//! paint ([`surface`]: the Turf mix's dark loam). The parent may be
//! [`Output::Module`], for a scene or game that draws the asset itself (Flat
//! terrain's dev scene): it then takes the parts, surfaces and covers from
//! the assembly.
//!
//! [`recipe`] is a module-drawn or hosted block's folded recipe (the sky
//! dome's photoreal sky, the distance fog's style recipe, the short grass's
//! pasture), and [`apply_recipes`] sets every part's and cover's recipe in a
//! param registry, as a game listing those blocks starts them. Mountains and
//! Rivers link the same blocks the same way.

use evani_core::params::{ParamRegistry, ParamValue};
use evani_procedural::compose::{self, Assembly, Build, Options};
use evani_procedural::surface::Surface;
use evani_procedural::{Output, Registry};

/// A material block's folded paint in art style `style`, `None` when it
/// isn't compiled in (or has no folded version in that style).
pub fn surface(block: &str, style: &str) -> Option<Surface> {
    let _ = style;
    match block {
        // The Turf mix's soil (column 69's dark loam). Its Voxel version
        // (column 83) is a block of cubes with no paint for a ground.
        #[cfg(feature = "material-soil-dark-loam")]
        "material:ground.soil.loam" if style != crate::wrapped::VOXEL => Some(crate::soil::ground()),
        // Pine trees' bark and needles (Evani.commons column 98): the pine
        // bark slab's trunk paint (column 96) and the pine twig's needles
        // (column 108), each its folded version, photoreal only.
        #[cfg(feature = "material-bark-pine")]
        "material:bark.pine" if style != crate::wrapped::VOXEL => crate::pine_paint::bark_trunk(),
        #[cfg(feature = "material-needles-pine")]
        "material:needle.pine" if style != crate::wrapped::VOXEL => Some(crate::pine_paint::needles()),
        _ => None,
    }
}

/// Assemble `id` from its links against this build (see the module docs):
/// `parent` is its own output (`Output::Module` when the caller draws it).
pub fn assemble(registry: &Registry, reg: &ParamRegistry, id: &str, parent: Output, style: &str, opts: &Options) -> Assembly {
    let paint = |b: &str| surface(b, style);
    let has = |b: &str| compose::compiled_in(registry, &paint, b);
    let module = |b: &str| compose::module_drawn(registry, b);
    let build = Build { has: &has, module: &module, surface: &paint, strict: true };
    let graph = &crate::blocks_table::GRAPH;
    compose::assemble_in(graph, id, parent, &mut |f| registry.generate(reg, f, style).map(|g| g.output), &build, opts)
}

/// [`assemble`] with the scatter links laid only round a player's point
/// (`near`: plan x, z in the parent's frame, and a radius in m), for a
/// parent too big to scatter whole (Mountains: 4.4 km across); see
/// [`compose::assemble_near`].
pub fn assemble_near(registry: &Registry, reg: &ParamRegistry, id: &str, parent: Output, style: &str, opts: &Options, near: ([f32; 2], f32)) -> Assembly {
    let paint = |b: &str| surface(b, style);
    let has = |b: &str| compose::compiled_in(registry, &paint, b);
    let module = |b: &str| compose::module_drawn(registry, b);
    let build = Build { has: &has, module: &module, surface: &paint, strict: true };
    let graph = &crate::blocks_table::GRAPH;
    compose::assemble_near(graph, id, parent, &mut |f| registry.generate(reg, f, style).map(|g| g.output), &build, opts, near)
}

/// Tell asset `id` it is drawn from its blocks: an asset whose own drawing
/// stands in for its blocks when nothing composes it (Flat terrain's own
/// turf, kept for the served Material library) has a `blocks` param, set to
/// 1 here so it draws bare for its blocks to dress. Whether it has one.
pub fn draw_from_blocks(registry: &Registry, reg: &mut ParamRegistry, id: &str) -> bool {
    let Some(a) = registry.get(id) else { return false };
    let Some(pid) = reg.id(&format!("{}.blocks", a.info().prefix())) else { return false };
    reg.set(pid, ParamValue::F32(1.0)).is_ok()
}

/// The folded recipe of a block a module draws or hosts, as `(param,
/// value)` pairs for art style `style`; `None` for any other block (a CPU
/// block's folded version is its generator's own defaults).
pub fn recipe(block: &str, style: &str) -> Option<Vec<(String, ParamValue)>> {
    let _ = style;
    match block {
        #[cfg(feature = "sky-dynamic-sky-dome")]
        // The Gothic dome's own sky (Evani.commons column 179), every other
        // style the photoreal one.
        "sky-dynamic-sky-dome" => {
            let list = if style == crate::skydome::GOTHIC { crate::skydome::gothic_params() } else { crate::skydome::photoreal_params() };
            Some(list.into_iter().map(|(n, v)| (n.to_string(), v)).collect())
        }
        #[cfg(feature = "sky-distance-fog")]
        "sky-distance-fog" => Some(crate::fog::recipe(style)),
        #[cfg(feature = "vegetation-short-grass")]
        "vegetation-short-grass" => Some(crate::wrapped::short_grass_recipe(style).into_iter().map(|(n, v)| (n.to_string(), v)).collect()),
        // The long grass among other blocks: the meadow kind's own params
        // only (the field-wide grass params are every kind's, and the short
        // grass's recipe or the scene sets them).
        #[cfg(feature = "vegetation-long-grass")]
        "vegetation-long-grass" => Some(crate::wrapped::long_grass_meadow().into_iter().map(|(n, v)| (n.to_string(), v)).collect()),
        // The ocean waves merged into Oceans (both drawn by the spectral
        // sea): the sea's photoreal recipe, column 144's folded version.
        #[cfg(feature = "water-ocean-waves")]
        "water-ocean-waves" => Some(crate::wrapped::ocean_waves_photoreal().into_iter().map(|(n, v)| (n.to_string(), v)).collect()),
        _ => None,
    }
}

/// Set the folded recipe of every part, cover and module-drawn merge of `a`
/// in `reg` (the merges first, so a part's recipe wins where both set a
/// param). Returns
/// one plain line for each block whose module isn't installed here (its
/// params are not in the registry), so a scene says so instead of drawing
/// the block's look half set.
pub fn apply_recipes(reg: &mut ParamRegistry, a: &Assembly, style: &str) -> Vec<String> {
    let mut out = Vec::new();
    let blocks = a.modules.iter().copied().chain(a.parts.iter().copied()).chain(a.covers.iter().map(|c| c.block));
    for b in blocks {
        let Some(list) = recipe(b, style) else { continue };
        let mut lost = 0usize;
        for (name, v) in &list {
            match reg.id(name) {
                Some(id) => {
                    let _ = reg.set(id, *v);
                }
                None => lost += 1,
            }
        }
        if lost > 0 {
            out.push(format!("{b}: its module isn't installed here ({lost} of its {} recipe params are missing)", list.len()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loam resolves only in a build that compiles it in, and only in a
    /// style it has a ground paint for.
    #[test]
    fn the_loam_resolves_to_its_folded_paint_only_where_it_is_compiled_in() {
        let s = surface("material:ground.soil.loam", evani_procedural::style::REALISM);
        assert_eq!(s.is_some(), cfg!(feature = "material-soil-dark-loam"));
        assert_eq!(surface("material:ground.soil.loam", crate::wrapped::VOXEL), None);
        assert_eq!(surface("material:ground.sand.beach", evani_procedural::style::REALISM), None);
    }
}
