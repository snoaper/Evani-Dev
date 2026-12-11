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
    #[cfg(feature = "wk16-palette")]
    if let Some(id) = block.strip_prefix("material:wk16.") {
        return crate::wk16::surface(style, id, &[]).ok().flatten();
    }
    let _ = style;
    let folded = match block {
        // The Turf mix's soil (column 69's dark loam). Its Voxel version
        // (column 83) is a block of cubes with no paint for a ground.
        // In the Gothic style its Gothic version (column 183): the heap
        // body's cold slate paint (Evani.commons column 202, the Gothic
        // rolling hills).
        #[cfg(feature = "material-soil-dark-loam")]
        "material:ground.soil.loam" if style == crate::soil::gothic::STYLE => Some(crate::soil::gothic::ground()),
        #[cfg(feature = "material-soil-dark-loam")]
        "material:ground.soil.loam" if style != crate::wrapped::VOXEL => Some(crate::soil::ground()),
        // The dirt roads' earth (Evani.commons column 209): the rutted dirt
        // road's paint for any mesh (column 227, Gothic Hand-Drawn, the
        // block's one folded version; no cubes of its own for Voxel), as the
        // cobbles and the packed dirt below.
        #[cfg(feature = "material-dirt-road-with-ruts")]
        "material:ground.soil.wagon_ruts" if style != crate::wrapped::VOXEL => Some(crate::rutted_road::surface(crate::rutted_road::SEED)),
        // Pine trees' bark and needles (Evani.commons column 98): the pine
        // bark slab's trunk paint (column 96) and the pine twig's needles
        // (column 108). Gothic trunks use the slate pine bark palette.
        #[cfg(feature = "material-bark-pine")]
        "material:bark.pine" if style == "WK16" => Some(crate::pine_bark::gothic::surface(crate::pine_bark::gothic::SEED)),
        #[cfg(feature = "material-bark-pine")]
        "material:bark.pine" if style != crate::wrapped::VOXEL => crate::pine_paint::bark_trunk(),
        #[cfg(feature = "material-needles-pine")]
        "material:needle.pine" if style == crate::pine_needles::gothic::STYLE => {
            Some(crate::pine_needles::gothic::needles(crate::pine_needles::gothic::SEED))
        }
        #[cfg(feature = "material-needles-pine")]
        "material:needle.pine" if style != crate::wrapped::VOXEL => Some(crate::pine_paint::needles()),
        // The pavements' paving (Evani.commons column 158): the flagstone
        // paving's paint for any mesh (column 187, Gothic Hand-Drawn, the
        // block's one folded version; no cubes of its own for Voxel).
        #[cfg(feature = "material-flagstone-paving")]
        "material:stonework.flagstone" if style != crate::wrapped::VOXEL => Some(crate::flagstone::surface(crate::flagstone::SEED)),
        // The cobblestone roads' stones and the grit in their joints
        // (Evani.commons column 157): the cobblestones' paint for any mesh
        // (column 188) and the packed dirt's (column 189), each the block's
        // one folded version (Gothic Hand-Drawn; no cubes for Voxel).
        #[cfg(feature = "material-cobblestones")]
        "material:stonework.cobble" if style != crate::wrapped::VOXEL => Some(crate::cobbles::surface(crate::cobbles::SEED)),
        #[cfg(feature = "material-packed-dirt")]
        "material:ground.soil.packed" if style != crate::wrapped::VOXEL => Some(crate::packed_dirt::surface(crate::packed_dirt::SEED)),
        // Oak trees' bark and leaves in the Gothic Hand-Drawn style
        // (Evani.commons column 169): the Gothic oak bark's plate paint
        // (column 206) and the Gothic oak leaves' leaf paint (column 207),
        // each its folded version, read from the block's own piece.
        #[cfg(all(feature = "trees-oak-trees", feature = "material-bark-oak"))]
        "material:bark.oak" if style == crate::oak_gothic::GOTHIC => crate::oak_gothic::bark_surface(),
        #[cfg(all(feature = "trees-oak-trees", feature = "material-leaves-oak"))]
        "material:leaf.oak" if style == crate::oak_gothic::GOTHIC => crate::oak_gothic::leaf_surface(),
        #[cfg(feature = "material-limestone")]
        "material:rock.limestone" if style == "WK16" => Some(crate::limestone::surface()),
        // The clear pool's Gothic water finish (Evani.commons column 217),
        // which the Gothic waterfalls' plunge pool wears (column 201).
        #[cfg(all(feature = "water-waterfalls", feature = "material-water-clear-pool"))]
        "material:water.pool.clear" if style == "WK16" => crate::waterfalls_gothic::pool_paints().map(|(water, _)| water),
        // The waterfall sheet's Gothic curtain tone (Evani.commons column
        // 216), read from its own heap; the Gothic waterfalls lay the heap
        // itself as their curtains (column 201).
        #[cfg(all(feature = "water-waterfalls", feature = "material-waterfall-sheet"))]
        "material:water.waterfall" if style == "WK16" => crate::waterfalls_gothic::sheet_paint(),
        // The concrete roads' slabs, the pools in their gutters and the
        // leaves fallen on them (Evani.commons column 150, Gothic
        // Hand-Drawn): the smooth concrete's paint for any mesh (column
        // 190), the puddle's (column 177) and the autumn leaf litter's
        // (column 176), each the block's one folded version (no cubes of its
        // own for Voxel), as the cobbles and the flagstones above.
        #[cfg(all(feature = "roads-concrete-roads", feature = "material-concrete-smooth"))]
        "material:concrete.smooth" if style != crate::wrapped::VOXEL => Some(crate::concrete_gothic::surface(crate::concrete_gothic::SEED)),
        #[cfg(all(feature = "roads-concrete-roads", feature = "material-puddle"))]
        "material:water.puddle" if style != crate::wrapped::VOXEL => Some(crate::puddle::surface(crate::puddle::SEED)),
        #[cfg(all(feature = "roads-concrete-roads", feature = "material-leaf-litter-autumn"))]
        "material:ground.leaf_litter" if style != crate::wrapped::VOXEL => Some(crate::leaf_litter::surface(crate::leaf_litter::SEED)),
        // The tram tracks' rails, the seal they are bedded in and the leaves
        // fallen on their street (Evani.commons column 153, Gothic
        // Hand-Drawn): the steel rail's paint for any mesh (column 156), the
        // cracked asphalt's (column 164) and the autumn leaf litter's (column
        // 176), each the block's one folded version (Gothic Hand-Drawn; no
        // cubes of its own for Voxel), as the cobbles and the flagstones above.
        #[cfg(all(feature = "roads-tram-tracks", feature = "material-steel-rail"))]
        "material:car.rail" if style != crate::wrapped::VOXEL => Some(crate::steel_rail::surface(crate::steel_rail::SEED)),
        #[cfg(all(feature = "roads-tram-tracks", feature = "material-asphalt-cracked"))]
        "material:asphalt.cracked" if style != crate::wrapped::VOXEL => Some(crate::asphalt::surface(crate::asphalt::SEED)),
        #[cfg(all(feature = "roads-tram-tracks", feature = "material-leaf-litter-autumn"))]
        "material:ground.leaf_litter" if style != crate::wrapped::VOXEL => Some(crate::leaf_litter::surface(crate::leaf_litter::SEED)),
        _ => None,
    };
    // A catalogue material the 48-material palette is made from (limestone,
    // oak and pine bark, steel, dark loam, oak leaves, pine needles, the clear
    // pool) answers in every style with no folded paint of its own: the
    // palette's surface converted to that style (DECISIONS.md 2026-12-07).
    // The Voxel style keeps its rule: its materials are cubes, never a paint.
    #[cfg(feature = "wk16-palette")]
    if folded.is_none()
        && style != crate::wrapped::VOXEL
        && let Some(source) = block.strip_prefix("material:")
    {
        return crate::wk16::by_source(style, source);
    }
    folded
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
        "vegetation-long-grass" => Some(crate::wrapped::long_grass_kind(style).into_iter().map(|(n, v)| (n.to_string(), v)).collect()),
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

    /// The Concrete roads column (150) found `material:rock.limestone`
    /// (brought in by Cliffs) left out in Cinematic Realism: its paint only
    /// answered in Gothic. Every palette source now answers in every style
    /// (but Voxel), under its WK id and the tab's style names alike.
    #[cfg(feature = "wk16-palette")]
    #[test]
    fn every_palette_source_material_answers_in_every_style() {
        use evani_material_recipes::wk16::{Palette, styles};
        let palette = Palette::bundled().unwrap();
        let sources: Vec<String> = palette.materials.iter().filter_map(|m| m.source.clone()).collect();
        assert!(sources.contains(&"rock.limestone".to_string()));
        for s in styles().unwrap() {
            for src in &sources {
                let block = format!("material:{src}");
                let got = surface(&block, &s.id);
                assert_eq!(got.is_some(), s.id != crate::wrapped::VOXEL, "{block} in {}", s.id);
                if s.id != crate::wrapped::VOXEL && s.id != "WK16" {
                    assert_eq!(surface(&block, &s.tab_id), got, "{block} as {}", s.tab_id);
                }
            }
        }
        let real = surface("material:rock.limestone", "WK24").unwrap();
        assert_eq!(surface("material:rock.limestone", "photoreal"), Some(real));
        assert_eq!(surface("material:rock.limestone", "Cinematic Realism"), Some(real));
        assert_eq!(surface("material:rock.limestone", "WK16"), Some(crate::limestone::surface()));
    }
}
